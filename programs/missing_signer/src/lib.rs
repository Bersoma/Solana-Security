use anchor_lang::prelude::*;

declare_id!("MiS1gnEr111111111111111111111111111111111");

#[program]
pub mod missing_signer {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, admin: Pubkey) -> Result<()> {
        ctx.accounts.state.admin = admin;
        Ok(())
    }

    /// ❌ Vulnerable: does not require `admin` to sign, and does not verify it matches `state.admin`.
    /// Anyone can call this and seize control by setting a new admin.
    pub fn vulnerable_set_admin(ctx: Context<VulnerableSetAdmin>, new_admin: Pubkey) -> Result<()> {
        // ⚠️ Bug: `admin` is just an arbitrary account provided by the client.
        // There's no proof they authorized anything.
        ctx.accounts.state.admin = new_admin;
        Ok(())
    }

    /// ✅ Secure: requires a signer and verifies it matches the stored authority.
    pub fn secure_set_admin(ctx: Context<SecureSetAdmin>, new_admin: Pubkey) -> Result<()> {
        // ✅ Fix: signer proves transaction authorization, and equality check proves correct authority.
        require_keys_eq!(ctx.accounts.state.admin, ctx.accounts.admin.key(), SecurityError::InvalidAdmin);
        ctx.accounts.state.admin = new_admin;
        Ok(())
    }
}

#[account]
pub struct State {
    pub admin: Pubkey,
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = payer, space = 8 + 32)]
    pub state: Account<'info, State>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub system_program: Program<'info, System>,
}

/// Vulnerable context: admin is NOT a signer, so anyone can pass any pubkey here.
#[derive(Accounts)]
pub struct VulnerableSetAdmin<'info> {
    #[account(mut)]
    pub state: Account<'info, State>,
    /// CHECK: Vulnerable on purpose: no signer requirement, no key check.
    pub admin: UncheckedAccount<'info>,
}

/// Secure context: admin must sign.
/// (We also verify it matches the stored admin in the handler.)
#[derive(Accounts)]
pub struct SecureSetAdmin<'info> {
    #[account(mut)]
    pub state: Account<'info, State>,
    pub admin: Signer<'info>,
}

#[error_code]
pub enum SecurityError {
    #[msg("Admin authority is invalid for this state.")]
    InvalidAdmin,
}
