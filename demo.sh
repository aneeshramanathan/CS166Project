#!/bin/bash

echo "=== Blockchain Prototype Demo ==="
echo ""

echo "Step 1: Initialize blockchain with difficulty 3"
cargo run -- init --difficulty 3
echo ""

echo "Step 2: Add some transactions"
cargo run -- add-transaction --sender Alice --recipient Bob --amount 100
cargo run -- add-transaction --sender Bob --recipient Charlie --amount 50
cargo run -- add-transaction --sender Alice --recipient Charlie --amount 30
echo ""

echo "Step 3: Mine the pending transactions"
cargo run -- mine --miner-address Miner1
echo ""

echo "Step 4: Add more transactions"
cargo run -- add-transaction --sender Charlie --recipient Alice --amount 20
echo ""

echo "Step 5: Mine another block"
cargo run -- mine --miner-address Miner2
echo ""

echo "Step 6: Display the blockchain"
cargo run -- show-chain
echo ""

echo "Step 7: Validate the blockchain"
cargo run -- validate
echo ""

echo "Step 8: Check balances"
echo "Alice's balance:"
cargo run -- balance --address Alice
echo "Bob's balance:"
cargo run -- balance --address Bob
echo "Charlie's balance:"
cargo run -- balance --address Charlie
echo "Miner1's balance:"
cargo run -- balance --address Miner1
echo "Miner2's balance:"
cargo run -- balance --address Miner2
echo ""

echo "=== Demo Complete ==="
echo "Blockchain saved to blockchain.json"
