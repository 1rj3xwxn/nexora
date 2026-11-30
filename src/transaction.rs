//! Minimal transaction container for Phase 1.
//!
//! Transactions are opaque payload bytes at this stage. They are not yet
//! signed, decoded into instructions, or executed against account state.

/// An opaque transaction payload stored inside a block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transaction {
    payload: Vec<u8>,
}

impl Transaction {
    /// Creates a transaction from arbitrary payload bytes.
    pub fn new(payload: impl Into<Vec<u8>>) -> Self {
        Self {
            payload: payload.into(),
        }
    }

    /// Returns the exact payload bytes committed to by the containing block.
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}
