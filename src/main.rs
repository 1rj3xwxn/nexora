//! Small executable demonstration of the Phase 1 local ledger.

use nexora::{Blockchain, Transaction};

fn main() {
    // Start with the deterministic genesis block (height zero).
    let mut chain = Blockchain::new();

    // Transactions are still opaque bytes in Phase 1; they are not signed or run.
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
