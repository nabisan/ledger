use ledger::{Entry, Ledger, Statement};

use venue::Side;

use crate::common::{book, buy, fill, funding, linear, option, perp, settlement, t, transfer};

fn first() -> Vec<Entry> {
    vec![
        transfer("x1", "BTC", "10", 0),
        buy("e1", "PERP", "1000", "47589"),
        buy("e2", "OPT", "0.3", "0.04"),
        buy("e3", "LIN", "0.5", "3000"),
        funding("f1", "PERP", "0.0000002", 0),
    ]
}

fn second() -> Vec<Entry> {
    vec![
        settlement("s1", "BTC", &[("PERP", "48000")], 1),
        fill("e4", "PERP", Side::Sell, "400", "48200", "0", 1),
        fill("e5", "OPT", Side::Sell, "0.1", "0.05", "0", 1),
        settlement("u1", "USDC", &[("LIN", "3050")], 1),
    ]
}

fn instruments(l: &mut Ledger) {
    for e in [perp(), linear(), option(30)] {
        book(l, &e);
    }
}

pub(crate) fn encode_decode_roundtrip() {
    let mut l = Ledger::new();
    instruments(&mut l);
    for e in first() {
        book(&mut l, &e);
    }
    let s = l.statement();
    assert_eq!(Statement::decode(&s.encode()), Ok(s));
}

pub(crate) fn open_from_statement_equals_one_run() {
    let mut one = Ledger::new();
    instruments(&mut one);
    let mut a = Ledger::new();
    instruments(&mut a);
    for e in first() {
        book(&mut one, &e);
        book(&mut a, &e);
    }
    let mut b = Ledger::open(
        &Statement::decode(&a.statement().encode()).expect("decode"),
        t(1).recv,
    );
    instruments(&mut b);
    for e in second() {
        book(&mut one, &e);
        book(&mut b, &e);
    }
    assert_eq!(one.statement(), b.statement());
}
