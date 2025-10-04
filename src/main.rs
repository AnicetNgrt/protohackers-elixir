mod servers;

use anyhow::Result;
use servers::{BudgetChatServer, EchoServer, MitmServer, PricesServer, PrimeServer, UdpServer};
use tracing::{error, info};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("protohackers=info".parse().unwrap()),
        )
        .init();

    info!("Starting Protohackers servers...");

    // Start all servers concurrently
    let echo_server = tokio::spawn(async {
        let server = EchoServer::new(5001).await.expect("Failed to create echo server");
        if let Err(e) = server.run().await {
            error!("Echo server error: {}", e);
        }
    });

    let prime_server = tokio::spawn(async {
        let server = PrimeServer::new(5002).await.expect("Failed to create prime server");
        if let Err(e) = server.run().await {
            error!("Prime server error: {}", e);
        }
    });

    let prices_server = tokio::spawn(async {
        let server = PricesServer::new(5003).await.expect("Failed to create prices server");
        if let Err(e) = server.run().await {
            error!("Prices server error: {}", e);
        }
    });

    let budget_chat_server = tokio::spawn(async {
        let server = BudgetChatServer::new(5004)
            .await
            .expect("Failed to create budget chat server");
        if let Err(e) = server.run().await {
            error!("Budget chat server error: {}", e);
        }
    });

    let udp_server = tokio::spawn(async {
        let server = UdpServer::new(5005).await.expect("Failed to create UDP server");
        if let Err(e) = server.run().await {
            error!("UDP server error: {}", e);
        }
    });

    let mitm_server = tokio::spawn(async {
        let server = MitmServer::new(5006).await.expect("Failed to create MITM server");
        if let Err(e) = server.run().await {
            error!("MITM server error: {}", e);
        }
    });

    // Wait for all servers (they should run indefinitely)
    tokio::select! {
        _ = echo_server => {},
        _ = prime_server => {},
        _ = prices_server => {},
        _ = budget_chat_server => {},
        _ = udp_server => {},
        _ = mitm_server => {},
    }

    Ok(())
}