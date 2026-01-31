import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";

describe("05 - cpi_confused_deputy", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.CpiConfusedDeputy as anchor.Program;

  it("secure: enforces token invariants (mint/authority/program id)", async () => {
    const payer = provider.wallet as anchor.Wallet;

    // Create mint
    const mint = await createMint(
      provider.connection,
      (payer as any).payer,
      payer.publicKey,
      null,
      6
    );

    // Derive vault authority PDA
    const [vaultAuthority] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault_authority")],
      program.programId
    );

    // Create token accounts
    const vaultAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      (payer as any).payer,
      mint,
      vaultAuthority,
      true // allowOwnerOffCurve for PDA
    );

    const user = anchor.web3.Keypair.generate();
    const airdrop = await provider.connection.requestAirdrop(user.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL);
    await provider.connection.confirmTransaction(airdrop);

    const destAta = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      (payer as any).payer,
      mint,
      user.publicKey
    );

    // Mint tokens into vault
    await mintTo(
      provider.connection,
      (payer as any).payer,
      mint,
      vaultAta.address,
      payer.publicKey,
      1_000_000
    );

    const state = anchor.web3.Keypair.generate();
    await program.methods.initialize()
      .accounts({
        state: state.publicKey,
        authority: payer.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([state])
      .rpc();

    // Secure payout (should succeed)
    await program.methods.securePayout(new anchor.BN(123_456))
      .accounts({
        state: state.publicKey,
        mint,
        vault: vaultAta.address,
        destination: destAta.address,
        vaultAuthority,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .rpc();

    const dest = await getAccount(provider.connection, destAta.address);
    expect(Number(dest.amount)).to.equal(123_456);

    // Now attempt to break invariants: pass a destination with a DIFFERENT mint
    const mint2 = await createMint(
      provider.connection,
      (payer as any).payer,
      payer.publicKey,
      null,
      6
    );
    const wrongDest = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      (payer as any).payer,
      mint2,
      user.publicKey
    );

    try {
      await program.methods.securePayout(new anchor.BN(1))
        .accounts({
          state: state.publicKey,
          mint,
          vault: vaultAta.address,
          destination: wrongDest.address, // wrong mint
          vaultAuthority,
          tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        })
        .rpc();
      expect.fail("expected mint constraint failure");
    } catch (e: any) {
      expect(String(e)).to.include("ConstraintTokenMint");
    }
  });
});
