//! 第一阶段本地账本的可执行演示程序。

use nexora::{Blockchain, Transaction};

fn main() {
    // 创建区块高度为零的确定性创世区块。
    let mut chain = Blockchain::new();

    // 第一阶段的交易仍然只是原始字节数据，尚未签名，也不会被执行。
    chain
        .append(vec![Transaction::new(b"first example transaction".to_vec())])
        .expect("a valid transaction block should append");

    chain
        .append(vec![
            Transaction::new(b"second example transaction".to_vec()),
            Transaction::new(b"another transaction in the same block".to_vec()),
        ])
        .expect("a valid transaction block should append");

    println!("Nexora local ledger");
    println!("Blocks: {}", chain.blocks().len());

    for block in chain.blocks() {
        println!(
            "height={} hash={} previous_hash={} transactions={}",
            block.header().height(),
            block.hash(),
            block.header().previous_hash(),
            block.transactions().len()
        );
    }

    chain
        .validate()
        .expect("the local ledger should pass structural validation");
    println!("Ledger validation: OK");
}
