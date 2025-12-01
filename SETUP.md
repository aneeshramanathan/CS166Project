# Setup Guide

## Installing Rust

### macOS/Linux
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Windows
Download and run rustup-init.exe from https://rustup.rs/

### Verify Installation
```bash
rustc --version
cargo --version
```

## Building the Project

1. Navigate to the project directory:
```bash
cd CS166Project
```

2. Build the project:
```bash
cargo build --release
```

3. Run tests:
```bash
cargo test
```

## Quick Start

### Single Node
```bash
# Initialize blockchain
cargo run -- init --difficulty 3

# Add transactions
cargo run -- add-transaction --sender Alice --recipient Bob --amount 100

# Mine block
cargo run -- mine --miner-address Miner1

# View blockchain
cargo run -- show-chain
```

### Multi-Node P2P Demo

**Terminal 1:**
```bash
cargo run -- interactive --port 8080
```
Then in the interactive prompt:
```
> add Alice Bob 100
> mine Miner1
> show
```

**Terminal 2:**
```bash
cargo run -- interactive --port 8081
```
Then in the interactive prompt:
```
> connect 127.0.0.1:8080
> show
> add Bob Charlie 50
> mine Miner2
```

**Terminal 1 (again):**
```
> connect 127.0.0.1:8081
> show
```

Now both nodes have synchronized blockchains!

## Troubleshooting

### Port Already in Use
If you get a port binding error, use a different port:
```bash
cargo run -- interactive --port 8082
```

### Connection Refused
Make sure the target node is running before connecting:
1. Start the first node
2. Wait for "Node running on port..." message
3. Connect from second node

### Blockchain File Issues
If the blockchain.json gets corrupted:
```bash
rm blockchain.json
cargo run -- init --difficulty 3
```

## Project Structure
```
CS166Project/
├── Cargo.toml              # Rust dependencies
├── README.md               # Main documentation
├── SETUP.md               # This file
├── .gitignore             # Git ignore rules
└── src/
    ├── main.rs            # Entry point & CLI
    ├── block.rs           # Block implementation
    ├── blockchain.rs      # Blockchain logic
    ├── transaction.rs     # Transaction handling
    └── network.rs         # P2P networking
```
