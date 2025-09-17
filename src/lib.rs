
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod escrow_contract {
    use super::*;

    /// Creates a new escrow account
    pub fn create_escrow(
        ctx: Context<CreateEscrow>,
        amount: u64,
        deadline: Option<i64>,
    ) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        escrow.buyer = ctx.accounts.buyer.key();
        escrow.seller = ctx.accounts.seller.key();
        escrow.mint = ctx.accounts.mint.key();
        escrow.amount = amount;
        escrow.approved = false;
        escrow.deadline = deadline;
        escrow.bump = ctx.bumps.escrow_account;

        msg!(
            "Escrow created - Buyer: {}, Seller: {}, Amount: {}",
            escrow.buyer,
            escrow.seller,
            amount
        );

        Ok(())
    }

    /// Buyer deposits funds into the escrow vault
    pub fn deposit(ctx: Context<Deposit>) -> Result<()> {
        let escrow = &ctx.accounts.escrow_account;

        // Transfer tokens from buyer to escrow vault
        let transfer_instruction = Transfer {
            from: ctx.accounts.buyer_token_account.to_account_info(),
            to: ctx.accounts.escrow_vault.to_account_info(),
            authority: ctx.accounts.buyer.to_account_info(),
        };

        let cpi_ctx = CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            transfer_instruction,
        );

        token::transfer(cpi_ctx, escrow.amount)?;

        msg!("Deposited {} tokens to escrow vault", escrow.amount);

        Ok(())
    }

    /// Buyer approves the release of funds
    pub fn approve_release(ctx: Context<ApproveRelease>) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_account;
        escrow.approved = true;

        msg!("Escrow release approved by buyer");

        Ok(())
    }

    /// Seller claims the approved funds
    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        let escrow = &ctx.accounts.escrow_account;

        // Generate signer seeds for PDA
        let seeds = &[
            b"escrow_vault",
            escrow.buyer.as_ref(),
            escrow.seller.as_ref(),
            escrow.mint.as_ref(),
            &[escrow.bump],
        ];
        let signer = &[&seeds[..]];

        // Transfer tokens from escrow vault to seller
        let transfer_instruction = Transfer {
            from: ctx.accounts.escrow_vault.to_account_info(),
            to: ctx.accounts.seller_token_account.to_account_info(),
            authority: ctx.accounts.escrow_vault.to_account_info(),
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_instruction,
            signer,
        );

        token::transfer(cpi_ctx, escrow.amount)?;

        msg!("Seller claimed {} tokens from escrow", escrow.amount);

        Ok(())
    }

    /// Buyer cancels the escrow and reclaims funds
    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        let escrow = &ctx.accounts.escrow_account;
        let clock = Clock::get()?;

        // Check if deadline has passed (if set) or if not approved
        if let Some(deadline) = escrow.deadline {
            require!(
                clock.unix_timestamp > deadline || !escrow.approved,
                EscrowError::CannotCancel
            );
        }

        // Generate signer seeds for PDA
        let seeds = &[
            b"escrow_vault",
            escrow.buyer.as_ref(),
            escrow.seller.as_ref(),
            escrow.mint.as_ref(),
            &[escrow.bump],
        ];
        let signer = &[&seeds[..]];

        // Transfer tokens back to buyer
        let transfer_instruction = Transfer {
            from: ctx.accounts.escrow_vault.to_account_info(),
            to: ctx.accounts.buyer_token_account.to_account_info(),
            authority: ctx.accounts.escrow_vault.to_account_info(),
        };

        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            transfer_instruction,
            signer,
        );

        token::transfer(cpi_ctx, escrow.amount)?;

        msg!(
            "Escrow cancelled, {} tokens returned to buyer",
            escrow.amount
        );

        Ok(())
    }
}

// Account Structures
#[account]
pub struct EscrowAccount {
    pub buyer: Pubkey,         // 32 bytes
    pub seller: Pubkey,        // 32 bytes
    pub mint: Pubkey,          // 32 bytes
    pub amount: u64,           // 8 bytes
    pub approved: bool,        // 1 byte
    pub deadline: Option<i64>, // 1 + 8 bytes
    pub bump: u8,              // 1 byte
}

