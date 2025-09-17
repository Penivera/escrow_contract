# Solana Escrow Smart Contract

A secure escrow smart contract built on Solana using the Anchor framework. This contract enables trustless transactions between buyers and sellers by holding funds in escrow until conditions are met.

## 🚀 Features

- **Create Escrow**: Buyer creates an escrow account with seller, token mint, and amount
- **Deposit Funds**: Buyer deposits tokens into a secure PDA vault
- **Approve Release**: Buyer can approve the release of funds to the seller
- **Claim Funds**: Seller can claim approved funds from the escrow
- **Cancel Escrow**: Buyer can cancel and reclaim funds (with optional deadline support)
- **Deadline Support**: Optional deadline after which buyer can auto-cancel

## 🏗️ Architecture

### Program Structure

```
src/
├── lib.rs          # Main program logic and instructions
└── ...

Key Components:
- EscrowAccount: PDA storing escrow state
- Escrow Vault: PDA token account holding escrowed funds
- Instructions: create_escrow, deposit, approve_release, claim, cancel
```

### Account Structure

**EscrowAccount PDA**:

- `buyer: Pubkey` - The buyer's public key
- `seller: Pubkey` - The seller's public key
- `mint: Pubkey` - Token mint being escrowed
- `amount: u64` - Amount of tokens in escrow
- `approved: bool` - Whether buyer has approved release
- `deadline: Option<i64>` - Optional deadline timestamp
- `bump: u8` - PDA bump seed

**Seeds**:

- Escrow Account: `["escrow", buyer, seller, mint]`
- Escrow Vault: `["escrow_vault", buyer, seller, mint]`

## 🔒 Security Features

### Anchor Constraints

- **Authorization**: Only buyer can deposit/approve/cancel, only seller can claim
- **State Validation**: Prevents double approvals, unauthorized cancellations
- **Token Validation**: Ensures correct mint and token account ownership
- **PDA Security**: All critical accounts are PDAs owned by the program

### Error Handling

- `UnauthorizedBuyer` - Only buyer can perform buyer actions
- `UnauthorizedSeller` - Only seller can perform seller actions
- `NotApproved` - Seller cannot claim until buyer approves
- `AlreadyApproved` - Prevents double approval
- `CannotCancelApproved` - Cannot cancel after approval
- `CannotCancel` - Deadline/approval checks for cancellation
- `InvalidMint` - Token mint validation
- `InvalidTokenAccount` - Token account ownership validation

## 📋 Instructions

### 1. create_escrow

Creates a new escrow account between buyer and seller.

**Parameters**:

- `amount: u64` - Amount of tokens to escrow
- `deadline: Option<i64>` - Optional deadline timestamp

**Accounts**:

- `escrow_account` - PDA to store escrow state (initialized)
- `buyer` - Buyer signer and payer
- `seller` - Seller's public key (unchecked)
- `mint` - Token mint account
- `system_program` - System program

### 2. deposit

Buyer deposits tokens into the escrow vault.

**Accounts**:

- `escrow_account` - Existing escrow PDA
- `escrow_vault` - Token vault PDA (initialized)
- `buyer_token_account` - Buyer's token account (source)
- `buyer` - Buyer signer
- `token_program` - SPL Token program
- `system_program` - System program
- `rent` - Rent sysvar

### 3. approve_release

Buyer approves the release of funds to seller.

**Accounts**:

- `escrow_account` - Escrow PDA (updated)
- `buyer` - Buyer signer

### 4. claim

Seller claims the approved funds from escrow.

**Accounts**:

- `escrow_account` - Escrow PDA (closed)
- `escrow_vault` - Escrow token vault
- `seller_token_account` - Seller's token account (destination)
- `seller` - Seller signer
- `token_program` - SPL Token program

### 5. cancel

Buyer cancels escrow and reclaims funds.

**Accounts**:

- `escrow_account` - Escrow PDA (closed)
- `escrow_vault` - Escrow token vault
- `buyer_token_account` - Buyer's token account (destination)
- `buyer` - Buyer signer
- `token_program` - SPL Token program

## 🛠️ Development

### Prerequisites

- Rust 1.70+
- Solana CLI 1.18+
- Anchor CLI 0.30+
- Node.js 18+ (for client)

### Build and Deploy

1. **Build the program**:

```bash
anchor build
```

2. **Deploy to devnet**:

```bash
anchor deploy --provider.cluster devnet
```

3. **Verify deployment**:

```bash
solana program show <PROGRAM_ID> --url devnet
```

### Program ID

The program is deployed with ID: `Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS`

## 📝 Usage Example

### TypeScript Client (Coming Soon)

A TypeScript client will be provided with the following scripts:

- `create-escrow` - Create a new escrow
- `deposit` - Deposit funds into escrow
- `approve` - Approve release of funds
- `claim` - Claim approved funds
- `cancel` - Cancel escrow and reclaim funds

## 🔗 Verification

Once deployed to devnet, you can verify the contract on:

- **Solana Explorer**: `https://explorer.solana.com/address/<PROGRAM_ID>?cluster=devnet`
- **SolanaFM**: `https://solana.fm/address/<PROGRAM_ID>?cluster=devnet-alpha`

## 📄 License

MIT License - see LICENSE file for details.

## 🤝 Contributing

Contributions are welcome! Please read the contributing guidelines before submitting PRs.
