//! 内存区块链及其结构验证逻辑。

use crate::{
    block::{Block, BlockValidationError},
    hash::Hash,
    transaction::Transaction,
};

/// 按顺序保存在内存中的简易区块链。
///
/// 此类型只检查账本结构，不负责实现共识、交易签名、
/// 账户执行或网络同步。
#[derive(Clone, Debug)]
pub struct Blockchain {
    blocks: Vec<Block>,
}

impl Blockchain {
    /// 创建一条新链，并在高度零处放入一个空的创世区块。
    pub fn new() -> Self {
        Self {
            blocks: vec![Block::new(0, Hash::ZERO, Vec::new())],
        }
    }

    /// 按账本顺序返回所有区块。
    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// 返回当前链的最新区块。有效的 Blockchain 始终包含创世区块。
    pub fn tip(&self) -> &Block {
        self.blocks
            .last()
            .expect("Blockchain always contains a genesis block")
    }

    /// 使用给定的原始交易列表创建并追加一个新区块。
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

    /// 验证一个已经构造好的区块，并在验证通过后将其追加到链上。
    ///
    /// 未来网络模块从其他节点收到未经信任的候选区块后，
    /// 可以通过这个入口进行结构验证和追加。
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

    /// 检查创世区块、每个区块的内部哈希，以及相邻区块之间的链接关系。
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

/// 追加候选区块或验证整条链时可能出现的错误。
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
