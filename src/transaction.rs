//! 第一阶段使用的最简交易容器。
//!
//! 当前阶段的交易只是未经解析的原始字节数据，尚未加入签名、
//! 指令解码，也不会对账户状态执行任何操作。

/// 存储在区块中的原始交易数据。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transaction {
    payload: Vec<u8>,
}

impl Transaction {
    /// 使用任意字节数据创建一笔交易。
    pub fn new(payload: impl Into<Vec<u8>>) -> Self {
        Self {
            payload: payload.into(),
        }
    }

    /// 返回被所属区块提交哈希所覆盖的原始交易字节。
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// 仅供单元测试使用：模拟交易内容在创建区块后被篡改。
    #[cfg(test)]
    pub(crate) fn set_payload_for_test(&mut self, payload: Vec<u8>) {
        self.payload = payload;
    }
}
