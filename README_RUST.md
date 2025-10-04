# Protohackers in Rust

This is a Rust implementation of the Protohackers challenges, ported from the original Elixir implementation.

## Overview

The project implements 6 different network servers as part of the Protohackers challenge:

1. **Echo Server** (port 5001) - Echoes back all data received from TCP clients
2. **Prime Server** (port 5002) - JSON-based prime number checking service
3. **Prices Server** (port 5003) - Binary protocol for storing and querying time-series price data
4. **Budget Chat Server** (port 5004) - Multi-client chat server with username validation
5. **UDP Server** (port 5005) - Key-value store over UDP protocol
6. **MITM Server** (port 5006) - Man-in-the-middle proxy that rewrites Boguscoin addresses

## Architecture

The Rust implementation uses:
- **Tokio** for async runtime and networking
- **Serde** for JSON serialization (Prime Server)
- **Tracing** for structured logging
- **Anyhow** for error handling
- **Regex** for pattern matching (MITM Server)

Each server runs concurrently using Tokio's async tasks, similar to the Elixir implementation's supervision tree.

## Key Differences from Elixir

- **Ownership Model**: Rust's ownership system replaces Elixir's actor model
- **Shared State**: Uses `Arc<RwLock<T>>` for concurrent access instead of ETS tables
- **Error Handling**: Explicit `Result` types instead of Elixir's let-it-crash philosophy
- **Async/Await**: Rust's futures-based async model vs Elixir's lightweight processes
- **Type Safety**: Compile-time type checking prevents many runtime errors

## Building and Running

```bash
# Build the project
cargo build

# Run in debug mode
cargo run

# Run in release mode (optimized)
cargo build --release
./target/release/protohackers

# Run tests
cargo test
```

## Testing

Integration tests are provided for each server in `tests/integration_tests.rs`. Tests verify:
- Echo server correctly echoes data
- Prime server validates prime numbers
- Prices server calculates correct averages
- UDP server stores and retrieves key-value pairs

## Project Structure

```
src/
├── main.rs              # Application entry point
├── lib.rs               # Library exports
└── servers/
    ├── mod.rs           # Module definitions
    ├── echo_server.rs   # Echo server implementation
    ├── prime_server.rs  # Prime checking server
    ├── prices_server.rs # Time-series price database
    ├── budget_chat_server.rs # Multi-client chat
    ├── udp_server.rs    # UDP key-value store
    └── mitm_server.rs   # Boguscoin MITM proxy
```

## Performance Considerations

- Each server handles concurrent connections using Tokio tasks
- Buffer limits prevent memory exhaustion (100KB for Echo Server)
- Connection limits can be adjusted (default: unlimited concurrent connections)
- UDP server uses a single socket with async packet handling

## Logging

Set the `RUST_LOG` environment variable to control log levels:
```bash
RUST_LOG=info cargo run        # Info level and above
RUST_LOG=debug cargo run       # Debug level and above
RUST_LOG=protohackers=trace cargo run  # Trace level for this crate
```