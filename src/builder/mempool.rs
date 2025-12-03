use std::collections::{HashMap, BTreeMap};
use crate::types::Transaction;

pub struct Mempool{
    pub by_sender: HashMap<String, BTreeMap<u64, Transaction>>,
}

impl Mempool{
    //init method
    pub fn new() -> Self{
        Self {
            by_sender: HashMap::new(),
        }
    }

    //add tx to the mempool
    pub fn add_transaction(&mut self, tx: Transaction) {
        let entry: &mut BTreeMap<u64, Transaction> = self
            .by_sender
            .entry(tx.sender.clone())
            .or_insert(BTreeMap::new());

        entry.insert(tx.nonce, tx);
    }

    //gets a vector of valid nonce chains 
    pub fn get_valid_nonce_chain(&self, sender: &str) -> Vec<Transaction> {
        let Some(chain) = self.by_sender.get(sender) else {
            return Vec::new()
        };
        let mut result = Vec::new();
        let mut expected = None;
        
        for(nonce, tx) in chain.iter() {
            match expected {
                none => expected = Some(*nonce),
                Some(en) => {
                    if *nonce != en { break; }
                }
            }
            result.push(tx.clone());
            expected = Some(nonce + 1);
        }
        return result
    }
    //gets only the first valid tx from the chain of each sender 
    pub fn first_valid_txs(&self) -> Vec<Transaction> {
        let mut result = Vec::new();

        for(sender,chain) in self.by_sender.iter() {
            if let Some((_, tx)) = chain.iter().next() {
                result.push(tx.clone());
            }
        }
        return result 
    }

    //flatten all txs 
    pub fn all_txs(&self) -> Vec<Transaction> {
        let mut result = Vec::new();

        for chain in self.by_sender.values() {
            for tx in chain.values() {
                result.push(tx.clone())
            }
        }
        return result
    }

}

