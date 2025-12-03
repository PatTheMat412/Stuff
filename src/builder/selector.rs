use crate::types::{Transaction, BlockTemplate};
use super::mempool::Mempool;

pub struct GreedySelector<'a> {
    pub mempool: &'a Mempool,
    pub block_gas_limit: u64,
}

impl<'a> GreedySelector<'a> {
    pub fn new(mempool: &'a Mempool, block_gas_limit: u64) -> Self {
        Self { mempool, block_gas_limit }
    }

    /// Builds a block template using a simple greedy algorithm:
    /// 1. Get the first valid tx from each sender
    /// 2. Sort them by density (value/gas)
    /// 3. For each candidate, try including its full nonce chain
    pub fn build(&self) -> BlockTemplate {
        let mut template = BlockTemplate::new();
        let mut gas_left = self.block_gas_limit;

        // Step 1: get first valid tx from each sender
        let mut candidates = self.mempool.first_valid_txs();

        // Step 2: sort by value density
        candidates.sort_by(|a, b| {
            b.density()
                .partial_cmp(&a.density())
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        // Step 3: try to include full nonce chains
        for tx in candidates {
            let chain = self.mempool.get_valid_nonce_chain(&tx.sender);

            // compute total gas for chain
            let chain_gas: u64 = chain.iter().map(|t| t.gas_limit).sum();
            if chain_gas > gas_left {
                continue;
            }

            // include entire chain
            for t in chain {
                template.add_tx(t);
            }

            gas_left = self.block_gas_limit - template.gas_used;

            if gas_left == 0 {
                break;
            }
        }

        template
    }
}
