use anyhow::Result;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{error, info};

pub struct PricesServer {
    listener: TcpListener,
}

impl PricesServer {
    pub async fn new(port: u16) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        info!("Starting prices server on port {}", port);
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
    let mut db = PriceDB::new();
    let mut buffer = [0u8; 9];

    loop {
        match stream.read_exact(&mut buffer).await {
            Ok(_) => {
                match handle_request(&buffer, &mut db).await {
                    Ok(Some(response)) => {
                        stream.write_all(&response).await?;
                    }
                    Ok(None) => {
                        // Insert request, no response
                    }
                    Err(_) => {
                        // Invalid request
                        break;
                    }
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => {
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
                continue;
            }
            Err(e) => {
                return Err(e.into());
            }
        }
    }

    Ok(())
}

async fn handle_request(buffer: &[u8; 9], db: &mut PriceDB) -> Result<Option<[u8; 4]>> {
    if buffer[0] == b'I' {
        // Insert request
        let timestamp = i32::from_be_bytes([buffer[1], buffer[2], buffer[3], buffer[4]]);
        let price = i32::from_be_bytes([buffer[5], buffer[6], buffer[7], buffer[8]]);
        db.add(timestamp, price);
        Ok(None)
    } else if buffer[0] == b'Q' {
        // Query request
        let mintime = i32::from_be_bytes([buffer[1], buffer[2], buffer[3], buffer[4]]);
        let maxtime = i32::from_be_bytes([buffer[5], buffer[6], buffer[7], buffer[8]]);
        let avg = db.query(mintime, maxtime);
        Ok(Some(avg.to_be_bytes()))
    } else {
        Err(anyhow::anyhow!("Invalid request type"))
    }
}

struct PriceDB {
    data: Vec<(i32, i32)>,
}

impl PriceDB {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn add(&mut self, timestamp: i32, price: i32) {
        self.data.push((timestamp, price));
    }

    fn query(&self, from: i32, to: i32) -> i32 {
        let mut sum: i64 = 0;
        let mut count = 0;

        for &(timestamp, price) in &self.data {
            if timestamp >= from && timestamp <= to {
                sum += price as i64;
                count += 1;
            }
        }

        if count == 0 {
            0
        } else {
            (sum / count) as i32
        }
    }
}