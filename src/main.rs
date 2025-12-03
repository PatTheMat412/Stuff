use std::sync::Arc;
use tokio;

use patbuilder::builder::mempool::Mempool;
use patbuilder::builder::ingestion::Ingestion;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let ws_url = "wss://ethereum.publicnode.com"; 

    let mempool = Arc::new(tokio::sync::Mutex::new(Mempool::new()));
    let ingestor = Ingestion::new(ws_url).await?;

    println!("Starting ingestion...");

    // Start mempool ingestion loop
    ingestor.start_mempool_stream(mempool.clone()).await?;

    Ok(())
    
}

