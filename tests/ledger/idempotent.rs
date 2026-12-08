use ledger::{Applied, Ledger};

use crate::common::{apply, book, buy, perp, settlement, t, transfer};

pub(crate) fn duplicate_fill_books_nothing() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "10", "47589"));
    let before = l.statement().encode();
    let mut out = Vec::new();
    assert_eq!(
        l.apply(&buy("e1", "PERP", "10", "47589"), &mut out),
        Ok(Applied::Duplicate)
    );
    assert_eq!(out, Vec::new());
    assert_eq!(l.statement().encode(), before);
}

pub(crate) fn duplicate_account_event_books_nothing() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &buy("e1", "PERP", "10", "47589"));
    book(&mut l, &settlement("s1", "BTC", &[("PERP", "48000")], 1));
    book(&mut l, &transfer("x1", "BTC", "1", 1));
    let before = l.statement().encode();
    assert_eq!(
        apply(&mut l, &settlement("s1", "BTC", &[("PERP", "49000")], 1)),
        Ok(Applied::Duplicate)
    );
    assert_eq!(
        apply(&mut l, &transfer("x1", "BTC", "1", 1)),
        Ok(Applied::Duplicate)
    );
    assert_eq!(l.statement().encode(), before);
}

pub(crate) fn entries_before_the_opening_statement_are_stale() {
    let mut l = Ledger::new();
    book(&mut l, &transfer("x1", "BTC", "1", 0));
    let mut l = Ledger::open(&l.statement(), t(1).recv);
    book(&mut l, &perp());
    assert_eq!(
        apply(&mut l, &buy("e1", "PERP", "10", "47589")),
        Ok(Applied::Stale)
    );
    assert_eq!(
        apply(&mut l, &transfer("x2", "BTC", "1", 0)),
        Ok(Applied::Stale)
    );
    assert!(l.position(crate::common::id("PERP")).is_flat());
}
