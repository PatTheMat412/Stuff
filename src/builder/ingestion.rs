use ethers::prelude::*;
use ethers::providers::{Provider, Ws};
use std::sync::Arc;

use crate::types::Transaction;
use super::mempool::Mempool;
const MAX_SIZE:usize = 100;
pub struct Ingestion {
    provider: Arc<Provider<Ws>>,
    running: bool,
}

impl Ingestion{
    //init method 
    pub async fn new(ws_url: &str) -> anyhow::Result<Self> {
        let provider = Provider::<Ws>::connect(ws_url).await?;
        Ok(Self {
            provider: Arc::new(provider), 
            running: false,
        })
    }

    //sub to mempool tx hashes, fetch full txs, convert, put into own mempool
    pub async fn start_mempool_stream(&self, mempool: Arc<tokio::sync::Mutex<Mempool>>) -> anyhow::Result<()> {
        let mut sub = self.provider.subscribe_pending_txs().await?;
        println!("We're in!");

        while let Some(tx_hash) = sub.next().await {
            {
                let mp = mempool.lock().await;
                if mp.all_txs().len() > MAX_SIZE {
                    break;
                }
            }
             let provider = self.provider.clone();
             let mempool = mempool.clone();

             tokio::spawn(async move {
                 if let Ok(Some(etx)) = provider.get_transaction(tx_hash).await {
                     if let Some(tx) = convert_tx(etx) {
                         let mut mp = mempool.lock().await;
                         mp.add_transaction(tx);
                         println!("Mempool size = {}", mp.all_txs().len());
                     }
                 }
             });
        }
        Ok(())
    }

}

fn convert_tx(etx: ethers::types::Transaction) -> Option<Transaction> {
    Some(Transaction {
      hash: format!("{:?}", etx.hash),
        nonce: etx.nonce.as_u64(),
        sender: etx.from.to_string(),
        gas_limit: etx.gas.as_u64(),
        max_fee_per_gas: etx.max_fee_per_gas?.as_u128(),
        max_priority_fee_per_gas: etx.max_priority_fee_per_gas?.as_u128(),
        value_to_builder: 0, // we'll fill this after simulation
        raw_tx: etx.rlp().to_vec(),
    })
}