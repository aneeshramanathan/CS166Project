use crate::block::Block;
use crate::transaction::Transaction;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Blockchain {
    pub chain: Vec<Block>,
    pub pending_transactions: Vec<Transaction>,
    pub difficulty: usize,
    pub mining_reward: f64,
}

impl Blockchain {
    pub fn new(difficulty: usize) -> Self {
        let mut blockchain = Blockchain {
            chain: Vec::new(),
            pending_transactions: Vec::new(),
            difficulty,
            mining_reward: 100.0,
        };
        blockchain.create_genesis_block();
        blockchain
    }

    fn create_genesis_block(&mut self) {
        let genesis_block = Block::new(0, vec![], String::from("0"));
        self.chain.push(genesis_block);
    }

    pub fn get_latest_block(&self) -> &Block {
        self.chain.last().unwrap()
    }

    pub fn add_transaction(&mut self, transaction: Transaction) -> Result<(), String> {
        if !transaction.is_valid() {
            return Err(String::from("Invalid transaction"));
        }
        self.pending_transactions.push(transaction);
        Ok(())
    }

    pub fn mine_pending_transactions(&mut self, miner_address: String) {
        let reward_tx = Transaction::new(
            String::from("System"),
            miner_address,
            self.mining_reward,
        );
        self.pending_transactions.push(reward_tx);

        let mut new_block = Block::new(
            self.chain.len() as u64,
            self.pending_transactions.clone(),
            self.get_latest_block().hash.clone(),
        );

        new_block.mine_block(self.difficulty);
        self.chain.push(new_block);
        self.pending_transactions.clear();
    }

    pub fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current_block = &self.chain[i];
            let previous_block = &self.chain[i - 1];

            if current_block.hash != current_block.calculate_hash() {
                println!("Block {} has invalid hash", i);
                return false;
            }

            if current_block.previous_hash != previous_block.hash {
                println!("Block {} has invalid previous hash", i);
                return false;
            }

            for transaction in &current_block.transactions {
                if !transaction.is_valid() {
                    println!("Block {} contains invalid transaction", i);
                    return false;
                }
            }

            let target = "0".repeat(self.difficulty);
            if &current_block.hash[..self.difficulty] != target {
                println!("Block {} does not meet difficulty requirement", i);
                return false;
            }
        }
        true
    }

    pub fn get_balance(&self, address: &str) -> f64 {
        let mut balance = 0.0;

        for block in &self.chain {
            for transaction in &block.transactions {
                if transaction.sender == address {
                    balance -= transaction.amount;
                }
                if transaction.recipient == address {
                    balance += transaction.amount;
                }
            }
        }
        balance
    }

    pub fn save_to_file(&self, filename: &str) -> Result<(), std::io::Error> {
        let json = serde_json::to_string_pretty(&self)?;
        fs::write(filename, json)?;
        Ok(())
    }

    pub fn load_from_file(filename: &str) -> Result<Self, std::io::Error> {
        if !Path::new(filename).exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "File not found",
            ));
        }
        let contents = fs::read_to_string(filename)?;
        let blockchain: Blockchain = serde_json::from_str(&contents)?;
        Ok(blockchain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blockchain_creation() {
        let blockchain = Blockchain::new(2);
        assert_eq!(blockchain.chain.len(), 1);
        assert_eq!(blockchain.chain[0].index, 0);
    }

    #[test]
    fn test_add_transaction() {
        let mut blockchain = Blockchain::new(2);
        let tx = Transaction::new(
            String::from("Alice"),
            String::from("Bob"),
            50.0,
        );
        assert!(blockchain.add_transaction(tx).is_ok());
        assert_eq!(blockchain.pending_transactions.len(), 1);
    }

    #[test]
    fn test_mining() {
        let mut blockchain = Blockchain::new(2);
        let tx = Transaction::new(
            String::from("Alice"),
            String::from("Bob"),
            50.0,
        );
        blockchain.add_transaction(tx).unwrap();
        blockchain.mine_pending_transactions(String::from("Miner1"));
        assert_eq!(blockchain.chain.len(), 2);
        assert_eq!(blockchain.pending_transactions.len(), 0);
    }

    #[test]
    fn test_chain_validation() {
        let mut blockchain = Blockchain::new(2);
        let tx = Transaction::new(
            String::from("Alice"),
            String::from("Bob"),
            50.0,
        );
        blockchain.add_transaction(tx).unwrap();
        blockchain.mine_pending_transactions(String::from("Miner1"));
        assert!(blockchain.is_chain_valid());
    }
}
