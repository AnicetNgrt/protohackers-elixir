use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

#[tokio::test]
async fn test_echo_server() {
    // Start echo server in background
    tokio::spawn(async {
        let server = protohackers::servers::EchoServer::new(15001)
            .await
            .expect("Failed to create echo server");
        let _ = server.run().await;
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Connect and test echo
    let mut stream = TcpStream::connect("127.0.0.1:15001")
        .await
        .expect("Failed to connect to echo server");

    let test_data = b"Hello, Echo Server!";
    stream.write_all(test_data).await.expect("Failed to write");
    stream.shutdown().await.expect("Failed to shutdown");

    let mut buffer = Vec::new();
    stream
        .read_to_end(&mut buffer)
        .await
        .expect("Failed to read");

    assert_eq!(buffer, test_data);
}

#[tokio::test]
async fn test_prime_server() {
    // Start prime server in background
    tokio::spawn(async {
        let server = protohackers::servers::PrimeServer::new(15002)
            .await
            .expect("Failed to create prime server");
        let _ = server.run().await;
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Connect and test prime checking
    let mut stream = TcpStream::connect("127.0.0.1:15002")
        .await
        .expect("Failed to connect to prime server");

    // Test prime number
    stream
        .write_all(br#"{"method":"isPrime","number":7}"#)
        .await
        .expect("Failed to write");
    stream.write_all(b"\n").await.expect("Failed to write newline");

    let mut buffer = [0; 1024];
    let n = stream.read(&mut buffer).await.expect("Failed to read");
    let response = String::from_utf8_lossy(&buffer[..n]);
    assert!(response.contains(r#""prime":true"#));

    // Test non-prime number
    stream
        .write_all(br#"{"method":"isPrime","number":10}"#)
        .await
        .expect("Failed to write");
    stream.write_all(b"\n").await.expect("Failed to write newline");

    let n = stream.read(&mut buffer).await.expect("Failed to read");
    let response = String::from_utf8_lossy(&buffer[..n]);
    assert!(response.contains(r#""prime":false"#));
}

#[tokio::test]
async fn test_prices_server() {
    // Start prices server in background
    tokio::spawn(async {
        let server = protohackers::servers::PricesServer::new(15003)
            .await
            .expect("Failed to create prices server");
        let _ = server.run().await;
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Connect and test price storage/query
    let mut stream = TcpStream::connect("127.0.0.1:15003")
        .await
        .expect("Failed to connect to prices server");

    // Insert some prices
    let insert1 = [b'I', 0, 0, 0, 100, 0, 0, 0, 50]; // timestamp=100, price=50
    stream.write_all(&insert1).await.expect("Failed to insert");

    let insert2 = [b'I', 0, 0, 0, 200, 0, 0, 0, 100]; // timestamp=200, price=100
    stream.write_all(&insert2).await.expect("Failed to insert");

    // Query average
    let query = [b'Q', 0, 0, 0, 50, 0, 0, 1, 0]; // from=50, to=256
    stream.write_all(&query).await.expect("Failed to query");

    let mut response = [0u8; 4];
    stream.read_exact(&mut response).await.expect("Failed to read");

    let avg = i32::from_be_bytes(response);
    assert_eq!(avg, 75); // Average of 50 and 100
}

#[tokio::test]
async fn test_udp_server() {
    use tokio::net::UdpSocket;

    // Start UDP server in background
    tokio::spawn(async {
        let server = protohackers::servers::UdpServer::new(15005)
            .await
            .expect("Failed to create UDP server");
        let _ = server.run().await;
    });

    // Give server time to start
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Create client socket
    let socket = UdpSocket::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind UDP socket");
    socket
        .connect("127.0.0.1:15005")
        .await
        .expect("Failed to connect");

    // Test version query (should return default)
    socket.send(b"version").await.expect("Failed to send");
    let mut buf = [0; 1024];
    let n = socket.recv(&mut buf).await.expect("Failed to receive");
    let response = String::from_utf8_lossy(&buf[..n]);
    assert!(response.contains("version=Protohackers in Rust 1.0"));

    // Store a value
    socket.send(b"foo=bar").await.expect("Failed to send");

    // Retrieve the value
    socket.send(b"foo").await.expect("Failed to send");
    let n = socket.recv(&mut buf).await.expect("Failed to receive");
    let response = String::from_utf8_lossy(&buf[..n]);
    assert_eq!(response, "foo=bar");
}