use bin_prot::BinIo;
use venue::{Amount, InstrumentId, Symbol};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, BinIo)]
pub enum Book {
    Cash,
    Unsettled,
    Holding(InstrumentId),
    Realized(InstrumentId),
    Funding(InstrumentId),
    Fees,
    Capital,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Posting {
    pub book: Book,
    pub asset: Symbol,
    pub amount: Amount,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, BinIo)]
pub struct Balance {
    pub book: Book,
    pub asset: Symbol,
    pub amount: Amount,
}
