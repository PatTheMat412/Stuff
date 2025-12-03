pub mod mempool;
pub mod selector;
pub mod ingestion;
pub struct BuilderConfig{
    pub block_gas_limit: u64,
}

pub trait BlockBuilder {
    fn build_block(&self) -> Result<(), String>;
}

pub struct SimpleBuilder{
    pub config: BuilderConfig,
}

impl SimpleBuilder{
    //init method
    pub fn new(block_gas_limit: u64) -> Self {
        Self {
            config: BuilderConfig { block_gas_limit },
        }
    }
}

impl BlockBuilder for SimpleBuilder {
    fn build_block(&self) -> Result<(), String> {
        Ok(())
    
        //this will eventually read the mempool, run selector, and then return a full BlockTemplate
    }
}

