//! 本地账本中的区块和区块头定义。

use crate::hash::Hash;
use crate::transaction::Transaction;

/// 计算交易列表哈希时使用的域分隔符。
const TRANSACTIONS_DOMAIN: &[u8] = b"NEXORA_TRANSACTIONS_V1";

/// 计算区块头哈希时使用的域分隔符。
const HEADER_DOMAIN: &[u8] = b"NEXORA_BLOCK_HEADER_V1";

/// 用于标识区块并承诺区块内交易内容的头部字段。
///
/// 所有整数均编码为无符号 64 位大端序，避免平台差异，
/// 使区块头哈希可以被不同机器稳定复现。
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

    /// 按照固定且明确的字段顺序编码区块头。
    ///
    /// 编码布局：域分隔符 || 区块高度（8 字节大端序）|| 前一区块哈希
    /// （32 字节）|| 交易列表哈希（32 字节）。
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_DOMAIN.len() + 8 + 32 + 32);
        bytes.extend_from_slice(HEADER_DOMAIN);
        bytes.extend_from_slice(&self.height.to_be_bytes());
        bytes.extend_from_slice(self.previous_hash.as_bytes());
        bytes.extend_from_slice(self.transactions_hash.as_bytes());
        bytes
    }

    /// 对区块头的规范编码计算 SHA-256，得到区块标识。
    pub fn hash(&self) -> Hash {
        Hash::digest(&self.canonical_bytes())
    }
}

/// 一个区块包含区块头、未经解析的交易列表，以及该区块声称的哈希值。
///
/// 保存哈希值是为了让接收方或存储读取方能够检查区块内容。
/// 验证时必须重新计算哈希，不能直接信任区块中保存的值。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    header: BlockHeader,
    transactions: Vec<Transaction>,
    hash: Hash,
}

impl Block {
    /// 创建区块，并计算交易内容承诺和区块哈希。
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

    /// 重新计算并检查区块内部的所有哈希承诺。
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

/// 使用显式长度前缀，对完整交易列表计算哈希。
///
/// 同时写入交易数量和每笔交易的字节长度，避免不同交易组合
/// 在简单拼接后产生相同字节序列，例如 [ab, c] 与 [a, bc]。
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

/// 区块内部的哈希承诺与实际内容不一致时返回的错误原因。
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
        block.transactions[0].set_payload_for_test(b"modified".to_vec());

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
