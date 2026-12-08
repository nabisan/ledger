use std::fmt;

use venue::InstrumentId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    UnknownInstrument(InstrumentId),
    InversePremium(InstrumentId),
    SpecChanged(InstrumentId),
    Expired(InstrumentId),
    NoPrice(Vec<InstrumentId>),
    NoMark(Vec<InstrumentId>),
    Overflow,
}

fn ids(f: &mut fmt::Formatter<'_>, v: &[InstrumentId]) -> fmt::Result {
    for (i, id) in v.iter().enumerate() {
        if i > 0 {
            f.write_str(", ")?;
        }
        write!(f, "{id}")?;
    }
    Ok(())
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnknownInstrument(id) => write!(f, "unknown instrument {id}"),
            Error::InversePremium(id) => write!(f, "{id}: inverse value with premium margin"),
            Error::SpecChanged(id) => write!(f, "{id}: value, margin or settle changed while open"),
            Error::Expired(id) => write!(f, "{id}: open past expiry with no delivery"),
            Error::NoPrice(v) => {
                f.write_str("settlement without a price for ")?;
                ids(f, v)
            }
            Error::NoMark(v) => {
                f.write_str("no mark for ")?;
                ids(f, v)
            }
            Error::Overflow => f.write_str("amount overflow"),
        }
    }
}

impl std::error::Error for Error {}
