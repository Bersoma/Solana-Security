use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Mint, Transfer};

declare_id!("CPIConfu5ed1111111111111111111111111111111");

#[program]
pub mod cpi_confused_deputy {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.state.authority = ctx.accounts.authority.key();
        Ok(())
    }

    /// ❌ Vulnerable: does not constrain token program id, mint, or vault authority invariants.
    /// A "confused deputy" occurs when your program is tricked into signing a CPI that violates assumptions.
    pub fn vulnerable_payout(ctx: Context<VulnerablePayout>, amount: u64) -> Result<()> {
        // ⚠️ Bug: token program is unchecked (could be wrong program id)
        // ⚠️ Bug: vault/destination token accounts are unchecked (wrong mint/owner/authority)
        //
        // This example keeps logic simple: it *attempts* a transfer using whatever accounts were provided.
        let cpi_accounts = Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.destination.to_account_info(),
            authority: ctx.accounts.vault_authority.to_account_info(),
        };

        // ⚠️ Vulnerable: uses user-supplied token_program without verifying it's SPL Token.
        let cpi_program = ctx.accounts.token_program.to_account_info();

        // ⚠️ Also vulnerable: signs with provided seeds without verifying vault_authority is the expected PDA.
        let seeds: &[&[u8]] = &[b"vault_authority", &[ctx.bumps.vault_authority]];
        token::transfer(CpiContext::new_with_signer(cpi_program, cpi_accounts, &[seeds]), amount)?;
        Ok(())
    }

    /// ✅ Secure: enforce SPL Token program id, mint, and PDA authority via constraints.
    pub fn secure_payout(ctx: Context<SecurePayout>, amount: u64) -> Result<()> {
        // ✅ All critical invariants are enforced by the account constraints in `SecurePayout`.
        let cpi_accounts = Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.destination.to_account_info(),
            authority: ctx.accounts.vault_authority.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();

        let seeds: &[&[u8]] = &[b"vault_authority", &[ctx.bumps.vault_authority]];
        token::transfer(CpiContext::new_with_signer(cpi_program, cpi_accounts, &[seeds]), amount)?;
        Ok(())
    }
}

#[account]
pub struct State {
    pub authority: Pubkey,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + 32)]
    pub state: Account<'info, State>,
    pub authority: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// Vulnerable: almost everything is unchecked.
/// This is deliberately "bad" to show the confused-deputy risk.
#[derive(Accounts)]
pub struct VulnerablePayout<'info> {
    pub state: Account<'info, State>,

    #[account(mut)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut)]
    pub destination: Account<'info, TokenAccount>,

    /// CHECK: Vulnerable on purpose: could be any account; may not be the PDA.
    pub vault_authority: UncheckedAccount<'info>,

    /// CHECK: Vulnerable on purpose: could be any program id.
    pub token_program: UncheckedAccount<'info>,
}

/// Secure: enforce token program id, vault authority PDA, and mint invariants.
#[derive(Accounts)]
pub struct SecurePayout<'info> {
    pub state: Account<'info, State>,

    pub mint: Account<'info, Mint>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = vault_authority
    )]
    pub vault: Account<'info, TokenAccount>,

    #[account(
        mut,
        token::mint = mint
        // destination owner can be any user; if you want a specific recipient, constrain `token::authority`.
    )]
    pub destination: Account<'info, TokenAccount>,

    /// CHECK: PDA that signs for the vault.
    #[account(seeds = [b"vault_authority"], bump)]
    pub vault_authority: UncheckedAccount<'info>,

    /// Enforce SPL Token program id
    #[account(address = token::ID)]
    pub token_program: Program<'info, Token>,
}
