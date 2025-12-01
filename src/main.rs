mod block;
mod blockchain;
mod network;
mod transaction;

use blockchain::Blockchain;
use clap::{Parser, Subcommand};
use network::P2PNode;
use std::sync::Arc;
use tokio::sync::Mutex;
use transaction::Transaction;

#[derive(Parser)]
#[command(name = "Blockchain Prototype")]
#[command(about = "A blockchain prototype with P2P communication and mining", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new blockchain
    Init {
        #[arg(short, long, default_value_t = 4)]
        difficulty: usize,
    },
    /// Add a new transaction to the pending pool
    AddTransaction {
        #[arg(short, long)]
        sender: String,
        #[arg(short, long)]
        recipient: String,
        #[arg(short, long)]
        amount: f64,
    },
    /// Mine pending transactions
    Mine {
        #[arg(short, long)]
        miner_address: String,
    },
    /// Display the blockchain
    ShowChain,
    /// Check if the blockchain is valid
    Validate,
    /// Get balance for an address
    Balance {
        #[arg(short, long)]
        address: String,
    },
    /// Start a P2P node
    StartNode {
        #[arg(short, long, default_value_t = 8080)]
        port: u16,
    },
    /// Connect to a peer
    ConnectPeer {
        #[arg(short, long)]
        address: String,
    },
    /// Run interactive mode with P2P
    Interactive {
        #[arg(short, long, default_value_t = 8080)]
        port: u16,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { difficulty } => {
            let blockchain = Blockchain::new(difficulty);
            blockchain.save_to_file("blockchain.json")?;
            println!("Blockchain initialized with difficulty {}", difficulty);
            println!("Genesis block created!");
        }
        Commands::AddTransaction {
            sender,
            recipient,
            amount,
        } => {
            let mut blockchain = load_blockchain()?;
            let tx = Transaction::new(sender.clone(), recipient.clone(), amount);
            blockchain.add_transaction(tx)?;
            blockchain.save_to_file("blockchain.json")?;
            println!(
                "Transaction added: {} -> {} ({} coins)",
                sender, recipient, amount
            );
        }
        Commands::Mine { miner_address } => {
            let mut blockchain = load_blockchain()?;
            println!("Mining block...");
            let start = std::time::Instant::now();
            blockchain.mine_pending_transactions(miner_address.clone());
            let duration = start.elapsed();
            blockchain.save_to_file("blockchain.json")?;
            println!("Block mined in {:?}!", duration);
            println!("Reward sent to {}", miner_address);
        }
        Commands::ShowChain => {
            let blockchain = load_blockchain()?;
            println!("\n=== BLOCKCHAIN ===");
            println!("Difficulty: {}", blockchain.difficulty);
            println!("Chain length: {}", blockchain.chain.len());
            println!("Pending transactions: {}", blockchain.pending_transactions.len());
            println!("\n--- Blocks ---");
            for block in &blockchain.chain {
                println!("\nBlock #{}", block.index);
                println!("Timestamp: {}", block.timestamp);
                println!("Previous Hash: {}", block.previous_hash);
                println!("Hash: {}", block.hash);
                println!("Nonce: {}", block.nonce);
                println!("Transactions: {}", block.transactions.len());
                for (i, tx) in block.transactions.iter().enumerate() {
                    println!(
                        "  [{}] {} -> {}: {} coins",
                        i, tx.sender, tx.recipient, tx.amount
                    );
                }
            }
        }
        Commands::Validate => {
            let blockchain = load_blockchain()?;
            if blockchain.is_chain_valid() {
                println!("✓ Blockchain is valid!");
            } else {
                println!("✗ Blockchain is INVALID!");
            }
        }
        Commands::Balance { address } => {
            let blockchain = load_blockchain()?;
            let balance = blockchain.get_balance(&address);
            println!("Balance of {}: {} coins", address, balance);
        }
        Commands::StartNode { port } => {
            let blockchain = load_blockchain()?;
            let node = P2PNode::new(blockchain, port);
            node.start_server().await?;
            println!("Node started on port {}. Press Ctrl+C to stop.", port);
            tokio::signal::ctrl_c().await?;
        }
        Commands::ConnectPeer { address } => {
            let blockchain = load_blockchain()?;
            let node = P2PNode::new(blockchain, 9999);
            node.connect_to_peer(&address).await?;
            let updated_chain = node.blockchain.lock().await;
            updated_chain.save_to_file("blockchain.json")?;
            println!("Connected to peer and synchronized blockchain");
        }
        Commands::Interactive { port } => {
            run_interactive_mode(port).await?;
        }
    }

    Ok(())
}

