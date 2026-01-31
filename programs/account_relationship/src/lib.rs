use anchor_lang::prelude::*;

declare_id!("AcRe1aT1111111111111111111111111111111111");

#[program]
pub mod account_relationship {
    use super::*;

    pub fn init_pool(ctx: Context<InitPool>) -> Result<()> {
        ctx.accounts.pool.vault_amount = 0;
        Ok(())
    }

    pub fn init_position(ctx: Context<InitPosition>) -> Result<()> {
        ctx.accounts.position.owner = ctx.accounts.user.key();
        ctx.accounts.position.pool = ctx.accounts.pool.key();
        ctx.accounts.position.balance = 0;
        Ok(())
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        ctx.accounts.position.balance = ctx.accounts.position.balance.saturating_add(amount);
        ctx.accounts.pool.vault_amount = ctx.accounts.pool.vault_amount.saturating_add(amount);
        Ok(())
    }

    /// ❌ Vulnerable: does not validate that `position` belongs to the signer or matches the pool.
    /// Attacker can pass the victim's position to withdraw.
    pub fn vulnerable_withdraw(ctx: Context<VulnerableWithdraw>, amount: u64) -> Result<()> {
        // ⚠️ Bug: Missing relationship checks:
        // - position.owner should equal user.key()
        // - position.pool should equal pool.key()
        //
        // Without those, the attacker can supply any position account they can read on-chain.
        require!(ctx.accounts.position.balance >= amount, SecurityError::InsufficientBalance);
        ctx.accounts.position.balance -= amount;
        ctx.accounts.pool.vault_amount -= amount;
        Ok(())
    }

    /// ✅ Secure: verifies `position` is linked to the signer and pool.
    pub fn secure_withdraw(ctx: Context<SecureWithdraw>, amount: u64) -> Result<()> {
        // ✅ Fix: validate "belongs-to" links between accounts.
        require_keys_eq!(ctx.accounts.position.owner, ctx.accounts.user.key(), SecurityError::InvalidPositionOwner);
        require_keys_eq!(ctx.accounts.position.pool, ctx.accounts.pool.key(), SecurityError::InvalidPositionPool);

        require!(ctx.accounts.position.balance >= amount, SecurityError::InsufficientBalance);
        ctx.accounts.position.balance -= amount;
        ctx.accounts.pool.vault_amount -= amount;
        Ok(())
    }
}

#[account]
pub struct Pool {
    pub vault_amount: u64,
}

#[account]
pub struct Position {
    pub owner: Pubkey,
    pub pool: Pubkey,
    pub balance: u64,
}

#[derive(Accounts)]
pub struct InitPool<'info> {
    #[account(init, payer = payer, space = 8 + 8)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct InitPosition<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(init, payer = payer, space = 8 + 32 + 32 + 8)]
    pub position: Account<'info, Position>,
    /// User for whom the position is created
    pub user: Signer<'info>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub position: Account<'info, Position>,
    pub user: Signer<'info>,
}

/// Vulnerable: does not enforce any relationship constraints.
#[derive(Accounts)]
pub struct VulnerableWithdraw<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub position: Account<'info, Position>,
    pub user: Signer<'info>,
}

/// Secure: you can also encode checks as constraints,
/// but we keep them in the handler for maximum educational clarity.
#[derive(Accounts)]
pub struct SecureWithdraw<'info> {
    #[account(mut)]
    pub pool: Account<'info, Pool>,
    #[account(mut)]
    pub position: Account<'info, Position>,
    pub user: Signer<'info>,
}

#[error_code]
pub enum SecurityError {
    #[msg("Position does not have enough balance.")]
    InsufficientBalance,
    #[msg("Position owner does not match the signer.")]
    InvalidPositionOwner,
    #[msg("Position pool does not match the provided pool.")]
    InvalidPositionPool,
}
