#!/bin/bash

# Solana Escrow Contract Deployment Script
# This script guides through deploying the escrow contract to Solana devnet

echo "🚀 Solana Escrow Contract Deployment"
echo "===================================="

# Check if Solana CLI is installed
if ! command -v solana &> /dev/null; then
    echo "❌ Solana CLI not found. Please install it first:"
    echo "   sh -c \"\$(curl -sSfL https://release.solana.com/v1.18.18/install)\""
    exit 1
fi

# Check if Anchor CLI is installed  
if ! command -v anchor &> /dev/null; then
    echo "❌ Anchor CLI not found. Please install it first:"
    echo "   npm install -g @coral-xyz/anchor-cli"
    exit 1
fi

echo "✅ Prerequisites check passed"

# Configure Solana to use devnet
echo "🔧 Configuring Solana CLI for devnet..."
solana config set --url https://api.devnet.solana.com

# Generate keypair if it doesn't exist
if [ ! -f ~/.config/solana/id.json ]; then
    echo "🔑 Generating new Solana keypair..."
    solana-keygen new --outfile ~/.config/solana/id.json
fi

# Get public key
PUBKEY=$(solana address)
echo "📝 Your wallet address: $PUBKEY"

# Check SOL balance
BALANCE=$(solana balance)
echo "💰 Current balance: $BALANCE"

# Request airdrop if balance is low
if [[ "$BALANCE" == "0 SOL" ]]; then
    echo "💧 Requesting SOL airdrop..."
    solana airdrop 2
fi

# Build the program
echo "🔨 Building Anchor program..."
anchor build

# Deploy to devnet
echo "🚀 Deploying to devnet..."
anchor deploy --provider.cluster devnet

# Get program ID
PROGRAM_ID=$(solana program show --programs | grep escrow_contract | awk '{print $1}')

echo ""
echo "🎉 Deployment Complete!"
echo "======================="
echo "Program ID: $PROGRAM_ID"
echo "Network: Devnet"
echo "Explorer: https://explorer.solana.com/address/$PROGRAM_ID?cluster=devnet"
echo ""
echo "✅ Your escrow contract is now live on Solana devnet!"