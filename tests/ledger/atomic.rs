use ledger::{Entry, Error, Ledger};
use venue::{Instrument, Margin, Value};

use crate::common::{amt, book, buy, delivery, future, id, linear, option, perp, settlement};

fn refused(l: &mut Ledger, e: &Entry, want: &Error) {
    let before = l.statement().encode();
    let mut out = Vec::new();
    assert_eq!(l.apply(e, &mut out).as_ref(), Err(want));
    assert_eq!(out, Vec::new());
    assert_eq!(l.statement().encode(), before);
}

fn with(e: &Entry, f: impl FnOnce(&mut Instrument)) -> Entry {
    let Entry::Instrument(i) = e else {
        panic!("not an instrument");
    };
    let mut i = *i;
    f(&mut i);
    Entry::Instrument(i)
}

pub(crate) fn every_error_leaves_the_books_unchanged() {
    let mut l = Ledger::new();
    book(&mut l, &perp());
    book(&mut l, &linear());
    book(&mut l, &future(1));
    book(&mut l, &buy("e1", "PERP", "10", "47589"));
    book(&mut l, &buy("e2", "LIN", "1", "3000"));
    book(&mut l, &buy("e3", "FUT", "10", "47000"));
    refused(
        &mut l,
        &buy("e4", "NOPE", "1", "1"),
        &Error::UnknownInstrument(id("NOPE")),
    );
    refused(
        &mut l,
        &with(&option(5), |i| i.value = Value::Inverse(amt("1"))),
        &Error::InversePremium(id("OPT")),
    );
    refused(
        &mut l,
        &with(&perp(), |i| i.margin = Margin::Premium),
        &Error::InversePremium(id("PERP")),
    );
    refused(
        &mut l,
        &with(&linear(), |i| i.value = Value::Linear(amt("2"))),
        &Error::SpecChanged(id("LIN")),
    );
    refused(
        &mut l,
        &settlement("s1", "BTC", &[("PERP", "48000")], 0),
        &Error::NoPrice(vec![id("FUT")]),
    );
    refused(
        &mut l,
        &settlement("s2", "BTC", &[("PERP", "48000"), ("FUT", "48000")], 2),
        &Error::Expired(id("FUT")),
    );
    refused(
        &mut l,
        &buy("e5", "LIN", "9000000", "9000"),
        &Error::Overflow,
    );
    refused(
        &mut l,
        &delivery("d1", "NOPE", "1", "0", 1),
        &Error::UnknownInstrument(id("NOPE")),
    );
}
