//! Block and block-header definitions for the local ledger.

use crate::hash::Hash;
use crate::transaction::Transaction;

/// Domain separator for the canonical transaction-list hash.
const TRANSACTIONS_DOMAIN: &[u8] = b"NEXORA_TRANSACTIONS_V1";

/// Domain separator for the canonical block-header hash.
const HEADER_DOMAIN: &[u8] = b"NEXORA_BLOCK_HEADER_V1";

/// Header fields that identify a block and commit to its transactions.
///
/// All integers are encoded as unsigned 64-bit big-endian values. This avoids
/// platform-dependent encodings and makes the header hash reproducible.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockHeader {
    height: u64,
    previous_hash: Hash,
    transactions_hash: Hash,
}

impl BlockHeader {
    pub const fn height(&self) -> u64 {
        self.height
    }

    pub const fn previous_hash(&self) -> Hash {
        self.previous_hash
    }

    pub const fn transactions_hash(&self) -> Hash {
        self.transactions_hash
    }

    /// Encodes the header in a fixed, documented field order.
    ///
    /// Layout: domain separator || height (8-byte BE) || previous hash
    /// (32 bytes) || transactions hash (32 bytes).
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_DOMAIN.len() + 8 + 32 + 32);
        bytes.extend_from_slice(HEADER_DOMAIN);
        bytes.extend_from_slice(&self.height.to_be_bytes());
        bytes.extend_from_slice(self.previous_hash.as_bytes());
        bytes.extend_from_slice(self.transactions_hash.as_bytes());
        bytes
    }

    /// The block identifier is the SHA-256 hash of the canonical header.
    pub fn hash(&self) -> Hash {
        Hash::digest(&self.canonical_bytes())
    }
}

/// A block contains a header, opaque transactions, and its claimed hash.
///
/// The hash is stored so that received or persisted blocks can later be
/// checked. Validation always recomputes it instead of trusting this field.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    header: BlockHeader,
    transactions: Vec<Transaction>,
    hash: Hash,
}

impl Block {
    /// Builds a block and calculates both transaction commitment and block hash.
    pub fn new(height: u64, previous_hash: Hash, transactions: Vec<Transaction>) -> Self {
        let transactions_hash = hash_transactions(&transactions);
        let header = BlockHeader {
            height,
            previous_hash,
            transactions_hash,
        };
        let hash = header.hash();

        Self {
            header,
            transactions,
            hash,
        }
    }

    pub const fn header(&self) -> &BlockHeader {
        &self.header
    }

    pub fn transactions(&self) -> &[Transaction] {
        &self.transactions
    }

    pub const fn hash(&self) -> Hash {
        self.hash
    }

    /// Recomputes every commitment inside this block.
    pub fn validate(&self) -> Result<(), BlockValidationError> {
        let actual_transactions_hash = hash_transactions(&self.transactions);
        if actual_transactions_hash != self.header.transactions_hash {
            return Err(BlockValidationError::TransactionsHashMismatch);
        }

        if self.header.hash() != self.hash {
            return Err(BlockValidationError::BlockHashMismatch);
        }

        Ok(())
    }
}

/// Hashes the complete transaction list using explicit length prefixes.
///
/// Including the transaction count and each payload length prevents ambiguous
/// concatenations (for example, [ab, c] versus [a, bc]).
fn hash_transactions(transactions: &[Transaction]) -> Hash {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(TRANSACTIONS_DOMAIN);
    bytes.extend_from_slice(&(transactions.len() as u64).to_be_bytes());

    for transaction in transactions {
        let payload = transaction.payload();
        bytes.extend_from_slice(&(payload.len() as u64).to_be_bytes());
        bytes.extend_from_slice(payload);
    }

    Hash::digest(&bytes)
}

/// Reasons why a block's internal commitments do not match its contents.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BlockValidationError {
    TransactionsHashMismatch,
    BlockHashMismatch,
}

impl std::fmt::Display for BlockValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TransactionsHashMismatch => {
                formatter.write_str("transaction data does not match the header commitment")
            }
            Self::BlockHashMismatch => {
                formatter.write_str("block hash does not match the canonical header")
            }
        }
    }
}

impl std::error::Error for BlockValidationError {}

#[cfg(test)]
mod tests {
    use super::{Block, BlockValidationError};
    use crate::{hash::Hash, transaction::Transaction};

    #[test]
    fn block_commits_to_its_transactions() {
        let block = Block::new(
            1,
            Hash::ZERO,
            vec![Transaction::new(b"first".to_vec())],
        );

        assert!(block.validate().is_ok());
    }

    #[test]
    fn changed_transaction_payload_is_detected() {
        let mut block = Block::new(
            1,
            Hash::ZERO,
            vec![Transaction::new(b"original".to_vec())],
        );
        block.transactions[0].payload = b"modified".to_vec();

        assert_eq!(
            block.validate(),
            Err(BlockValidationError::TransactionsHashMismatch)
        );
    }

    #[test]
    fn changed_claimed_block_hash_is_detected() {
        let mut block = Block::new(1, Hash::ZERO, Vec::new());
        block.hash = Hash::digest(b"not the real block hash");

        assert_eq!(
            block.validate(),
            Err(BlockValidationError::BlockHashMismatch)
        );
    }
}
