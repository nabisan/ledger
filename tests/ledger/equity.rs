use ledger::Error;
use venue::{Amount, InstrumentId, Px};

use crate::common::{book, buy, id, option, perp, sym, transfer};

pub(crate) fn equity_values_holdings_and_upl_per_asset() {
    let mut l = ledger::Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &option(30));
    book(&mut l, &transfer("x1", "BTC", "1", 0));
    book(&mut l, &buy("e1", "PERP", "1000", "50000"));
    book(&mut l, &buy("e2", "OPT", "0.1", "0.04"));
    let marks = |i: InstrumentId| {
        if i == id("PERP") {
            Some(Px::lit("40000"))
        } else {
            Some(Px::lit("0.05"))
        }
    };
    let e = l.equity(marks).expect("equity");
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].asset, sym("BTC"));
    assert_eq!(e[0].cash, Amount::lit("0.996"));
    assert_eq!(e[0].holdings, Amount::lit("0.005"));
    assert_eq!(e[0].upl, Amount::lit("-0.005"));
    assert_eq!(e[0].total, Amount::lit("0.996"));
}

pub(crate) fn missing_mark_is_refused() {
    let mut l = ledger::Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "10", "50000"));
    assert_eq!(l.equity(|_| None), Err(Error::NoMark(vec![id("PERP")])));
}
