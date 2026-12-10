use ledger::{Book, Error, Ledger, Spec, Statement};
use venue::{Amount, Px};
use venue::{Margin, Value};

use crate::common::{book, buy, id, option, perp, sell, settlement, sym, t, transfer};

pub(crate) fn avg_entry_and_basis_after_settlement() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "1000", "50000"));
    book(&mut l, &buy("e2", "PERP", "1000", "40000"));
    let harmonic = Ok(Some(Px::lit("44444.444444444")));
    assert_eq!(l.avg_entry(id("PERP")), harmonic);
    assert_eq!(l.avg_basis(id("PERP")), harmonic);
    book(&mut l, &settlement("s1", "BTC", &[("PERP", "47836")], 1));
    assert_eq!(l.avg_entry(id("PERP")), harmonic);
    let rebased = Ok(Some(Px::lit("47835.999823581")));
    assert_eq!(l.avg_basis(id("PERP")), rebased);
    book(&mut l, &sell("e3", "PERP", "1000", "47000"));
    assert_eq!(l.avg_entry(id("PERP")), harmonic);
    assert_eq!(l.avg_basis(id("PERP")), rebased);
}

pub(crate) fn avg_of_flat_or_unknown_is_none() {
    let mut l = Ledger::new();
    assert_eq!(l.avg_entry(id("PERP")), Ok(None));
    book(&mut l, &option(30));
    book(&mut l, &buy("e1", "OPT", "0.1", "0.0405"));
    assert_eq!(l.avg_entry(id("OPT")), Ok(Some(Px::lit("0.0405"))));
    book(&mut l, &sell("e2", "OPT", "0.1", "0.05"));
    assert_eq!(l.avg_entry(id("OPT")), Ok(None));
    assert_eq!(l.avg_basis(id("OPT")), Ok(None));
}

pub(crate) fn avg_after_open_needs_instrument() {
    let mut a = Ledger::new();
    book(&mut a, &perp());
    book(&mut a, &buy("e1", "PERP", "1000", "50000"));
    book(&mut a, &buy("e2", "PERP", "1000", "40000"));
    let entry = a.avg_entry(id("PERP"));
    let basis = a.avg_basis(id("PERP"));
    assert_eq!(entry, Ok(Some(Px::lit("44444.444444444"))));
    let s = Statement::decode(&a.statement().encode()).expect("decode");
    let mut b = Ledger::open(&s, t(1).recv);
    let unknown = Err(Error::UnknownInstrument(id("PERP")));
    assert_eq!(b.avg_entry(id("PERP")), unknown);
    assert_eq!(b.avg_basis(id("PERP")), unknown);
    book(&mut b, &perp());
    assert_eq!(b.avg_entry(id("PERP")), entry);
    assert_eq!(b.avg_basis(id("PERP")), basis);
}

pub(crate) fn balances_of_one_book_by_asset() {
    let mut l = Ledger::new();
    book(&mut l, &transfer("t1", "USDC", "250", 0));
    book(&mut l, &transfer("t2", "BTC", "1.5", 0));
    book(&mut l, &option(30));
    book(&mut l, &buy("e1", "OPT", "0.1", "0.0405"));
    let cash: Vec<_> = l.balances(Book::Cash).collect();
    assert_eq!(
        cash,
        vec![
            (sym("BTC"), Amount::lit("1.49595")),
            (sym("USDC"), Amount::lit("250"))
        ]
    );
    assert_eq!(l.balances(Book::Unsettled).count(), 0);
    let capital: Vec<_> = l.balances(Book::Capital).collect();
    assert_eq!(
        capital,
        vec![
            (sym("BTC"), Amount::lit("-1.5")),
            (sym("USDC"), Amount::lit("-250"))
        ]
    );
}

pub(crate) fn spec_of_known_instrument() {
    let mut l = Ledger::new();
    assert_eq!(l.spec(id("PERP")), None);
    book(&mut l, &perp());
    assert_eq!(
        l.spec(id("PERP")),
        Some(Spec {
            value: Value::Inverse(Amount::lit("1")),
            margin: Margin::Variation,
            settle: sym("BTC"),
            expiry: None,
        })
    );
}
