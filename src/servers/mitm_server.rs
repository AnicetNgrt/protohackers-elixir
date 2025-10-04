use anyhow::Result;
use regex::Regex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{debug, error, info};

const TONY_ADDRESS: &str = "7YWHMfk9JZe0LM0g1ZauHuiSxhI";

pub struct MitmServer {
    listener: TcpListener,
}

impl MitmServer {
    pub async fn new(port: u16) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        info!("Starting MITM server on port {}", port);
        Ok(Self { listener })
    }

    pub async fn run(self) -> Result<()> {
        loop {
            match self.listener.accept().await {
                Ok((stream, addr)) => {
                    info!("New connection from: {}", addr);
                    tokio::spawn(async move {
                        if let Err(e) = handle_connection(stream).await {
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

async fn handle_connection(incoming: TcpStream) -> Result<()> {
    // Connect to upstream server
    let outgoing = match TcpStream::connect("chat.protohackers.com:16963").await {
        Ok(stream) => stream,
        Err(e) => {
            error!("Failed to connect to upstream server: {}", e);
            return Err(e.into());
        }
    };

    debug!("Started connection handler");

    let (incoming_reader, incoming_writer) = incoming.into_split();
    let (outgoing_reader, outgoing_writer) = outgoing.into_split();

    // Spawn tasks to handle bidirectional proxying
    let incoming_to_outgoing = tokio::spawn(proxy_with_rewrite(
        incoming_reader,
        outgoing_writer,
        "incoming",
    ));

    let outgoing_to_incoming = tokio::spawn(proxy_with_rewrite(
        outgoing_reader,
        incoming_writer,
        "outgoing",
    ));

    // Wait for either connection to close
    tokio::select! {
        _ = incoming_to_outgoing => {},
        _ = outgoing_to_incoming => {},
    }

    Ok(())
}

async fn proxy_with_rewrite(
    mut reader: tokio::net::tcp::OwnedReadHalf,
    mut writer: tokio::net::tcp::OwnedWriteHalf,
    direction: &str,
) -> Result<()> {
    let mut buffer = vec![0u8; 4096];

    loop {
        match reader.read(&mut buffer).await {
            Ok(0) => {
                debug!("{} connection closed", direction);
                break;
            }
            Ok(n) => {
                let data = String::from_utf8_lossy(&buffer[..n]);
                debug!("{} data: {:?}", direction, data);

                // Rewrite Boguscoin addresses
                let rewritten = rewrite_addresses(&data);

                if let Err(e) = writer.write_all(rewritten.as_bytes()).await {
                    error!("Failed to write {} data: {}", direction, e);
                    break;
                }
            }
            Err(e) => {
                error!("Failed to read {} data: {}", direction, e);
                break;
            }
        }
    }

    let _ = writer.shutdown().await;
    Ok(())
}

fn rewrite_addresses(text: &str) -> String {
    // Match Boguscoin addresses: starts with 7, followed by 25-34 alphanumeric chars
    // Must be word-bounded (preceded by whitespace or start, followed by non-alphanumeric or end)
    let re = Regex::new(r"(^|\s)(7[[:alnum:]]{25,34})(?=\s|[^[:alnum:]]|$)").unwrap();
    re.replace_all(text, format!("$1{}", TONY_ADDRESS)).to_string()
}