fn load_blockchain() -> Result<Blockchain, Box<dyn std::error::Error>> {
    match Blockchain::load_from_file("blockchain.json") {
        Ok(bc) => Ok(bc),
        Err(_) => {
            println!("No existing blockchain found. Creating new one...");
            let bc = Blockchain::new(4);
            bc.save_to_file("blockchain.json")?;
            Ok(bc)
        }
    }
}

async fn run_interactive_mode(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let blockchain = load_blockchain()?;
    let node = Arc::new(P2PNode::new(blockchain, port));
    node.start_server().await?;

    println!("\n=== Interactive Blockchain Node ===");
    println!("Node running on port {}", port);
    println!("\nCommands:");
    println!("  add <sender> <recipient> <amount> - Add transaction");
    println!("  mine <miner_address>              - Mine pending transactions");
    println!("  show                               - Show blockchain");
    println!("  validate                           - Validate chain");
    println!("  balance <address>                  - Check balance");
    println!("  connect <host:port>                - Connect to peer");
    println!("  peers                              - List connected peers");
    println!("  quit                               - Exit\n");

    let stdin = std::io::stdin();
    let blockchain_clone = Arc::clone(&node.blockchain);

    loop {
        print!("> ");
        use std::io::Write;
        std::io::stdout().flush()?;

        let mut input = String::new();
        stdin.read_line(&mut input)?;
        let parts: Vec<&str> = input.trim().split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "add" => {
                if parts.len() != 4 {
                    println!("Usage: add <sender> <recipient> <amount>");
                    continue;
                }
                let amount: f64 = match parts[3].parse() {
                    Ok(a) => a,
                    Err(_) => {
                        println!("Invalid amount");
                        continue;
                    }
                };
                let tx = Transaction::new(
                    parts[1].to_string(),
                    parts[2].to_string(),
                    amount,
                );
                let mut chain = blockchain_clone.lock().await;
                chain.add_transaction(tx)?;
                chain.save_to_file("blockchain.json")?;
                println!("Transaction added");
            }
            "mine" => {
                if parts.len() != 2 {
                    println!("Usage: mine <miner_address>");
                    continue;
                }
                let mut chain = blockchain_clone.lock().await;
                println!("Mining...");
                chain.mine_pending_transactions(parts[1].to_string());
                chain.save_to_file("blockchain.json")?;
                let latest = chain.get_latest_block();
                node.broadcast_block(latest.clone()).await;
                println!("Block mined and broadcasted!");
            }
            "show" => {
                let chain = blockchain_clone.lock().await;
                println!("\nChain length: {}", chain.chain.len());
                for block in &chain.chain {
                    println!("\nBlock #{}: {} (nonce: {})", block.index, block.hash, block.nonce);
                    println!("  Transactions: {}", block.transactions.len());
                }
            }
            "validate" => {
                let chain = blockchain_clone.lock().await;
                if chain.is_chain_valid() {
                    println!("✓ Chain is valid");
                } else {
                    println!("✗ Chain is INVALID");
                }
            }
            "balance" => {
                if parts.len() != 2 {
                    println!("Usage: balance <address>");
                    continue;
                }
                let chain = blockchain_clone.lock().await;
                let balance = chain.get_balance(parts[1]);
                println!("Balance: {} coins", balance);
            }
            "connect" => {
                if parts.len() != 2 {
                    println!("Usage: connect <host:port>");
                    continue;
                }
                match node.connect_to_peer(parts[1]).await {
                    Ok(_) => println!("Connected to peer"),
                    Err(e) => println!("Failed to connect: {}", e),
                }
            }
            "peers" => {
                let peers = node.peers.lock().await;
                println!("Connected peers: {}", peers.len());
                for peer in peers.iter() {
                    println!("  - {}", peer);
                }
            }
            "quit" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Unknown command. Type 'help' for available commands."),
        }
    }

    Ok(())
}
