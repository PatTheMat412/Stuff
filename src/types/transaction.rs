#[derive(Clone, Debug)]
pub struct Transaction{
    pub hash: String,
    pub sender: String,
    pub nonce: u64,
    pub gas_limit: u64, 
    pub max_fee_per_gas: u128,
    pub max_priority_fee_per_gas: u128,
    pub value_to_builder: u128,
    pub raw_tx: Vec<u8>,   


}

impl Transaction {
    pub fn fee_per_gas(&self) -> f64 {
        self.max_priority_fee_per_gas as f64

    }
    pub fn density(&self) -> f64{
        (self.value_to_builder as f64) / (self.gas_limit as f64)
    }
}