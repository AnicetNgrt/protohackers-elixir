use anyhow::Result;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::UdpSocket;
use tokio::sync::RwLock;
use tracing::{debug, error, info};

pub struct UdpServer {
    socket: Arc<UdpSocket>,
    store: Arc<RwLock<HashMap<String, String>>>,
}

impl UdpServer {
    pub async fn new(port: u16) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let socket = UdpSocket::bind(&addr).await?;
        info!("Starting UDP server on port {}", port);

        let mut store = HashMap::new();
        store.insert("version".to_string(), "Protohackers in Rust 1.0".to_string());

        Ok(Self {
            socket: Arc::new(socket),
            store: Arc::new(RwLock::new(store)),
        })
    }

    pub async fn run(self) -> Result<()> {
        let mut buf = vec![0u8; 1000];

        loop {
            match self.socket.recv_from(&mut buf).await {
                Ok((len, addr)) => {
                    let packet = String::from_utf8_lossy(&buf[..len]).to_string();
                    debug!("Received UDP packet from {}: {}", addr, packet);

                    // Handle the packet
                    self.handle_packet(packet, addr).await;
                }
                Err(e) => {
                    error!("Failed to receive UDP packet: {}", e);
                }
            }
        }
    }

    async fn handle_packet(&self, packet: String, addr: SocketAddr) {
        let parts: Vec<&str> = packet.splitn(2, '=').collect();

        match parts.as_slice() {
            [key, _value] if *key == "version" => {
                // Ignore version key writes
            }
            [key, value] => {
                // Store the key-value pair
                let mut store = self.store.write().await;
                store.insert(key.to_string(), value.to_string());
            }
            [key] => {
                // Retrieve the value for the key
                let store = self.store.read().await;
                let value = store.get(*key).map(|v| v.as_str()).unwrap_or("");
                let response = format!("{}={}", key, value);

                if let Err(e) = self.socket.send_to(response.as_bytes(), addr).await {
                    error!("Failed to send UDP response: {}", e);
                }
            }
            _ => {
                // Invalid packet format
            }
        }
    }
}