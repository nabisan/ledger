use ledger::{Book, Equity, Error, Ledger};
use venue::{InstrumentId, Px};

use crate::common::{apply, book, buy, delivery, future, id, linear, perp, settlement, sym};

fn totals(l: &Ledger, m: &str) -> Vec<Equity> {
    let mark = Px::lit(m);
    l.equity(|_: InstrumentId| Some(mark)).expect("equity")
}

pub(crate) fn settlement_keeps_total_and_empties_unsettled() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "1000", "47589"));
    let opened = l.position(id("PERP"));
    let before = totals(&l, "51000");
    book(&mut l, &settlement("s1", "BTC", &[("PERP", "47836")], 1));
    let after = totals(&l, "51000");
    let zero = venue::Amount::from_raw(0);
    assert_eq!(before[0].total, after[0].total);
    assert_eq!(after[0].unsettled, zero);
    assert_eq!(l.balance(Book::Unsettled, sym("BTC")), zero);
    assert_eq!(l.position(id("PERP")).entry, opened.entry);
    assert_eq!(
        l.position(id("PERP")).basis,
        venue::Amount::lit("-0.020904758")
    );
}

pub(crate) fn missing_price_is_refused() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "10", "47589"));
    assert_eq!(
        apply(&mut l, &settlement("s1", "BTC", &[], 1)),
        Err(Error::NoPrice(vec![id("PERP")]))
    );
}

pub(crate) fn other_asset_is_untouched() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &linear());
    book(&mut l, &buy("e1", "PERP", "10", "47589"));
    book(&mut l, &buy("e2", "LIN", "1", "3000"));
    let out = book(&mut l, &settlement("u1", "USDC", &[("LIN", "3100")], 1));
    assert!(out.iter().all(|p| p.asset == sym("USDC")));
}

pub(crate) fn open_past_expiry_is_refused() {
    let mut l = Ledger::new();
    book(&mut l, &future(1));
    book(&mut l, &buy("e1", "FUT", "10", "47589"));
    assert_eq!(
        apply(&mut l, &settlement("s1", "BTC", &[("FUT", "48000")], 2)),
        Err(Error::Expired(id("FUT")))
    );
}

pub(crate) fn future_delivery_then_settlement() {
    let mut l = Ledger::new();
    book(&mut l, &future(1));
    book(&mut l, &buy("e1", "FUT", "10", "40000"));
    book(&mut l, &delivery("d1", "FUT", "50000", "0", 1));
    assert!(l.position(id("FUT")).is_flat());
    book(&mut l, &settlement("s1", "BTC", &[], 1));
    assert_eq!(
        l.balance(Book::Cash, sym("BTC")),
        venue::Amount::lit("0.00005")
    );
    assert_eq!(
        l.balance(Book::Realized(id("FUT")), sym("BTC")),
        venue::Amount::lit("-0.00005")
    );
}
