# Protohackers

[![Elixir](https://img.shields.io/badge/Elixir-4B275F?style=flat&logo=elixir&logoColor=white)](https://elixir-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat)](https://opensource.org/licenses/MIT)

Solutions to the [Protohackers](https://protohackers.com) network programming challenges using Elixir and OTP.

Following along with [Andrea Leopardi's video series](https://www.youtube.com/playlist?list=PLd7I3U4fDsULTLqbRAkWzA002-IzMe8fl).

## Challenges

| Problem | Name | Protocol | Status |
|---------|------|----------|--------|
| 0 | Smoke Test | TCP | ✅ Complete |
| 1 | Prime Time | TCP | ✅ Complete |
| 2 | Means to an End | TCP | ✅ Complete |
| 3 | Budget Chat | TCP | ✅ Complete |
| 4 | Unusual Database | UDP | ✅ Complete |
| 5 | Mob in the Middle | TCP | ✅ Complete |

## Quick Start

```bash
# Clone the repository
git clone <repository-url>
cd protohackers-elixir

# Install dependencies
mix deps.get

# Run the interactive shell
iex -S mix

# Test with netcat (in another terminal)
echo "Hello, World!" | nc localhost 5000
```

## Running Individual Servers

```elixir
# In IEx console:
{:ok, _} = Protohackers.EchoServer.start_link(port: 5000)
{:ok, _} = Protohackers.PrimerServer.start_link(port: 5001)
{:ok, _} = Protohackers.PricesServer.start_link(port: 5002)
{:ok, _} = Protohackers.BudgetChatServer.start_link(port: 5003)
{:ok, _} = Protohackers.UdpServer.start_link(port: 5004)
{:ok, _} = Protohackers.Mitm.Proxy.start_link(port: 5005)
```

## Testing

```bash
# Run all tests
mix test

# Run with coverage
mix test --cover

# Run specific test
mix test test/protohackers/echo_server_test.exs
```

## Deploy to Fly.io

```bash
# Install Fly CLI
curl -L https://fly.io/install.sh | sh

# Authenticate
fly auth login

# Launch app (first time only)
fly launch

# Deploy
fly deploy

# Check logs
fly logs --tail
```

## Project Structure

```
lib/protohackers/
├── application.ex          # OTP Application
├── echo_server.ex          # Problem 0
├── primer_server.ex        # Problem 1
├── prices_server/          # Problem 2
│   ├── server.ex
│   └── connection.ex
├── budget_chat_server.ex   # Problem 3
├── udp_server.ex          # Problem 4
└── mitm/                   # Problem 5
    ├── proxy.ex
    └── rewriter.ex
```

## Why Elixir?

- **Concurrent by design**: Millions of lightweight processes
- **Fault-tolerant**: Supervisor trees restart failed processes
- **No shared state**: Message passing between isolated processes
- **Hot code reloading**: Deploy without dropping connections

## Resources

- [Protohackers.com](https://protohackers.com) - Official challenges
- [Andrea's Videos](https://www.youtube.com/playlist?list=PLd7I3U4fDsULTLqbRAkWzA002-IzMe8fl) - Step-by-step solutions
- [Elixir Documentation](https://hexdocs.pm/elixir) - Official docs
- [OTP Design Principles](https://www.erlang.org/doc/design_principles/des_princ.html) - Learn about supervisors

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

MIT License - See [LICENSE](LICENSE) file for details.