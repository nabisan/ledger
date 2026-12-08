use venue::{AccountEvent, Fill, Instrument};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    Instrument(Instrument),
    Fill(Fill),
    Account(AccountEvent),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Applied {
    Booked,
    Duplicate,
    Stale,
}
