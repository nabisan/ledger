use ledger::Position;
use venue::{Amount, Px, Qty, Value};

use crate::common::amt;

fn inv() -> Value {
    Value::Inverse(amt("1"))
}

fn lin() -> Value {
    Value::Linear(amt("1"))
}

fn q(s: &str) -> Qty {
    Qty::lit(s)
}

fn p(s: &str) -> Px {
    Px::lit(s)
}

pub(crate) fn extend_averages_inverse_harmonically() {
    let mut x = Position::default();
    x.trade(inv(), q("1000"), p("50000")).expect("trade");
    x.trade(inv(), q("1000"), p("40000")).expect("trade");
    assert_eq!(x.qty, q("2000"));
    assert_eq!(x.basis, amt("-0.045"));
    assert_eq!(x.entry, x.basis);
}

pub(crate) fn reduce_releases_a_share_of_basis() {
    let mut x = Position::default();
    x.trade(inv(), q("1000"), p("50000")).expect("trade");
    x.trade(inv(), q("1000"), p("40000")).expect("trade");
    let t = x.trade(inv(), q("-500"), p("45000")).expect("trade");
    assert_eq!(t.closed, q("500"));
    assert_eq!(t.released, amt("-0.01125"));
    assert_eq!(t.proceeds, amt("-0.011111111"));
    assert_eq!(t.realized(), Some(amt("0.000138889")));
    assert_eq!(x.qty, q("1500"));
    assert_eq!(x.basis, amt("-0.03375"));
}

pub(crate) fn closing_to_flat_releases_all_basis() {
    let mut x = Position::default();
    x.trade(inv(), q("30"), p("47589")).expect("trade");
    x.trade(inv(), q("-10"), p("47000")).expect("trade");
    x.trade(inv(), q("-20"), p("46000")).expect("trade");
    assert_eq!(x, Position::default());
}

pub(crate) fn flip_closes_then_opens_the_rest() {
    let mut x = Position::default();
    x.trade(lin(), q("1"), p("100")).expect("trade");
    let t = x.trade(lin(), q("-3"), p("110")).expect("trade");
    assert_eq!(t.closed, q("1"));
    assert_eq!(t.realized(), Some(amt("10")));
    assert_eq!(t.opened, amt("-220"));
    assert_eq!(x.qty, q("-2"));
    assert_eq!(x.basis, amt("-220"));
}

pub(crate) fn share_rounds_half_to_even() {
    let mut x = Position {
        qty: q("2"),
        basis: Amount::from_raw(3),
        entry: Amount::from_raw(3),
    };
    let t = x.trade(lin(), q("-1"), p("0")).expect("trade");
    assert_eq!(t.released, Amount::from_raw(2));
    assert_eq!(x.basis, Amount::from_raw(1));
    let mut y = Position {
        qty: q("2"),
        basis: Amount::from_raw(5),
        entry: Amount::from_raw(5),
    };
    let t = y.trade(lin(), q("-1"), p("0")).expect("trade");
    assert_eq!(t.released, Amount::from_raw(2));
}

pub(crate) fn zero_qty_trade_changes_nothing() {
    let mut x = Position::default();
    x.trade(lin(), q("1"), p("100")).expect("trade");
    let before = x;
    let t = x.trade(lin(), q("0"), p("120")).expect("trade");
    assert_eq!(x, before);
    assert_eq!(t, ledger::Trade::default());
}
