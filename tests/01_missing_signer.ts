import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("01 - missing_signer", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MissingSigner as anchor.Program;

  it("exploit: anyone can set admin in vulnerable instruction", async () => {
    const state = anchor.web3.Keypair.generate();
    const payer = provider.wallet as anchor.Wallet;

    // Initialize with payer as admin
    await program.methods.initialize(payer.publicKey)
      .accounts({
        state: state.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([state])
      .rpc();

    const attacker = anchor.web3.Keypair.generate();

    // Fund attacker
    const sig = await provider.connection.requestAirdrop(attacker.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL);
    await provider.connection.confirmTransaction(sig);

    // Vulnerable call: attacker changes admin to themselves without being the stored admin or signer constraint
    await program.methods.vulnerableSetAdmin(attacker.publicKey)
      .accounts({
        state: state.publicKey,
        admin: attacker.publicKey, // arbitrary
      })
      .signers([attacker])
      .rpc();

    const fetched = await program.account.state.fetch(state.publicKey);
    expect(fetched.admin.toBase58()).to.equal(attacker.publicKey.toBase58());
  });

  it("secure: rejects non-admin signer", async () => {
    const state = anchor.web3.Keypair.generate();
    const payer = provider.wallet as anchor.Wallet;

    await program.methods.initialize(payer.publicKey)
      .accounts({
        state: state.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([state])
      .rpc();

    const attacker = anchor.web3.Keypair.generate();
    const sig = await provider.connection.requestAirdrop(attacker.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL);
    await provider.connection.confirmTransaction(sig);

    try {
      await program.methods.secureSetAdmin(attacker.publicKey)
        .accounts({
          state: state.publicKey,
          admin: attacker.publicKey,
        })
        .signers([attacker])
        .rpc();
      expect.fail("expected secureSetAdmin to throw");
    } catch (e: any) {
      expect(String(e)).to.include("InvalidAdmin");
    }
  });
});
