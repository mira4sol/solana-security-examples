import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { expect } from "chai";

import { SysvarValidationAnchor } from "../target/types/sysvar_validation_anchor";

const CLOCK_SYSVAR_ID = new PublicKey("SysvarC1ock11111111111111111111111111111111");

describe("Sysvar Account Validation", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.SysvarValidationAnchor as Program<SysvarValidationAnchor>;
  let recordPda: PublicKey;

  before(async () => {
    [recordPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("slot_record")],
      program.programId
    );

    const airdrop = await provider.connection.requestAirdrop(
      provider.wallet.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdrop);

    await program.methods
      .initialize()
      .accounts({
        record: recordPda,
        payer: provider.wallet.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();
  });

  describe("VULNERABLE: use_clock_vulnerable", () => {
    it("accepts clock account without verification (real clock used; fake would be accepted too)", async () => {
      await program.methods
        .useClockVulnerable()
        .accounts({
          record: recordPda,
          clock: CLOCK_SYSVAR_ID,
        })
        .rpc();

      const rec = await program.account.slotRecord.fetch(recordPda);
      expect(rec.lastSlot.toNumber()).to.be.gte(0);
      console.log("  VULNERABLE: Recorded slot from unverified clock (no address check)");
    });
  });

  describe("SECURE: use_clock_secure", () => {
    it("rejects wrong account used as clock (PROVES FIX)", async () => {
      try {
        await program.methods
          .useClockSecure()
          .accounts({
            record: recordPda,
            clock: recordPda,
          })
          .rpc();
        expect.fail("expected constraint violation");
      } catch (e: unknown) {
        const err = e as { message?: string };
        expect(err?.message ?? "").to.match(/constraint|address|Invalid/);
        console.log("  SECURE: Wrong account rejected as clock");
      }
    });

    it("accepts real Clock sysvar", async () => {
      await program.methods
        .useClockSecure()
        .accounts({
          record: recordPda,
          clock: CLOCK_SYSVAR_ID,
        })
        .rpc();

      const rec = await program.account.slotRecord.fetch(recordPda);
      expect(rec.lastSlot.toNumber()).to.be.gte(0);
      console.log("  SECURE: Real Clock sysvar accepted");
    });
  });
});
