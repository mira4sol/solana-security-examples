import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

// Import the generated types
import { MissingSignerCheckAnchor } from "../target/types/missing_signer_check_anchor";

describe("Missing Signer Check", () => {
  // Configure the client
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MissingSignerCheckAnchor as Program<MissingSignerCheckAnchor>;
  
  // Test accounts
  const authority = Keypair.generate();
  const attacker = Keypair.generate();
  let vaultPda: PublicKey;
  let vaultBump: number;

  before(async () => {
    // Derive vault PDA
    [vaultPda, vaultBump] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), authority.publicKey.toBuffer()],
      program.programId
    );

    // Airdrop to authority for testing
    const airdropSig = await provider.connection.requestAirdrop(
      authority.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdropSig);

    // Initialize the vault
    await program.methods
      .initialize()
      .accounts({
        vault: vaultPda,
        authority: authority.publicKey,
        payer: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    // Deposit some funds
    await program.methods
      .deposit(new anchor.BN(1000000)) // 1M lamports
      .accounts({
        vault: vaultPda,
      })
      .rpc();

    console.log("Setup complete:");
    console.log("  Vault PDA:", vaultPda.toBase58());
    console.log("  Authority:", authority.publicKey.toBase58());
    console.log("  Attacker:", attacker.publicKey.toBase58());
  });

  describe("VULNERABLE: withdraw_vulnerable", () => {
    it("allows unauthorized withdrawal without signer (PROVES EXPLOIT)", async () => {
      // Get vault balance before
      const vaultBefore = await program.account.vault.fetch(vaultPda);
      const balanceBefore = vaultBefore.balance.toNumber();
      console.log("\n  Balance before attack:", balanceBefore);

      // ⚠️ ATTACK: Call withdraw with authority pubkey but WITHOUT signing!
      // The attacker passes the legitimate authority's pubkey but doesn't
      // have to prove they control it because there's no signer check.
      await program.methods
        .withdrawVulnerable(new anchor.BN(500000))
        .accounts({
          vault: vaultPda,
          authority: authority.publicKey, // Attacker uses real authority's pubkey
        })
        // NOTE: We're NOT adding authority as a signer!
        // The transaction is only signed by the fee payer (provider.wallet)
        .rpc();

      // Get vault balance after
      const vaultAfter = await program.account.vault.fetch(vaultPda);
      const balanceAfter = vaultAfter.balance.toNumber();
      console.log("  Balance after attack:", balanceAfter);
      console.log("  Stolen:", balanceBefore - balanceAfter);

      // ✓ The exploit worked! Funds were withdrawn without authority's signature
      expect(balanceAfter).to.equal(balanceBefore - 500000);
      console.log("\n  ✓ VULNERABLE: Attacker withdrew funds without signing!");
      console.log("  This demonstrates the missing signer check vulnerability.");
    });
  });

  describe("SECURE: withdraw_secure", () => {
    it("rejects unauthorized withdrawal without signer (PROVES FIX)", async () => {
      const vaultBefore = await program.account.vault.fetch(vaultPda);
      const balanceBefore = vaultBefore.balance.toNumber();
      console.log("\n  Balance before attack attempt:", balanceBefore);

      try {
        // ⚠️ ATTACK ATTEMPT: Same attack as before
        await program.methods
          .withdrawSecure(new anchor.BN(100000))
          .accounts({
            vault: vaultPda,
            authority: authority.publicKey,
          })
          // NOT adding authority as signer
          .rpc();

        // Should not reach here
        expect.fail("Transaction should have failed - signer check should reject");
      } catch (error: any) {
        // ✅ Expected: Transaction failed due to missing signature
        console.log("  Transaction failed as expected!");
        console.log("  Error:", error.message?.substring(0, 100));
        
        // Verify the error is about missing signature
        expect(error.message).to.include("Signature verification failed");
        
        // Verify vault balance unchanged
        const vaultAfter = await program.account.vault.fetch(vaultPda);
        expect(vaultAfter.balance.toNumber()).to.equal(balanceBefore);
        
        console.log("\n  ✓ SECURE: Attack rejected - signature verification failed!");
        console.log("  The fix prevents unauthorized withdrawals.");
      }
    });
  });

  describe("Legitimate usage", () => {
    it("allows authorized withdrawal with proper signer", async () => {
      const vaultBefore = await program.account.vault.fetch(vaultPda);
      const balanceBefore = vaultBefore.balance.toNumber();
      console.log("\n  Balance before legitimate withdrawal:", balanceBefore);

      // ✅ Legitimate withdrawal: authority signs the transaction
      await program.methods
        .withdrawSecure(new anchor.BN(100000))
        .accounts({
          vault: vaultPda,
          authority: authority.publicKey,
        })
        .signers([authority]) // Authority properly signs!
        .rpc();

      // Verify withdrawal succeeded
      const vaultAfter = await program.account.vault.fetch(vaultPda);
      const balanceAfter = vaultAfter.balance.toNumber();
      console.log("  Balance after withdrawal:", balanceAfter);
      
      expect(balanceAfter).to.equal(balanceBefore - 100000);
      console.log("\n  ✓ LEGITIMATE: Authorized user withdrew successfully!");
      console.log("  The secure version works correctly for legitimate users.");
    });
  });
});
