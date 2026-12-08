import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

import { TypeCosplayAnchor } from "../target/types/type_cosplay_anchor";

const VAULT_BALANCE = 1_000_000;
const USER_POINTS = 5_000_000;
// Larger than the vault balance, so this can only succeed by reading User.points.
const ATTACK_AMOUNT = 2_000_000;
const LEGIT_AMOUNT = 100_000;

describe("Type Cosplay", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.TypeCosplayAnchor as Program<TypeCosplayAnchor>;

  const authority = Keypair.generate();
  let vaultPda: PublicKey;
  let userPda: PublicKey;

  before(async () => {
    [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), authority.publicKey.toBuffer()],
      program.programId
    );
    [userPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("user"), authority.publicKey.toBuffer()],
      program.programId
    );

    const airdropSig = await provider.connection.requestAirdrop(
      authority.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdropSig);

    await program.methods
      .initialize(new anchor.BN(VAULT_BALANCE), new anchor.BN(USER_POINTS))
      .accounts({
        vault: vaultPda,
        user: userPda,
        authority: authority.publicKey,
        payer: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .signers([authority])
      .rpc();

    const vault = await program.account.vault.fetch(vaultPda);
    const user = await program.account.user.fetch(userPda);
    expect(vault.authority.equals(authority.publicKey)).to.be.true;
    expect(vault.balance.toNumber()).to.equal(VAULT_BALANCE);
    expect(user.owner.equals(authority.publicKey)).to.be.true;
    expect(user.points.toNumber()).to.equal(USER_POINTS);

    console.log("Setup complete:");
    console.log("  Vault PDA:", vaultPda.toBase58());
    console.log("  User PDA:", userPda.toBase58());
    console.log("  Authority:", authority.publicKey.toBase58());
  });

  describe("VULNERABLE: withdraw_vulnerable", () => {
    it("accepts a User account as a Vault (PROVES EXPLOIT)", async () => {
      const vaultBefore = await program.account.vault.fetch(vaultPda);
      const userBefore = await program.account.user.fetch(userPda);
      const balanceBefore = vaultBefore.balance.toNumber();
      const pointsBefore = userBefore.points.toNumber();

      console.log("\n  Vault balance before attack:", balanceBefore);
      console.log("  User points before attack:", pointsBefore);

      // User.points lives at the same offset as Vault.balance.
      // The vulnerable instruction never checks the account discriminator.
      await program.methods
        .withdrawVulnerable(new anchor.BN(ATTACK_AMOUNT))
        .accounts({
          vault: userPda,
          authority: authority.publicKey,
        })
        .signers([authority])
        .rpc();

      const vaultAfter = await program.account.vault.fetch(vaultPda);
      const userAfter = await program.account.user.fetch(userPda);

      expect(ATTACK_AMOUNT).to.be.greaterThan(balanceBefore);
      expect(vaultAfter.balance.toNumber()).to.equal(balanceBefore);
      expect(userAfter.points.toNumber()).to.equal(pointsBefore - ATTACK_AMOUNT);

      console.log("  Vault balance after attack:", vaultAfter.balance.toNumber());
      console.log("  User points after attack:", userAfter.points.toNumber());
      console.log("\n VULNERABLE: User account accepted as Vault!");
      console.log("  Points were spent as if they were a vault balance.");
    });
  });

  describe("SECURE: withdraw_secure", () => {
    it("rejects a User account - wrong discriminator (PROVES FIX)", async () => {
      const vaultBefore = await program.account.vault.fetch(vaultPda);
      const userBefore = await program.account.user.fetch(userPda);

      try {
        await program.methods
          .withdrawSecure(new anchor.BN(ATTACK_AMOUNT))
          .accounts({
            vault: userPda,
            authority: authority.publicKey,
          })
          .signers([authority])
          .rpc();

        expect.fail("Transaction should have failed - discriminator check should reject");
      } catch (error: any) {
        const message = error.message ?? "";
        const logs = Array.isArray(error.logs) ? error.logs.join(" ") : "";
        const code = error.error?.errorCode?.code ?? "";
        const combined = `${message} ${logs} ${code}`;

        expect(combined).to.match(/AccountDiscriminatorMismatch|discriminator/i);

        const vaultAfter = await program.account.vault.fetch(vaultPda);
        const userAfter = await program.account.user.fetch(userPda);
        expect(vaultAfter.balance.toNumber()).to.equal(vaultBefore.balance.toNumber());
        expect(userAfter.points.toNumber()).to.equal(userBefore.points.toNumber());

        console.log("\n SECURE: User account rejected - AccountDiscriminatorMismatch");
        console.log("  Account<Vault> refused the User discriminator.");
      }
    });
  });

  describe("Legitimate usage", () => {
    it("allows withdrawal from a real Vault on both paths", async () => {
      const vaultBefore = await program.account.vault.fetch(vaultPda);
      const balanceBefore = vaultBefore.balance.toNumber();
      console.log("\n  Balance before legitimate withdrawal:", balanceBefore);

      await program.methods
        .withdrawVulnerable(new anchor.BN(LEGIT_AMOUNT))
        .accounts({
          vault: vaultPda,
          authority: authority.publicKey,
        })
        .signers([authority])
        .rpc();

      const afterVulnerable = await program.account.vault.fetch(vaultPda);
      expect(afterVulnerable.balance.toNumber()).to.equal(balanceBefore - LEGIT_AMOUNT);

      await program.methods
        .withdrawSecure(new anchor.BN(LEGIT_AMOUNT))
        .accounts({
          vault: vaultPda,
          authority: authority.publicKey,
        })
        .signers([authority])
        .rpc();

      const afterSecure = await program.account.vault.fetch(vaultPda);
      expect(afterSecure.balance.toNumber()).to.equal(balanceBefore - LEGIT_AMOUNT * 2);
      expect(afterSecure.authority.equals(authority.publicKey)).to.be.true;

      console.log("  Balance after withdrawals:", afterSecure.balance.toNumber());
      console.log("\n LEGITIMATE: Real Vault withdrawal succeeded on both paths!");
    });
  });
});
