use anchor_lang::prelude::*;

declare_id!("UnsAr1th111111111111111111111111111111111");

#[program]
pub mod unsafe_arithmetic {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        ctx.accounts.vault.total = 0;
        Ok(())
    }

    /// ❌ Vulnerable: unchecked math can overflow/underflow.
    /// In some build configurations, overflow can wrap and silently break invariants.
    pub fn vulnerable_deposit(ctx: Context<Mutate>, amount: u64) -> Result<()> {
        // ⚠️ Bug: unchecked add
        ctx.accounts.vault.total += amount;
        Ok(())
    }

    /// ✅ Secure: checked math with explicit error.
    pub fn secure_deposit(ctx: Context<Mutate>, amount: u64) -> Result<()> {
        ctx.accounts.vault.total = ctx.accounts.vault.total
            .checked_add(amount)
            .ok_or(SecurityError::Overflow)?;
        Ok(())
    }

    /// ❌ Vulnerable: unchecked subtraction can underflow and wrap to a huge number.
    pub fn vulnerable_withdraw(ctx: Context<Mutate>, amount: u64) -> Result<()> {
        // ⚠️ Bug: unchecked sub
        ctx.accounts.vault.total -= amount;
        Ok(())
    }

    /// ✅ Secure: ensure sufficient balance and checked math.
    pub fn secure_withdraw(ctx: Context<Mutate>, amount: u64) -> Result<()> {
        require!(ctx.accounts.vault.total >= amount, SecurityError::Insufficient);
        ctx.accounts.vault.total = ctx.accounts.vault.total
            .checked_sub(amount)
            .ok_or(SecurityError::Underflow)?;
        Ok(())
    }
}

#[account]
pub struct Vault {
    pub total: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + 8)]
    pub vault: Account<'info, Vault>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Mutate<'info> {
    #[account(mut)]
    pub vault: Account<'info, Vault>,
}

#[error_code]
pub enum SecurityError {
    #[msg("Overflow occurred.")]
    Overflow,
    #[msg("Underflow occurred.")]
    Underflow,
    #[msg("Insufficient balance.")]
    Insufficient,
}
