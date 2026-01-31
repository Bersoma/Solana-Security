use anchor_lang::prelude::*;

declare_id!("PDAAuth11111111111111111111111111111111111");

#[program]
pub mod pda_authority {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, value: u64) -> Result<()> {
        ctx.accounts.config.value = value;
        Ok(())
    }

    /// ❌ Vulnerable: accepts ANY signer as authority.
    /// Bug: `authority.is_signer` only proves someone signed, not that it's the expected authority.
    pub fn vulnerable_set_value(ctx: Context<VulnerableSetValue>, value: u64) -> Result<()> {
        // ⚠️ Bug: If you only check signer-ness, any signer can pass themselves here.
        // This defeats PDA-based admin design.
        require!(ctx.accounts.authority.is_signer, SecurityError::NotSigner);
        ctx.accounts.config.value = value;
        Ok(())
    }

    /// ✅ Secure: enforce that the authority is the PDA derived from known seeds.
    pub fn secure_set_value(ctx: Context<SecureSetValue>, value: u64) -> Result<()> {
        // ✅ The PDA constraint on `authority` ensures the account address matches the seeds+bump.
        ctx.accounts.config.value = value;
        Ok(())
    }
}

#[account]
pub struct Config {
    pub value: u64,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + 8)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// Vulnerable: arbitrary signer can be "authority".
#[derive(Accounts)]
pub struct VulnerableSetValue<'info> {
    #[account(mut)]
    pub config: Account<'info, Config>,
    /// CHECK: vulnerable on purpose
    pub authority: UncheckedAccount<'info>,
}

/// Secure: authority must be the PDA derived from seeds.
/// The program is now the "authority" and clients cannot substitute an arbitrary signer.
#[derive(Accounts)]
pub struct SecureSetValue<'info> {
    #[account(mut)]
    pub config: Account<'info, Config>,
    /// CHECK: PDA authority, enforced by seeds/bump.
    #[account(seeds = [b"authority"], bump)]
    pub authority: UncheckedAccount<'info>,
}

#[error_code]
pub enum SecurityError {
    #[msg("Authority did not sign the transaction.")]
    NotSigner,
}
