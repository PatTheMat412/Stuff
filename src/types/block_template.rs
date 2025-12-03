use super::Transaction;
#[derive(Clone, Debug)]
pub struct BlockTemplate {
    pub txs: Vec<Transaction>,
    pub gas_used: u64,
    pub total_value: u128,
}
 
impl BlockTemplate {
    //init method
    pub fn new() -> Self{
        Self { 
            txs: Vec::new(),
            gas_used: 0,
            total_value: 0 
        }
    }
    //method to add a transaction to the block and update feilds
    pub fn add_tx(&mut self, tx:Transaction){
        self.gas_used += tx.gas_limit;
        self.total_value += tx.value_to_builder;
        self.txs.push(tx)
    }
}