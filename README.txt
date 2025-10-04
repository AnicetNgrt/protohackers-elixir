════════════════════════════════════════════════════════════════
  ____            _        _                _
 |  _ \ _ __ ___ | |_ ___ | |__   __ _  ___| | _____ _ __ ___
 | |_) | '__/ _ \| __/ _ \| '_ \ / _` |/ __| |/ / _ \ '__/ __|
 |  __/| | | (_) | || (_) | | | | (_| | (__|   <  __/ |  \__ \
 |_|   |_|  \___/ \__\___/|_| |_|\__,_|\___|_|\_\___|_|  |___/

         Network Programming Challenges × Elixir OTP
════════════════════════════════════════════════════════════════

ELITE NETWORK PROGRAMMING CHALLENGES SOLVED WITH ELIXIR'S SUPERPOWERS

Badges:
- Elixir: https://elixir-lang.org
- OTP Powered: https://www.erlang.org/doc/design_principles/des_princ.html
- Deployed on Fly.io: https://fly.io
- License: MIT (https://opensource.org/licenses/MIT)
- PRs Welcome: http://makeapullrequest.com

────────────────────────────────────────────────────────────────

"Protohackers is like LeetCode had a baby with netcat and raised it on a steady diet of TCP/IP and distributed systems theory."

Welcome to my implementation of the Protohackers challenges – a gauntlet of network programming problems that push the boundaries of what's possible with concurrent systems. This repository showcases battle-tested solutions using Elixir's actor model and OTP principles.

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

WHAT IS THIS?

Network Problems → meets → Elixir/OTP → creates → Concurrent Magic → solves → Protohackers → produces → Network Wizardry

Protohackers is a series of increasingly devious network protocol challenges that will make you question everything you know about TCP, UDP, and distributed systems. Each challenge is a real-world scenario disguised as a coding problem.

This implementation follows along with Andrea Leopardi's excellent video series:
https://www.youtube.com/playlist?list=PLd7I3U4fDsULTLqbRAkWzA002-IzMe8fl

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

CHALLENGES CONQUERED

┌─────────────────────────────────────────────────────────────────────────────┐
│ Challenge              │ Protocol │ Description                           │
├─────────────────────────────────────────────────────────────────────────────┤
│ 0. Smoke Test         │ TCP      │ Echo server – the "Hello World"      │
│                       │          │ of network programming                │
│                       │          │ Status: ✅ Complete                  │
├─────────────────────────────────────────────────────────────────────────────┤
│ 1. Prime Time         │ TCP      │ JSON-based prime number checker      │
│                       │          │ with malformed input handling        │
│                       │          │ Status: ✅ Complete                  │
├─────────────────────────────────────────────────────────────────────────────┤
│ 2. Means to an End    │ TCP      │ Binary protocol for time-series      │
│                       │          │ price tracking                        │
│                       │          │ Status: ✅ Complete                  │
├─────────────────────────────────────────────────────────────────────────────┤
│ 3. Budget Chat        │ TCP      │ Multi-user chat room with            │
│                       │          │ presence tracking                     │
│                       │          │ Status: ✅ Complete                  │
├─────────────────────────────────────────────────────────────────────────────┤
│ 4. Unusual Database   │ UDP      │ Key-value store over UDP with        │
│                       │          │ version conflicts                     │
│                       │          │ Status: ✅ Complete                  │
├─────────────────────────────────────────────────────────────────────────────┤
│ 5. Mob in the Middle  │ TCP      │ MITM proxy that rewrites             │
│                       │          │ cryptocurrency addresses              │
│                       │          │ Status: ✅ Complete                  │
└─────────────────────────────────────────────────────────────────────────────┘

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

WHY ELIXIR?

# While others struggle with threads and locks...
# We spawn millions of processes like it's nothing
{:ok, pid} = Task.start(fn -> handle_universe() end)

# Your competitors: Managing thread pools
# You: spawn spawn spawn spawn spawn

The Elixir Advantage:
┌───────────────────────┬─────────────────────────┬──────────────────────────┐
│ Feature              │ Traditional Approach     │ Elixir/OTP Way          │
├───────────────────────┼─────────────────────────┼──────────────────────────┤
│ Concurrency          │ Thread pools,           │ Millions of lightweight │
│                      │ locks, mutexes          │ processes               │
│ Error Handling       │ Try-catch everywhere    │ Let it crash +          │
│                      │                         │ Supervisors             │
│ State Management     │ Shared mutable state    │ Message passing,        │
│                      │                         │ no sharing              │
│ Scaling              │ Vertical               │ Horizontal              │
│                      │ (bigger servers)        │ (more nodes)            │
│ Hot Updates          │ Restart everything      │ Deploy without dropping │
│                      │                         │ connections             │
└───────────────────────┴─────────────────────────┴──────────────────────────┘

Performance Stats:
┌─────────────────────────────────────────┐
│ Concurrent Connections: 1,000,000+     │
│ Memory per Process:     ~2KB           │
│ Context Switch Time:    ~1 microsecond │
│ Message Passing:        300M msgs/sec  │
│ Uptime:                 99.9999%       │
└─────────────────────────────────────────┘

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

QUICK START

Prerequisites:

  # Check your Elixir version (need 1.14+)
  $ elixir --version
  Erlang/OTP 25 [erts-13.0] [source] [64-bit] [smp:8:8]
  Elixir 1.14.0 (compiled with Erlang/OTP 25)

  # Don't have Elixir? Install it:
  # macOS
  brew install elixir

  # Ubuntu/Debian
  sudo apt-get install elixir

  # Arch Linux
  pacman -S elixir

  # Or use asdf for version management
  asdf plugin-add elixir
  asdf install elixir latest

Get It Running in 60 Seconds:

  # 1. Clone this repository
  git clone <repository-url>
  cd protohackers-elixir

  # 2. Install dependencies (minimal footprint)
  mix deps.get

  # 3. Launch the interactive shell
  iex -S mix

  # 4. Test it's alive! (in another terminal)
  echo "Hello, Protohackers!" | nc localhost 5000
  # Response: Hello, Protohackers!

Run Individual Servers:

  # In IEx console, start any challenge server:

  # Problem 0: Echo Server
  {:ok, _} = Protohackers.EchoServer.start_link(port: 5000)

  # Problem 1: Prime Time
  {:ok, _} = Protohackers.PrimerServer.start_link(port: 5001)

  # Problem 2: Means to an End
  {:ok, _} = Protohackers.PricesServer.start_link(port: 5002)

  # Problem 3: Budget Chat
  {:ok, _} = Protohackers.BudgetChatServer.start_link(port: 5003)

  # Problem 4: Unusual Database
  {:ok, _} = Protohackers.UdpServer.start_link(port: 5004)

  # Problem 5: Mob in the Middle
  {:ok, _} = Protohackers.Mitm.Proxy.start_link(port: 5005)

Testing:

  # Run the full test suite
  mix test

  # Run with coverage report
  mix test --cover

  # Run specific test file
  mix test test/protohackers/echo_server_test.exs

  # Run tests with detailed output
  mix test --trace

  # Watch mode (requires file watcher)
  mix test.watch

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

DEPLOY TO PRODUCTION

Powered by Fly.io

Ready to unleash this on the internet? We're using Fly.io because they understand Elixir's clustering superpowers.

Deployment Instructions:

  # 1. Install Fly CLI
  curl -L https://fly.io/install.sh | sh

  # 2. Authenticate
  fly auth login

  # 3. Launch your app (first time only)
  fly launch
  # Answer the prompts:
  # - Choose app name
  # - Select region (closest to you)
  # - Don't add PostgreSQL
  # - Don't add Redis

  # 4. Deploy your code
  fly deploy

  # 5. Monitor deployment
  fly logs --tail

  # 6. Scale horizontally
  fly scale count 3  # Run 3 instances

  # 7. Check status
  fly status

Access Your Deployed Servers:

  Echo Server:      your-app.fly.dev:5000
  Prime Time:       your-app.fly.dev:5001
  Means to an End:  your-app.fly.dev:5002
  Budget Chat:      your-app.fly.dev:5003
  Unusual Database: your-app.fly.dev:5004
  MITM Proxy:       your-app.fly.dev:5005

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

ARCHITECTURE HIGHLIGHTS

        ┌──────────────────────────────────────────┐
        │          Application Supervisor          │
        └──────────────┬───────────────────────────┘
                       │
        ┌──────────────┴───────────────────────────┐
        │                                           │
   ┌────▼──────┐                          ┌────────▼────────┐
   │  Acceptor │                          │ Connection Pool │
   │  Process  │                          │   Supervisor    │
   └─────┬─────┘                          └────────┬────────┘
         │                                          │
         │ Spawns on connect                       │
         │                                          │
   ┌─────▼─────┐  ┌───────────┐  ┌───────────┐   │
   │  Client   │  │  Client   │  │  Client   │◄──┘
   │ Process 1 │  │ Process 2 │  │ Process N │
   └───────────┘  └───────────┘  └───────────┘

   If one crashes, others continue unaffected

Core Design Principles:

┌──────────────────────┬────────────────────────┬───────────────────┐
│ Component           │ Purpose                │ OTP Pattern       │
├──────────────────────┼────────────────────────┼───────────────────┤
│ Application         │ Top-level container    │ Application       │
│                     │                        │ behaviour         │
│ Acceptor            │ Listen for TCP/UDP     │ Task under        │
│                     │ connections            │ supervisor        │
│ Connection Handler  │ Manage individual      │ GenServer or      │
│                     │ client                 │ raw process       │
│ Supervisor          │ Restart failed         │ Supervisor        │
│                     │ processes              │ behaviour         │
│ Registry            │ Track active           │ Registry or ETS   │
│                     │ connections            │                   │
└──────────────────────┴────────────────────────┴───────────────────┘

Code Organization:

  lib/protohackers/
  ├── application.ex          # OTP Application entry point
  ├── echo_server.ex          # Problem 0: Simple echo
  ├── primer_server.ex        # Problem 1: Prime checker
  ├── prices_server/          # Problem 2: Complex state
  │   ├── server.ex
  │   └── connection.ex
  ├── budget_chat_server.ex   # Problem 3: Multi-user chat
  ├── udp_server.ex          # Problem 4: UDP key-value
  └── mitm/                  # Problem 5: Proxy madness
      ├── proxy.ex
      └── rewriter.ex

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

LEARNING RESOURCES

Watch the Master at Work:
Andrea Leopardi's Protohackers Series on YouTube:
https://www.youtube.com/playlist?list=PLd7I3U4fDsULTLqbRAkWzA002-IzMe8fl

Essential Resources:
- Andrea's Videos: Step-by-step solutions with deep insights
  https://www.youtube.com/playlist?list=PLd7I3U4fDsULTLqbRAkWzA002-IzMe8fl

- Protohackers.com: Official challenges and leaderboard
  https://protohackers.com

- Elixir in Action: Master OTP patterns (Intermediate)
  https://www.manning.com/books/elixir-in-action-second-edition

- Designing Elixir Systems: Architecture at scale (Advanced)
  https://pragprog.com/titles/jgotp/designing-elixir-systems-with-otp/

- ElixirForum: Community help & discussions
  https://elixirforum.com

- HexDocs: Official Elixir documentation
  https://hexdocs.pm/elixir

Key Concepts to Master:
- Actor Model: Message passing between isolated processes
- Supervision Trees: Building fault-tolerant systems
- GenServer: Stateful server processes
- Binary Pattern Matching: Parsing network protocols
- ETS Tables: High-performance in-memory storage

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

CONTRIBUTING

Found a bug? Have a better solution? Want to add the next challenge?
PRs Welcome: http://makeapullrequest.com

How to Contribute:

  # 1. Fork the repository
  # 2. Clone your fork
  git clone https://github.com/your-username/protohackers-elixir.git

  # 3. Create a feature branch
  git checkout -b feature/amazing-feature

  # 4. Make your changes
  # ... code code code ...

  # 5. Format your code
  mix format

  # 6. Run tests
  mix test

  # 7. Commit with a descriptive message
  git commit -m 'feat: Add amazing feature for Problem X'

  # 8. Push to your fork
  git push origin feature/amazing-feature

  # 9. Open a Pull Request

Contribution Guidelines:
┌──────────┬────────────────────────────────────────┐
│ Rule     │ Description                           │
├──────────┼────────────────────────────────────────┤
│ Format   │ Run mix format before committing      │
│ Test     │ Add tests for new features           │
│ Document │ Update README for new problems        │
│ Style    │ Follow OTP principles                 │
│ Philosophy │ Let it crash, supervise it          │
└──────────┴────────────────────────────────────────┘

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

FUTURE CHALLENGES

Coming Soon:

┌─────┬────────────────────┬──────────────────────────────────────────┐
│ #   │ Name              │ Description                              │
├─────┼────────────────────┼──────────────────────────────────────────┤
│ 6   │ Speed Daemon      │ GPS tracking with speed limit           │
│     │                   │ enforcement                              │
│ 7   │ Line Reversal     │ Session-based line reversal protocol    │
│ 8   │ Insecure Sockets  │ Custom "encryption"                     │
│     │ Layer             │ (what could go wrong?)                  │
│ 9   │ Job Centre        │ Distributed work queue with priorities  │
│ 10  │ VoIP              │ Voice over IP implementation            │
└─────┴────────────────────┴──────────────────────────────────────────┘

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

ACHIEVEMENTS & STATS

┌────────────────────────────────────────────────┐
│              PROJECT STATISTICS                 │
├────────────────────────────────────────────────┤
│ Problems Solved:        6/∞                     │
│ Lines of Elixir:       ~1,500                  │
│ Concurrent Connections: Unlimited              │
│ Bugs Squashed:         Many                    │
│ Coffee Consumed:       ☕☕☕☕☕             │
│ Fun Had:              ████████████ 100%        │
└────────────────────────────────────────────────┘

━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

LICENSE

MIT License - See LICENSE file for details.

────────────────────────────────────────────────────────────────

Built with Elixir × Powered by OTP × Deployed on Fly.io

# Remember the Elixir way:
"Let it crash!" |> IO.puts()