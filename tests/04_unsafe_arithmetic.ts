import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("04 - unsafe_arithmetic", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.UnsafeArithmetic as anchor.Program;

  it("secure: checked math prevents overflow", async () => {
    const payer = provider.wallet as anchor.Wallet;
    const vault = anchor.web3.Keypair.generate();

    await program.methods.initialize()
      .accounts({
        vault: vault.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([vault])
      .rpc();

    // Set near max with vulnerable deposit (demonstrates the danger)
    await program.methods.vulnerableDeposit(new anchor.BN("18446744073709551610"))
      .accounts({ vault: vault.publicKey })
      .rpc();

    // Secure deposit by 10 should overflow and fail
    try {
      await program.methods.secureDeposit(new anchor.BN(10))
        .accounts({ vault: vault.publicKey })
        .rpc();
      expect.fail("expected overflow");
    } catch (e: any) {
      expect(String(e)).to.include("Overflow");
    }
  });

  it("secure: prevents underflow", async () => {
    const payer = provider.wallet as anchor.Wallet;
    const vault = anchor.web3.Keypair.generate();

    await program.methods.initialize()
      .accounts({
        vault: vault.publicKey,
        payer: payer.publicKey,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .signers([vault])
      .rpc();

    try {
      await program.methods.secureWithdraw(new anchor.BN(1))
        .accounts({ vault: vault.publicKey })
        .rpc();
      expect.fail("expected insufficient");
    } catch (e: any) {
      expect(String(e)).to.include("Insufficient");
    }
  });
});
