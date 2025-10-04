use anyhow::Result;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{error, info};

const BUFFER_LIMIT: usize = 100 * 1024; // 100KB

pub struct EchoServer {
    listener: TcpListener,
}

impl EchoServer {
    pub async fn new(port: u16) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        info!("Starting echo server on port {}", port);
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

async fn handle_connection(mut stream: TcpStream) -> Result<()> {
    let mut buffer = Vec::new();
    let mut temp_buf = [0; 4096];

    loop {
        match stream.read(&mut temp_buf).await {
            Ok(0) => {
                // Connection closed
                break;
            }
            Ok(n) => {
                if buffer.len() + n > BUFFER_LIMIT {
                    error!("Buffer overflow");
                    return Err(anyhow::anyhow!("Buffer overflow"));
                }
                buffer.extend_from_slice(&temp_buf[..n]);
            }
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                break;
            }
            Err(e) => {
                return Err(e.into());
            }
        }
    }

    // Echo back all received data
    stream.write_all(&buffer).await?;
    stream.shutdown().await?;

    Ok(())
}