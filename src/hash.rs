//! 本地账本使用的哈希基础类型。
//!
//! 第一阶段使用固定长度的 SHA-256 摘要。字节表示和域分隔符均显式定义，
//! 确保不同机器计算出的哈希一致，且不依赖 JSON 或 Rust 内存布局。


use sha2::{Digest, Sha256};

/// 256 位密码学摘要。
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct Hash([u8; 32]);

impl Hash {
    /// 全零哈希仅用作创世区块的前序区块哈希。
    pub const ZERO: Self = Self([0; 32]);

    /// 使用 SHA-256 对给定的精确字节序列计算哈希。
    ///
    /// 当相同字节序列可能代表不同类型的协议数据时，调用方应添加域分隔符，
    /// 以区分不同用途。
    pub fn digest(bytes: &[u8]) -> Self {
        let digest = Sha256::digest(bytes);
        let mut bytes = [0_u8; 32];
        bytes.copy_from_slice(&digest);
        Self(bytes)
    }

    /// 返回原始的 32 字节摘要。
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// 将摘要格式化为 64 个小写十六进制字符。
    pub fn to_hex(self) -> String {
        let mut output = String::with_capacity(64);
        for byte in self.0 {
            use std::fmt::Write;
            // 写入 String 不会失败。
            write!(&mut output, "{byte:02x}").expect("writing to String cannot fail");
        }
        output
    }
}

impl std::fmt::Debug for Hash {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Hash({})", self.to_hex())
    }
}

impl std::fmt::Display for Hash {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.to_hex())
    }
}

#[cfg(test)]
mod tests {
    use super::Hash;

    #[test]
    fn sha256_digest_is_stable() {
        // 空字节串对应的标准 SHA-256 测试向量。
        assert_eq!(
            Hash::digest(b"").to_hex(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn different_inputs_produce_different_test_digests() {
        assert_ne!(Hash::digest(b"alpha"), Hash::digest(b"beta"));
    }
}
