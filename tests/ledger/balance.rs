use std::collections::BTreeMap;

use ledger::{Book, Entry, Ledger, Statement};
use venue::{Amount, Px, Qty, Side, Symbol, Value};

use crate::common::{
    amt, apply, fill, funding, id, linear, option, perp, settlement, sym, transfer,
};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: u64) -> i64 {
        i64::try_from(self.next() % n).expect("small")
    }
}

fn fixed(raw: i64) -> String {
    Amount::from_raw(raw).to_string()
}

fn random_entry(r: &mut Rng, n: usize) -> Entry {
    let exec = format!("e{n}");
    let side = if r.below(2) == 0 {
        Side::Buy
    } else {
        Side::Sell
    };
    let fee = fixed(r.below(2001) - 1000);
    match r.below(20) {
        0..=6 => {
            let q = (1 + r.below(20)) * 10;
            let px = fixed((30_000 + r.below(40_000)) * 1_000_000_000 + r.below(2) * 500_000_000);
            fill(&exec, "PERP", side, &q.to_string(), &px, &fee, 0)
        }
        7..=12 => {
            let q = fixed((1 + r.below(50)) * 1_000_000);
            let px = fixed((1_000 + r.below(4_000)) * 1_000_000_000 + r.below(10) * 100_000_000);
            fill(&exec, "LIN", side, &q, &px, &fee, 0)
        }
        13..=16 => {
            let q = fixed((1 + r.below(10)) * 100_000_000);
            let px = fixed((1 + r.below(900)) * 100_000);
            fill(&exec, "OPT", side, &q, &px, &fee, 0)
        }
        17 => funding(&format!("f{n}"), "PERP", &fixed(r.below(201) - 100), 0),
        18 => transfer(
            &format!("x{n}"),
            if r.below(2) == 0 { "BTC" } else { "USDC" },
            &fixed(r.below(1_000_000_000_000)),
            0,
        ),
        _ => {
            let s = fixed((30_000 + r.below(40_000)) * 1_000_000_000);
            if r.below(2) == 0 {
                settlement(&format!("s{n}"), "BTC", &[("PERP", &s)], 0)
            } else {
                settlement(&format!("u{n}"), "USDC", &[("LIN", "2500.5")], 0)
            }
        }
    }
}

fn trial_balance(s: &Statement) -> BTreeMap<Symbol, Amount> {
    let mut sums = BTreeMap::new();
    for b in &s.books {
        let x: &mut Amount = sums.entry(b.asset).or_insert(Amount::from_raw(0));
        *x = x.checked_add(b.amount).expect("sum");
    }
    sums
}

pub(crate) fn random_streams_always_balance() {
    for seed in 1..=10u64 {
        let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ seed);
        let mut l = Ledger::new();
        for e in [perp(), linear(), option(10_000)] {
            apply(&mut l, &e).expect("instrument");
        }
        for n in 0..10_000 {
            let e = random_entry(&mut r, n);
            apply(&mut l, &e).expect("apply");
            let s = l.statement();
            assert!(
                trial_balance(&s).values().all(|v| v.is_zero()),
                "seed {seed} entry {n}: {:?}",
                trial_balance(&s)
            );
            assert!(s.positions.iter().all(|h| !h.position.qty.is_zero()));
        }
    }
}

fn value(name: &str) -> Value {
    match name {
        "PERP" => Value::Inverse(amt("1")),
        _ => Value::Linear(amt("1")),
    }
}

fn split(pos: Qty, delta: Qty) -> Vec<Qty> {
    let crosses =
        !pos.is_zero() && pos.signum() != delta.signum() && delta.checked_abs() > pos.checked_abs();
    if crosses {
        vec![
            pos.checked_neg().expect("neg"),
            delta.checked_add(pos).expect("add"),
        ]
    } else {
        vec![delta]
    }
}

pub(crate) fn round_trip_realized_is_minus_sum_of_values() {
    let mut rng = Rng(0xDEAD_BEEF);
    for name in ["PERP", "LIN"] {
        let mut l = Ledger::new();
        apply(&mut l, &perp()).expect("instrument");
        apply(&mut l, &linear()).expect("instrument");
        let asset = if name == "PERP" { "BTC" } else { "USDC" };
        let mut pos = Qty::from_raw(0);
        let mut oracle = Amount::from_raw(0);
        let mut n = 0;
        let mut trade =
            |led: &mut Ledger, pos: &mut Qty, oracle: &mut Amount, delta: Qty, px: Px| {
                n += 1;
                let side = if delta.is_negative() {
                    Side::Sell
                } else {
                    Side::Buy
                };
                let q = delta.checked_abs().expect("abs").to_string();
                apply(
                    led,
                    &fill(
                        &format!("{name}{n}"),
                        name,
                        side,
                        &q,
                        &px.to_string(),
                        "0",
                        0,
                    ),
                )
                .expect("fill");
                for part in split(*pos, delta) {
                    let v = value(name).value(part, px).expect("value");
                    *oracle = oracle.checked_sub(v).expect("sub");
                }
                *pos = pos.checked_add(delta).expect("add");
            };
        for i in 0..2_000 {
            let lot = if name == "PERP" {
                10_000_000_000
            } else {
                1_000_000
            };
            let k = rng.below(41) - 20;
            if k == 0 {
                continue;
            }
            let delta = Qty::from_raw(k * lot);
            let px = Px::from_raw(
                (30_000 + rng.below(40_000)) * 1_000_000_000 + rng.below(7) * 1_000_000,
            );
            trade(&mut l, &mut pos, &mut oracle, delta, px);
            if rng.below(50) == 0 {
                let s = Px::lit("50000");
                apply(
                    &mut l,
                    &settlement(&format!("s{name}{i}"), asset, &[(name, &s.to_string())], 0),
                )
                .expect("settle");
            }
        }
        if !pos.is_zero() {
            let close = pos.checked_neg().expect("neg");
            trade(&mut l, &mut pos, &mut oracle, close, Px::lit("45000"));
        }
        assert!(l.position(id(name)).is_flat());
        let realized = l
            .balance(Book::Realized(id(name)), sym(asset))
            .checked_neg()
            .expect("neg");
        assert_eq!(realized, oracle, "{name}");
    }
}

pub(crate) fn every_value_call_is_within_half_a_unit() {
    let mut r = Rng(7);
    for _ in 0..100_000 {
        let q = 10 * (1 + r.below(10_000));
        let p = (30_000 + r.below(40_000)) * 1_000_000_000 + r.below(1_000_000_000);
        let v = Value::Inverse(amt("1"))
            .value(Qty::lit(&q.to_string()), Px::from_raw(p))
            .expect("value");
        let exact_num = -i128::from(q) * 1_000_000_000_000_000_000;
        let got = i128::from(v.raw()) * i128::from(p);
        assert!((got - exact_num).abs() * 2 <= i128::from(p), "q {q} p {p}");
    }
}
