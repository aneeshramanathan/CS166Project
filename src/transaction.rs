use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Transaction {
    pub sender: String,
    pub recipient: String,
    pub amount: f64,
    pub timestamp: i64,
    pub signature: String,
}

impl Transaction {
    pub fn new(sender: String, recipient: String, amount: f64) -> Self {
        let timestamp = chrono::Utc::now().timestamp();
        let mut transaction = Transaction {
            sender,
            recipient,
            amount,
            timestamp,
            signature: String::new(),
        };
        transaction.signature = transaction.calculate_signature();
        transaction
    }

    fn calculate_signature(&self) -> String {
        let data = format!(
            "{}{}{}{}",
            self.sender, self.recipient, self.amount, self.timestamp
        );
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn is_valid(&self) -> bool {
        if self.amount <= 0.0 {
            return false;
        }
        if self.sender.is_empty() || self.recipient.is_empty() {
            return false;
        }
        let calculated_sig = self.calculate_signature();
        calculated_sig == self.signature
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transaction_creation() {
        let tx = Transaction::new(
            String::from("Alice"),
            String::from("Bob"),
            50.0,
        );
        assert_eq!(tx.sender, "Alice");
        assert_eq!(tx.recipient, "Bob");
        assert_eq!(tx.amount, 50.0);
        assert!(!tx.signature.is_empty());
    }

    #[test]
    fn test_transaction_validation() {
        let tx = Transaction::new(
            String::from("Alice"),
            String::from("Bob"),
            50.0,
        );
        assert!(tx.is_valid());

        let invalid_tx = Transaction {
            sender: String::from("Alice"),
            recipient: String::from("Bob"),
            amount: -10.0,
            timestamp: chrono::Utc::now().timestamp(),
            signature: String::new(),
        };
        assert!(!invalid_tx.is_valid());
    }
}
