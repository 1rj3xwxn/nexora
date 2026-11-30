//! Nexora 第一阶段的本地账本实现。
//!
//! 第一阶段暂不包含账户模型、数字签名、交易执行运行时、网络、
//! 验证者集合或共识协议。

pub mod block;
pub mod blockchain;
pub mod hash;
pub mod transaction;

pub use block::{Block, BlockHeader, BlockValidationError};
pub use blockchain::{Blockchain, LedgerError};
pub use hash::Hash;
pub use transaction::Transaction;
