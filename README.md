# Project Title

Vaccine Passport - A Soroban Smart Contract for Health Vaccine Record Storage on Stellar

## Project Vision

This project demonstrates how to build a Soroban smart contract for storing and verifying health vaccination records on the Stellar blockchain. It serves as a practical example of:
- How to write a Soroban smart contract in Rust
- How to manage persistent storage (vaccination records)
- How to handle user authentication in smart contracts
- How to deploy and interact with contracts on Stellar Testnet

The goal is to provide a secure, transparent, and immutable system for vaccine record verification.

---

## Description

A Soroban smart contract that allows authorized administrators to register vaccination records on-chain. Users can verify their own vaccination status at any time. Records are stored permanently on the Stellar blockchain and can be used for verification purposes.

---

## Features

### 1. Vaccination Record Storage
- Store vaccination records: user address, vaccine name, dose number, and date
- Each address can have one record (can be updated by admin)
- Immutable on-chain storage for transparency

### 2. Admin Management
- Only authorized admin can add or update vaccination records
- Admin authentication required for all write operations

### 3. Self-Verification
- Users can verify their own vaccination record at any time
- Simple, privacy-preserving design

### 4. On-chain Transparency
- All vaccination records stored permanently on blockchain
- Anyone can verify records when given proper authorization

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CAUHC5IPIVASTR4FI243YIIW36MQJ36IHNNPJKUUOAFDUHQLLAZAVXAX](https://stellar.expert/explorer/testnet/tx/784bef0d7f2eb1a3cc368125b733590738e9c1cbf7f800b33e6f591b10941cf3)

![screenshot](https://i.ibb.co/p6fqV2L6/image.png)

---

## Future Scopes

### 1. Multi-Dose Tracking
- Support for tracking multiple doses per user
- Link doses as part of a complete vaccination series

### 2. QR Code Verification
- Generate QR codes for easy verification at borders or venues

### 3. Integration with Medical Systems
- Connect with hospitals or clinics for automated record submission

### 4. Expiration Tracking
- Add booster shot reminders and expiration dates

### 5. Privacy Features
- Zero-knowledge proofs for selective disclosure
- Encrypted vaccine records visible only to authorized verifiers

### 6. Multi-Vaccine Support
- Support for different vaccine types (COVID, Flu, etc.)

---

## Profile

- **Name:** <!-- Fill github name -->
