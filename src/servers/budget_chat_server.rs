use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::RwLock;
use tracing::{debug, error, info};

type ClientMap = Arc<RwLock<HashMap<String, tokio::sync::mpsc::UnboundedSender<String>>>>;

pub struct BudgetChatServer {
    listener: TcpListener,
    clients: ClientMap,
}

impl BudgetChatServer {
    pub async fn new(port: u16) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        info!("Starting budget chat server on port {}", port);
        Ok(Self {
            listener,
            clients: Arc::new(RwLock::new(HashMap::new())),
        })
    }

    pub async fn run(self) -> Result<()> {
        let clients = self.clients;
        loop {
            match self.listener.accept().await {
                Ok((stream, addr)) => {
                    info!("New connection from: {}", addr);
                    let clients_clone = clients.clone();
                    tokio::spawn(async move {
                        if let Err(e) = handle_connection(stream, clients_clone).await {
                            error!("Failed to handle connection: {}", e);
                        }
                    });
                }
                Err(e) => {
                    error!("Failed to accept connection: {}", e);
                }
            }
        }
    }
}

async fn handle_connection(stream: TcpStream, clients: ClientMap) -> Result<()> {
    let (reader, writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut writer = writer;

    // Ask for username
    writer.write_all(b"What's your username?\n").await?;

    let mut username_line = String::new();
    reader.read_line(&mut username_line).await?;
    let username = username_line.trim().to_string();

    // Validate username
    if !username.chars().all(|c| c.is_alphanumeric()) || username.is_empty() {
        writer.write_all(b"Invalid username\n").await?;
        return Ok(());
    }

    debug!("Username {} connected", username);

    // Create channel for this client
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<String>();

    // Announce new user and send room info
    {
        let mut clients_guard = clients.write().await;

        // Get list of existing users
        let user_list: Vec<String> = clients_guard.keys().cloned().collect();

        // Send join message to all existing clients
        for (_, client_tx) in clients_guard.iter() {
            let _ = client_tx.send(format!("* {} has entered the room\n", username));
        }

        // Add new client
        clients_guard.insert(username.clone(), tx);

        // Send room info to new client
        if user_list.is_empty() {
            writer.write_all(b"* The room contains: \n").await?;
        } else {
            let users = user_list.join(", ");
            writer.write_all(format!("* The room contains: {}\n", users).as_bytes()).await?;
        }
    }

    // Spawn task to handle outgoing messages
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if writer.write_all(msg.as_bytes()).await.is_err() {
                break;
            }
        }
    });

    // Handle incoming messages
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => {
                // Connection closed
                break;
            }
            Ok(_) => {
                let message = line.trim();
                if !message.is_empty() {
                    let clients_guard = clients.read().await;
                    for (other_username, client_tx) in clients_guard.iter() {
                        if other_username != &username {
                            let _ = client_tx.send(format!("[{}] {}\n", username, message));
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }

    // Clean up on disconnect
    {
        let mut clients_guard = clients.write().await;
        clients_guard.remove(&username);

        // Notify others about the departure
        for (_, client_tx) in clients_guard.iter() {
            let _ = client_tx.send(format!("* {} left\n", username));
        }
    }

    Ok(())
}