use super::Transaction;

#[derive(Clone, Debug)]
pub struct Bundle {
    pub bundle_id: String, 
    pub txs: Vec<Transaction>,

}

impl Bundle {
    pub fn total_gas(&self) -> u64 {
        //getting total amount of gas within the bundle
        self.txs.iter().map(|tx| tx.gas_limit).sum()
    }
    pub fn total_value(&self) -> u128 {
        //getting total value from each tx
        return self.txs.iter().map(|tx| tx.value_to_builder).sum()

    }
    pub fn density(&self) -> f64 {
        //computing density for optimizing the backpack 
        (self.total_value() as f64) / (self.total_gas() as f64)
    }
}

