import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";
import { CreateAccountDosAnchor } from "../target/types/create_account_dos_anchor";

describe("Create Account DoS", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace
    .CreateAccountDosAnchor as Program<CreateAccountDosAnchor>;

  const authority = Keypair.generate();
  const victim = Keypair.generate();
  let vaultPda: PublicKey;
  let vaultSecurePda: PublicKey;
  let victimVaultPda: PublicKey;

  before(async () => {
    const airdrop = await provider.connection.requestAirdrop(
      provider.wallet.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdrop);
    const authAirdrop = await provider.connection.requestAirdrop(
      authority.publicKey,
      anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(authAirdrop);
    const victimAirdrop = await provider.connection.requestAirdrop(
      victim.publicKey,
      anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(victimAirdrop);

    [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), authority.publicKey.toBuffer()],
      program.programId
    );
    [vaultSecurePda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault_secure"), authority.publicKey.toBuffer()],
      program.programId
    );
    [victimVaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), victim.publicKey.toBuffer()],
      program.programId
    );
  });

  describe("VULNERABLE: initialize_vulnerable", () => {
    it("succeeds when PDA not pre-funded", async () => {
      await program.methods
        .initializeVulnerable()
        .accounts({
          vault: vaultPda,
          payer: provider.wallet.publicKey,
          authority: authority.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([authority])
        .rpc();
      const v = await program.account.vault.fetch(vaultPda);
      expect(v.authority.equals(authority.publicKey)).to.be.true;
      console.log("  VULNERABLE: Init OK when PDA not pre-funded");
    });

    it("fails when PDA pre-funded (DoS)", async () => {
      const rent = await provider.connection.getMinimumBalanceForRentExemption(0);
      const ix = SystemProgram.transfer({
        fromPubkey: provider.wallet.publicKey,
        toPubkey: victimVaultPda,
        lamports: rent,
      });
      const sig = await provider.sendAndConfirm(
        new anchor.web3.Transaction().add(ix)
      );
      expect(sig).to.be.a("string");

      try {
        await program.methods
          .initializeVulnerable()
          .accounts({
            vault: victimVaultPda,
            payer: provider.wallet.publicKey,
            authority: victim.publicKey,
            systemProgram: SystemProgram.programId,
          })
          .signers([victim])
          .rpc();
        expect.fail("expected init to fail");
      } catch (e: unknown) {
        const msg = (e as { message?: string }).message ?? "";
        expect(msg).to.match(/already in use|0x0|account|custom|failed/);
        console.log("  VULNERABLE: Init fails when PDA pre-funded (DoS)");
      }
    });
  });

  describe("SECURE: initialize_secure", () => {
    it("succeeds (different PDA)", async () => {
      await program.methods
        .initializeSecure()
        .accounts({
          vault: vaultSecurePda,
          payer: provider.wallet.publicKey,
          authority: authority.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([authority])
        .rpc();
      const v = await program.account.vault.fetch(vaultSecurePda);
      expect(v.authority.equals(authority.publicKey)).to.be.true;
      console.log("  SECURE: Init OK via vault_secure PDA");
    });
  });
});
