use anyhow::Result;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tracing::{debug, error, info};

#[derive(Debug, Deserialize)]
struct Request {
    method: String,
    number: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct Response {
    method: String,
    prime: bool,
}

pub struct PrimeServer {
    listener: TcpListener,
}

impl PrimeServer {
    pub async fn new(port: u16) -> Result<Self> {
        let addr = format!("0.0.0.0:{}", port);
        let listener = TcpListener::bind(&addr).await?;
        info!("Starting prime server on port {}", port);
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
    let (reader, mut writer) = stream.split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => {
                // Connection closed
                break;
            }
            Ok(_) => {
                match serde_json::from_str::<Request>(&line) {
                    Ok(req) if req.method == "isPrime" => {
                        if let Some(number) = req.number.as_f64() {
                            debug!("Received valid request for number: {}", number);
                            let response = Response {
                                method: "isPrime".to_string(),
                                prime: is_prime(number),
                            };
                            let json = serde_json::to_string(&response)?;
                            writer.write_all(json.as_bytes()).await?;
                            writer.write_all(b"\n").await?;
                        } else {
                            debug!("Invalid number type in request");
                            writer.write_all(b"malformed request\n").await?;
                            break;
                        }
                    }
                    _ => {
                        debug!("Received invalid request: {}", line.trim());
                        writer.write_all(b"malformed request\n").await?;
                        break;
                    }
                }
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

    Ok(())
}

fn is_prime(number: f64) -> bool {
    // Floats are not prime
    if number.fract() != 0.0 {
        return false;
    }

    let number = number as i64;

    if number <= 1 {
        return false;
    }

    if number == 2 || number == 3 {
        return true;
    }

    if number % 2 == 0 {
        return false;
    }

    let sqrt = (number as f64).sqrt() as i64;
    for i in (3..=sqrt).step_by(2) {
        if number % i == 0 {
            return false;
        }
    }

    true
}