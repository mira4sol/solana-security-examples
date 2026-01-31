import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";
import { OwnerChangeAnchor } from "../target/types/owner_change_anchor";

describe("Owner Change Without Verification", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.OwnerChangeAnchor as Program<OwnerChangeAnchor>;

  before(async () => {
    const airdrop = await provider.connection.requestAirdrop(
      provider.wallet.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdrop);
  });

  describe("VULNERABLE: cpi_vulnerable", () => {
    it("runs CPI without owner check (baseline)", async () => {
      const mutable = Keypair.generate();
      const rent = await provider.connection.getMinimumBalanceForRentExemption(0);
      const create = SystemProgram.createAccount({
        fromPubkey: provider.wallet.publicKey,
        newAccountPubkey: mutable.publicKey,
        lamports: rent,
        space: 0,
        programId: SystemProgram.programId,
      });
      const sig = await provider.sendAndConfirm(
        new anchor.web3.Transaction().add(create)
      );
      expect(sig).to.be.a("string");

      await program.methods
        .cpiVulnerable()
        .accounts({
          mutableAccount: mutable.publicKey,
          cpiTarget: SystemProgram.programId,
        })
        .rpc();

      console.log("  VULNERABLE: CPI done, no owner check");
    });
  });

  describe("SECURE: cpi_secure", () => {
    it("runs CPI and verifies owner unchanged", async () => {
      const mutable = Keypair.generate();
      const rent = await provider.connection.getMinimumBalanceForRentExemption(0);
      const create = SystemProgram.createAccount({
        fromPubkey: provider.wallet.publicKey,
        newAccountPubkey: mutable.publicKey,
        lamports: rent,
        space: 0,
        programId: SystemProgram.programId,
      });
      await provider.sendAndConfirm(new anchor.web3.Transaction().add(create));

      await program.methods
        .cpiSecure()
        .accounts({
          mutableAccount: mutable.publicKey,
          cpiTarget: SystemProgram.programId,
        })
        .rpc();

      console.log("  SECURE: CPI done, owner verified unchanged");
    });
  });
});
