# Crowdfunding-with-Refund-Logic
🚀 Soroban Crowdfunding Smart Contract
A robust, decentralized crowdfunding protocol built on Stellar’s Soroban smart contract platform. This contract provides a trustless escrow mechanism for raising funds with automated refund logic, ensuring security for both creators and backers.

📝 Project Description
This smart contract allows users to initiate crowdfunding campaigns with a specific funding target and deadline. It leverages Stellar’s native asset handling to manage pledges securely. By removing the need for a central intermediary, it ensures that funds are only released if the goal is met; otherwise, they are returned to the community.

🛠 What it does
The contract manages the lifecycle of a crowdfunding campaign through three main phases:

Funding Phase: Backers can pledge assets (e.g., USDC or XLM) to the contract. These funds are held in the contract’s own storage.

Success (Target Met): If the total amount pledged meets or exceeds the target by the deadline, the campaign creator can claim the full amount.

Failure (Target Not Met): If the deadline passes and the target isn't reached, the contract flips into "Refund Mode," allowing each backer to withdraw their specific contribution.

✨ Features
Trustless Escrow: No one can access the funds until the logic conditions (deadline and target) are strictly met.

Custom Error Architecture: Uses a specific CrowdfundError enum for precise debugging and better frontend integration.

Optimized Storage: Uses a hybrid storage model—Instance Storage for global campaign state and Persistent Storage for individual backer pledges—ensuring high scalability.

Re-entrancy Protection: Implements the Checks-Effects-Interactions pattern to prevent common smart contract exploits.

Full Authorization: Integrated with require_auth() to ensure only the owner of an address can pledge or request a refund on their behalf.

🔗 Deployed Smart Contract Link
XXXXXX
(Update this with your Contract ID once deployed to Testnet or Mainnet)

🚀 Getting Started
Prerequisites
Rust

Soroban CLI

Stellar Testnet Account

Build
To compile the contract to WASM:

Bash
cargo build --target wasm32-unknown-unknown --release
Deploy
Bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/soroban_crowdfund_contract.wasm \
  --source-account <YOUR_ACCOUNT_ALIAS> \
  --network testnet
Initialize
Bash
soroban contract invoke --id <CONTRACT_ID> --source-account <ALIAS> --network testnet -- \
  init \
  --recipient <CREATOR_ADDRESS> \
  --token <ASSET_ADDRESS> \
  --target_amount 1000000000 \
  --deadline 1735689600
🤝 Contributing
Contributions, issues, and feature requests are welcome! Feel free to check the issues page if you want to help improve the logic or add features like multi-token support.

1. Contract address: CDJ6E5P4RDRVA675GLU6DB2XZIB5AV4GWSPYY5QITXFNYJJKOD7NEQTF
	2. Wallet address: GCQ7LAGPS2ZA4QF6E3XBLXDVV4RJJFIXZG6ZCFTZAHZEUO4IMCNRQUNK
	3. Image: <img width="1914" height="1052" alt="image" src="https://github.com/user-attachments/assets/1d54de98-d5f3-42d4-978c-fe94129c84ac" />

Link: https://stellar.expert/explorer/testnet/contract/CDJ6E5P4RDRVA675GLU6DB2XZIB5AV4GWSPYY5QITXFNYJJKOD7NEQTF
