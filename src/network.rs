use crate::blockchain::Blockchain;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum Message {
    GetChain,
    Chain(Blockchain),
    NewBlock(crate::block::Block),
    Ping,
    Pong,
}

pub struct P2PNode {
    pub blockchain: Arc<Mutex<Blockchain>>,
    pub peers: Arc<Mutex<Vec<String>>>,
    pub port: u16,
}

impl P2PNode {
    pub fn new(blockchain: Blockchain, port: u16) -> Self {
        P2PNode {
            blockchain: Arc::new(Mutex::new(blockchain)),
            peers: Arc::new(Mutex::new(Vec::new())),
            port,
        }
    }

    pub async fn start_server(&self) -> Result<(), Box<dyn std::error::Error>> {
        let addr = format!("127.0.0.1:{}", self.port);
        let listener = TcpListener::bind(&addr).await?;
        println!("P2P Node listening on {}", addr);

        let blockchain = Arc::clone(&self.blockchain);
        let peers = Arc::clone(&self.peers);

        tokio::spawn(async move {
            loop {
                match listener.accept().await {
                    Ok((socket, addr)) => {
                        println!("New peer connected: {}", addr);
                        let blockchain = Arc::clone(&blockchain);
                        let peers = Arc::clone(&peers);

                        tokio::spawn(async move {
                            if let Err(e) = Self::handle_connection(socket, blockchain, peers).await {
                                eprintln!("Error handling connection: {}", e);
                            }
                        });
                    }
                    Err(e) => eprintln!("Failed to accept connection: {}", e),
                }
            }
        });

        Ok(())
    }

    async fn handle_connection(
        mut socket: TcpStream,
        blockchain: Arc<Mutex<Blockchain>>,
        _peers: Arc<Mutex<Vec<String>>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut buffer = vec![0u8; 1024 * 1024];

        loop {
            let n = match socket.read(&mut buffer).await {
                Ok(n) if n == 0 => return Ok(()),
                Ok(n) => n,
                Err(e) => {
                    eprintln!("Failed to read from socket: {}", e);
                    return Err(Box::new(e));
                }
            };

            let message: Message = match bincode::deserialize(&buffer[..n]) {
                Ok(msg) => msg,
                Err(e) => {
                    eprintln!("Failed to deserialize message: {}", e);
                    continue;
                }
            };

            match message {
                Message::GetChain => {
                    let chain = blockchain.lock().await;
                    let response = Message::Chain(chain.clone());
                    let serialized = bincode::serialize(&response)?;
                    socket.write_all(&serialized).await?;
                }
                Message::Chain(received_chain) => {
                    let mut local_chain = blockchain.lock().await;
                    if received_chain.chain.len() > local_chain.chain.len()
                        && received_chain.is_chain_valid()
                    {
                        println!("Received longer valid chain, updating...");
                        *local_chain = received_chain;
                    }
                }
                Message::NewBlock(block) => {
                    let mut chain = blockchain.lock().await;
                    let latest = chain.get_latest_block();
                    if block.previous_hash == latest.hash && block.index == latest.index + 1 {
                        println!("Received new valid block from peer");
                        chain.chain.push(block);
                    }
                }
                Message::Ping => {
                    let response = Message::Pong;
                    let serialized = bincode::serialize(&response)?;
                    socket.write_all(&serialized).await?;
                }
                Message::Pong => {
                    println!("Received pong from peer");
                }
            }
        }
    }

    pub async fn connect_to_peer(&self, peer_addr: &str) -> Result<(), Box<dyn std::error::Error>> {
        let mut stream = TcpStream::connect(peer_addr).await?;
        println!("Connected to peer: {}", peer_addr);

        let mut peers = self.peers.lock().await;
        if !peers.contains(&peer_addr.to_string()) {
            peers.push(peer_addr.to_string());
        }

        let message = Message::GetChain;
        let serialized = bincode::serialize(&message)?;
        stream.write_all(&serialized).await?;

        let mut buffer = vec![0u8; 1024 * 1024];
        let n = stream.read(&mut buffer).await?;

        if n > 0 {
            if let Ok(Message::Chain(received_chain)) = bincode::deserialize(&buffer[..n]) {
                let mut local_chain = self.blockchain.lock().await;
                if received_chain.chain.len() > local_chain.chain.len()
                    && received_chain.is_chain_valid()
                {
                    println!("Updating blockchain from peer");
                    *local_chain = received_chain;
                }
            }
        }

        Ok(())
    }

    pub async fn broadcast_block(&self, block: crate::block::Block) {
        let peers = self.peers.lock().await;
        let message = Message::NewBlock(block);
        let serialized = match bincode::serialize(&message) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Failed to serialize block: {}", e);
                return;
            }
        };

        for peer in peers.iter() {
            if let Ok(mut stream) = TcpStream::connect(peer).await {
                if let Err(e) = stream.write_all(&serialized).await {
                    eprintln!("Failed to broadcast to peer {}: {}", peer, e);
                }
            }
        }
    }
}
