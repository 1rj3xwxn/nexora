//! In-memory blockchain and structural chain validation.

use crate::{
    block::{Block, BlockValidationError},
    hash::Hash,
    transaction::Transaction,
};

/// A simple ordered chain of blocks held in memory.
///
/// This type checks ledger structure only. It does not implement consensus,
/// transaction signatures, account execution, or network synchronization.
#[derive(Clone, Debug)]
pub struct Blockchain {
    blocks: Vec<Block>,
}

impl Blockchain {
    /// Creates a new chain containing an empty genesis block at height zero.
    pub fn new() -> Self {
        Self {
            blocks: vec![Block::new(0, Hash::ZERO, Vec::new())],
        }
    }

    /// Returns all blocks in ledger order.
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// Returns the latest block. A valid Blockchain always contains genesis.
    pub fn tip(&self) -> &Block {
        self.blocks
            .last()
            .expect("Blockchain always contains a genesis block")
    }

    /// Appends a new block containing the supplied opaque transactions.
    pub fn append(
        &mut self,
        transactions: Vec<Transaction>,
    ) -> Result<(), LedgerError> {
        let height = self
            .tip()
            .header()
            .height()
            .checked_add(1)
            .ok_or(LedgerError::HeightOverflow)?;
        let block = Block::new(height, self.tip().hash(), transactions);
        self.append_block(block)
    }

    /// Validates and appends an already constructed block.
    ///
    /// This is the entry point that a future networking layer can use after
    /// receiving an untrusted candidate block from another node.
    pub fn append_block(&mut self, block: Block) -> Result<(), LedgerError> {
        block.validate()?;

        let expected_height = self
            .tip()
            .header()
            .height()
            .checked_add(1)
            .ok_or(LedgerError::HeightOverflow)?;

        if block.header().height() != expected_height {
            return Err(LedgerError::InvalidHeight {
                expected: expected_height,
                actual: block.header().height(),
            });
        }

        let expected_previous_hash = self.tip().hash();
        if block.header().previous_hash() != expected_previous_hash {
            return Err(LedgerError::PreviousHashMismatch);
        }

        self.blocks.push(block);
        Ok(())
    }

    /// Checks genesis, every block's internal hashes, and every chain link.
    pub fn validate(&self) -> Result<(), LedgerError> {
        let Some(genesis) = self.blocks.first() else {
            return Err(LedgerError::EmptyChain);
        };

        genesis.validate()?;
        if genesis.header().height() != 0 || genesis.header().previous_hash() != Hash::ZERO {
            return Err(LedgerError::InvalidGenesis);
        }

        for pair in self.blocks.windows(2) {
            let previous = &pair[0];
            let current = &pair[1];

            current.validate()?;

            let expected_height = previous
                .header()
                .height()
                .checked_add(1)
                .ok_or(LedgerError::HeightOverflow)?;
            if current.header().height() != expected_height {
                return Err(LedgerError::InvalidHeight {
                    expected: expected_height,
                    actual: current.header().height(),
                });
            }

            if current.header().previous_hash() != previous.hash() {
                return Err(LedgerError::PreviousHashMismatch);
            }
        }

        Ok(())
    }
}

impl Default for Blockchain {
    fn default() -> Self {
        Self::new()
    }
}

/// Errors returned when a candidate block or a complete chain is invalid.
#[derive(Debug, Eq, PartialEq)]
pub enum LedgerError {
    EmptyChain,
    InvalidGenesis,
    InvalidHeight { expected: u64, actual: u64 },
    PreviousHashMismatch,
    HeightOverflow,
    InvalidBlock(BlockValidationError),
}

impl From<BlockValidationError> for LedgerError {
    fn from(error: BlockValidationError) -> Self {
        Self::InvalidBlock(error)
    }
}

impl std::fmt::Display for LedgerError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyChain => formatter.write_str("ledger is empty"),
            Self::InvalidGenesis => formatter.write_str("genesis block is invalid"),
            Self::InvalidHeight { expected, actual } => {
                write!(formatter, "invalid block height: expected {expected}, got {actual}")
            }
            Self::PreviousHashMismatch => {
                formatter.write_str("block does not reference the current chain tip")
            }
            Self::HeightOverflow => formatter.write_str("block height overflow"),
            Self::InvalidBlock(error) => write!(formatter, "invalid block: {error}"),
        }
    }
}

impl std::error::Error for LedgerError {}

#[cfg(test)]
mod tests {
    use super::{Blockchain, LedgerError};
    use crate::{block::Block, hash::Hash, transaction::Transaction};

    #[test]
    fn creates_genesis_and_appends_blocks() {
        let mut chain = Blockchain::new();
        assert_eq!(chain.blocks().len(), 1);
        assert_eq!(chain.tip().header().height(), 0);

        chain
            .append(vec![Transaction::new(b"tx-1".to_vec())])
            .unwrap();
        chain
            .append(vec![Transaction::new(b"tx-2".to_vec())])
            .unwrap();

        assert_eq!(chain.blocks().len(), 3);
        assert_eq!(chain.tip().header().height(), 2);
        assert!(chain.validate().is_ok());
    }

    #[test]
    fn rejects_a_block_with_the_wrong_height() {
        let mut chain = Blockchain::new();
        let block = Block::new(2, chain.tip().hash(), Vec::new());

        assert_eq!(
            chain.append_block(block),
            Err(LedgerError::InvalidHeight {
                expected: 1,
                actual: 2,
            })
        );
        assert_eq!(chain.blocks().len(), 1);
    }

    #[test]
    fn rejects_a_block_with_the_wrong_previous_hash() {
        let mut chain = Blockchain::new();
        let block = Block::new(1, Hash::digest(b"unrelated chain"), Vec::new());

        assert_eq!(
            chain.append_block(block),
            Err(LedgerError::PreviousHashMismatch)
        );
        assert_eq!(chain.blocks().len(), 1);
    }

    #[test]
    fn validates_every_block_after_append() {
        let mut chain = Blockchain::new();
        chain.append(vec![Transaction::new(b"payload".to_vec())]).unwrap();

        assert!(chain.validate().is_ok());
    }
}