impl EscrowAccount {
    pub const LEN: usize = 8 + // discriminator
        32 + // buyer
        32 + // seller
        32 + // mint
        8 +  // amount
        1 +  // approved
        1 + 8 + // deadline
        1; // bump
}

// Context Structs
#[derive(Accounts)]
pub struct CreateEscrow<'info> {
    #[account(
        init,
        payer = buyer,
        space = EscrowAccount::LEN,
        seeds = [
            b"escrow",
            buyer.key().as_ref(),
            seller.key().as_ref(),
            mint.key().as_ref()
        ],
        bump
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    #[account(mut)]
    pub buyer: Signer<'info>,

    /// CHECK: We only need the seller's pubkey for PDA derivation
    pub seller: UncheckedAccount<'info>,

    pub mint: Account<'info, Mint>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(
        seeds = [
            b"escrow",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump = escrow_account.bump,
        constraint = escrow_account.buyer == buyer.key() @ EscrowError::UnauthorizedBuyer
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    #[account(
        init,
        payer = buyer,
        token::mint = escrow_account.mint,
        token::authority = escrow_account,
        seeds = [
            b"escrow_vault",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump
    )]
    pub escrow_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = buyer_token_account.mint == escrow_account.mint @ EscrowError::InvalidMint,
        constraint = buyer_token_account.owner == buyer.key() @ EscrowError::InvalidTokenAccount
    )]
    pub buyer_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub buyer: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct ApproveRelease<'info> {
    #[account(
        mut,
        seeds = [
            b"escrow",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump = escrow_account.bump,
        constraint = escrow_account.buyer == buyer.key() @ EscrowError::UnauthorizedBuyer,
        constraint = !escrow_account.approved @ EscrowError::AlreadyApproved
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    pub buyer: Signer<'info>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(
        mut,
        seeds = [
            b"escrow",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump = escrow_account.bump,
        constraint = escrow_account.seller == seller.key() @ EscrowError::UnauthorizedSeller,
        constraint = escrow_account.approved @ EscrowError::NotApproved,
        close = seller
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    #[account(
        mut,
        seeds = [
            b"escrow_vault",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump,
        constraint = escrow_vault.mint == escrow_account.mint @ EscrowError::InvalidMint
    )]
    pub escrow_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = seller_token_account.mint == escrow_account.mint @ EscrowError::InvalidMint,
        constraint = seller_token_account.owner == seller.key() @ EscrowError::InvalidTokenAccount
    )]
    pub seller_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub seller: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(
        mut,
        seeds = [
            b"escrow",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump = escrow_account.bump,
        constraint = escrow_account.buyer == buyer.key() @ EscrowError::UnauthorizedBuyer,
        constraint = !escrow_account.approved @ EscrowError::CannotCancelApproved,
        close = buyer
    )]
    pub escrow_account: Account<'info, EscrowAccount>,

    #[account(
        mut,
        seeds = [
            b"escrow_vault",
            escrow_account.buyer.as_ref(),
            escrow_account.seller.as_ref(),
            escrow_account.mint.as_ref()
        ],
        bump,
        constraint = escrow_vault.mint == escrow_account.mint @ EscrowError::InvalidMint
    )]
    pub escrow_vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        constraint = buyer_token_account.mint == escrow_account.mint @ EscrowError::InvalidMint,
        constraint = buyer_token_account.owner == buyer.key() @ EscrowError::InvalidTokenAccount
    )]
    pub buyer_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub buyer: Signer<'info>,

    pub token_program: Program<'info, Token>,
}

// Error Types
#[error_code]
pub enum EscrowError {
    #[msg("Only the buyer can perform this action")]
    UnauthorizedBuyer,

    #[msg("Only the seller can perform this action")]
    UnauthorizedSeller,

    #[msg("Escrow has not been approved for release")]
    NotApproved,

    #[msg("Escrow has already been approved")]
    AlreadyApproved,

    #[msg("Cannot cancel an approved escrow")]
    CannotCancelApproved,

    #[msg("Cannot cancel escrow - deadline not reached or escrow is approved")]
    CannotCancel,

    #[msg("Invalid token mint")]
    InvalidMint,

    #[msg("Invalid token account")]
    InvalidTokenAccount,
}
