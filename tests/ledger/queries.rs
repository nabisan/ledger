use ledger::{Book, Ledger, Spec};
use venue::{Amount, Px};
use venue::{Margin, Value};

use crate::common::{book, buy, id, option, perp, sell, settlement, sym, transfer};

pub(crate) fn avg_entry_and_basis_after_settlement() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "1000", "50000"));
    book(&mut l, &buy("e2", "PERP", "1000", "40000"));
    let harmonic = Some(Px::lit("44444.444444444"));
    assert_eq!(l.avg_entry(id("PERP")), harmonic);
    assert_eq!(l.avg_basis(id("PERP")), harmonic);
    book(&mut l, &settlement("s1", "BTC", &[("PERP", "47836")], 1));
    assert_eq!(l.avg_entry(id("PERP")), harmonic);
    let rebased = Some(Px::lit("47835.999823581"));
    assert_eq!(l.avg_basis(id("PERP")), rebased);
    book(&mut l, &sell("e3", "PERP", "1000", "47000"));
    assert_eq!(l.avg_entry(id("PERP")), harmonic);
    assert_eq!(l.avg_basis(id("PERP")), rebased);
}

pub(crate) fn avg_of_flat_or_unknown_is_none() {
    let mut l = Ledger::new();
    assert_eq!(l.avg_entry(id("PERP")), None);
    book(&mut l, &option(30));
    book(&mut l, &buy("e1", "OPT", "0.1", "0.0405"));
    assert_eq!(l.avg_entry(id("OPT")), Some(Px::lit("0.0405")));
    book(&mut l, &sell("e2", "OPT", "0.1", "0.05"));
    assert_eq!(l.avg_entry(id("OPT")), None);
    assert_eq!(l.avg_basis(id("OPT")), None);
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
