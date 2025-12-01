# Blockchain Prototype

A functional blockchain implementation in Rust demonstrating:
- Secure transaction validation with digital signatures
- Immutability through cryptographic hashing (SHA-256)
- Proof-of-work mining with adjustable difficulty
- Peer-to-peer network communication for distributed consensus

## Features

### Core Blockchain
- **Blocks**: Each block contains transactions, timestamp, hash, previous hash, and nonce
- **Transactions**: Validated transactions with sender, recipient, amount, and signature
- **Mining**: Proof-of-work algorithm with configurable difficulty
- **Chain Validation**: Ensures integrity by validating hashes and transaction signatures
- **Immutability**: Any tampering invalidates the chain

### P2P Network
- Asynchronous TCP-based peer-to-peer communication
- Blockchain synchronization between nodes
- Block broadcasting when mined
- Multiple nodes can run simultaneously

### CLI Interface
- Interactive and command-based modes
- Transaction management
- Mining operations
- Balance checking
- Peer connectivity

## Installation

### Prerequisites
- Rust 1.70 or higher
- Cargo (comes with Rust)

### Build
```bash
cargo build --release
```

## Usage

### Initialize a Blockchain
```bash
cargo run -- init --difficulty 4
```

### Add a Transaction
```bash
cargo run -- add-transaction --sender Alice --recipient Bob --amount 50.0
```

### Mine Pending Transactions
```bash
cargo run -- mine --miner-address Miner1
```

### View the Blockchain
```bash
cargo run -- show-chain
```

### Validate the Chain
```bash
cargo run -- validate
```

### Check Balance
```bash
cargo run -- balance --address Alice
```

## P2P Networking

### Start a Node
Start the first node on port 8080:
```bash
cargo run -- interactive --port 8080
```

Start a second node on port 8081 (in another terminal):
```bash
cargo run -- interactive --port 8081
```

### Interactive Mode Commands
Once in interactive mode, you can use:

```
add <sender> <recipient> <amount>  - Add a transaction
mine <miner_address>                - Mine pending transactions
show                                - Display blockchain
validate                            - Validate blockchain
balance <address>                   - Check address balance
connect <host:port>                 - Connect to peer (e.g., connect 127.0.0.1:8080)
peers                               - List connected peers
quit                                - Exit
```

### Multi-Node Example

Terminal 1 (Node on port 8080):
```bash
cargo run -- interactive --port 8080
> add Alice Bob 50
> mine Miner1
```

Terminal 2 (Node on port 8081):
```bash
cargo run -- interactive --port 8081
> connect 127.0.0.1:8080
> show
> add Bob Charlie 25
> mine Miner2
```

## Architecture

### Project Structure
```
src/
├── main.rs         - CLI interface and interactive mode
├── block.rs        - Block structure and mining logic
├── blockchain.rs   - Blockchain management and validation
├── transaction.rs  - Transaction handling and validation
└── network.rs      - P2P networking layer
```

### Security Features

1. **Cryptographic Hashing**: SHA-256 ensures data integrity
2. **Transaction Signatures**: Each transaction has a signature to prevent tampering
3. **Proof-of-Work**: Mining requires computational work, preventing spam
4. **Chain Validation**: Multi-level validation checks:
   - Hash validity
   - Previous hash linkage
   - Transaction signatures
   - Mining difficulty requirements

### How It Works

1. **Transaction Creation**: Users create transactions with sender, recipient, and amount
2. **Transaction Pool**: Transactions are added to a pending pool
3. **Mining**: A miner collects pending transactions and mines a new block
4. **Proof-of-Work**: The miner finds a nonce that produces a hash meeting the difficulty requirement
5. **Block Addition**: Valid blocks are added to the chain
6. **P2P Sync**: Nodes share and synchronize their blockchains
7. **Consensus**: The longest valid chain is accepted

## Testing

Run the test suite:
```bash
cargo test
```

Tests cover:
- Block creation and hashing
- Transaction validation
- Blockchain integrity
- Mining functionality

## Example Workflow

```bash
# Initialize blockchain
cargo run -- init --difficulty 3

# Add some transactions
cargo run -- add-transaction --sender Alice --recipient Bob --amount 100
cargo run -- add-transaction --sender Bob --recipient Charlie --amount 50

# Mine the block
cargo run -- mine --miner-address Miner1

# Check balances
cargo run -- balance --address Alice    # -100
cargo run -- balance --address Bob      # +50
cargo run -- balance --address Charlie  # +50
cargo run -- balance --address Miner1   # +100 (mining reward)

# View the chain
cargo run -- show-chain

# Validate integrity
cargo run -- validate
```

## Technical Details

- **Hashing**: SHA-256
- **Serialization**: JSON for persistence, Bincode for network messages
- **Async Runtime**: Tokio for P2P networking
- **Mining Reward**: 100 coins (configurable)
- **Default Difficulty**: 4 leading zeros

## Limitations

This is a prototype for educational purposes:
- No wallet/key management
- Simplified transaction validation
- No transaction fees
- Basic consensus (longest chain)
- Limited error recovery
- No persistent network topology

## License

Educational prototype - CS166 Project