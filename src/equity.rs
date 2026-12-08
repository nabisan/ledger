use venue::{Amount, Symbol};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Equity {
    pub asset: Symbol,
    pub cash: Amount,
    pub unsettled: Amount,
    pub holdings: Amount,
    pub upl: Amount,
    pub total: Amount,
}
