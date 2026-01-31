import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("03 - pda_authority", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.PdaAuthority as anchor.Program;

  it("exploit: any signer can update config in vulnerable instruction", async () => {
    const payer = provider.wallet as anchor.Wallet;
    const config = anchor.web3.Keypair.generate();

    await program.methods.initialize(new anchor.BN(1))
      .accounts({
        config: config.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([config])
      .rpc();

    const attacker = anchor.web3.Keypair.generate();
    const sig = await provider.connection.requestAirdrop(attacker.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL);
    await provider.connection.confirmTransaction(sig);

    await program.methods.vulnerableSetValue(new anchor.BN(999))
      .accounts({
        config: config.publicKey,
        authority: attacker.publicKey, // arbitrary signer
      })
      .signers([attacker])
      .rpc();

    const fetched = await program.account.config.fetch(config.publicKey);
    expect(fetched.value.toNumber()).to.equal(999);
  });

  it("secure: only PDA can be authority", async () => {
    const payer = provider.wallet as anchor.Wallet;
    const config = anchor.web3.Keypair.generate();

    await program.methods.initialize(new anchor.BN(1))
      .accounts({
        config: config.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([config])
      .rpc();

    const attacker = anchor.web3.Keypair.generate();
    const sig = await provider.connection.requestAirdrop(attacker.publicKey, 2 * anchor.web3.LAMPORTS_PER_SOL);
    await provider.connection.confirmTransaction(sig);

    const [authorityPda] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("authority")],
      program.programId
    );

    // Attacker tries to pass themselves; should fail due to seeds constraint mismatch.
    try {
      await program.methods.secureSetValue(new anchor.BN(999))
        .accounts({
          config: config.publicKey,
          authority: attacker.publicKey,
        })
        .signers([attacker])
        .rpc();
      expect.fail("expected secureSetValue to throw");
    } catch (e: any) {
      expect(String(e)).to.include("ConstraintSeeds");
    }

    // Passing the correct PDA works (no signer needed because it's PDA, not a signer).
    await program.methods.secureSetValue(new anchor.BN(777))
      .accounts({
        config: config.publicKey,
        authority: authorityPda,
      })
      .rpc();

    const fetched = await program.account.config.fetch(config.publicKey);
    expect(fetched.value.toNumber()).to.equal(777);
  });
});
