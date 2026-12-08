use bin_prot::{BinIo, ReadError};
use venue::InstrumentId;

use crate::book::Balance;
use crate::position::Position;

#[derive(Clone, Copy, Debug, PartialEq, Eq, BinIo)]
pub struct Held {
    pub instrument: InstrumentId,
    pub position: Position,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, BinIo)]
pub struct Statement {
    pub books: Vec<Balance>,
    pub positions: Vec<Held>,
}

impl Statement {
    pub fn encode(&self) -> Vec<u8> {
        bin_prot::to_vec(self)
    }

    pub fn decode(bytes: &[u8]) -> Result<Statement, ReadError> {
        bin_prot::from_slice(bytes)
    }
}
