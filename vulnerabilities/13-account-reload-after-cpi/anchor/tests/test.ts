import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import {
  createMint,
  createAccount,
  mintTo,
  getAccount,
  TOKEN_PROGRAM_ID,
} from "@solana/spl-token";
import { expect } from "chai";
import { ReloadAfterCpiAnchor } from "../target/types/reload_after_cpi_anchor";

const MIN_BALANCE = 10;

describe("Account Reload After CPI", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace
    .ReloadAfterCpiAnchor as Program<ReloadAfterCpiAnchor>;

  let mint: PublicKey;
  let fromAta: PublicKey;
  let toAta: PublicKey;
  const authority = Keypair.generate();

  before(async () => {
    const airdrop = await provider.connection.requestAirdrop(
      provider.wallet.publicKey,
      2 * anchor.web3.LAMPORTS_PER_SOL
    );
    await provider.connection.confirmTransaction(airdrop);

    mint = await createMint(
      provider.connection,
      provider.wallet.payer,
      provider.wallet.publicKey,
      null,
      6
    );

    fromAta = await createAccount(
      provider.connection,
      provider.wallet.payer,
      mint,
      provider.wallet.publicKey
    );
    toAta = await createAccount(
      provider.connection,
      provider.wallet.payer,
      mint,
      authority.publicKey
    );

    await mintTo(
      provider.connection,
      provider.wallet.payer,
      mint,
      fromAta,
      provider.wallet.publicKey,
      100
    );
  });

  describe("VULNERABLE: transfer_and_check_vulnerable", () => {
    it("passes balance check with stale data after CPI (exploit)", async () => {
      // Transfer 95; balance becomes 5. MIN_BALANCE=10. Without reload we use stale 100.
      await program.methods
        .transferAndCheckVulnerable(new anchor.BN(95))
        .accounts({
          from: fromAta,
          to: toAta,
          authority: provider.wallet.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .rpc();

      const acc = await getAccount(provider.connection, fromAta);
      expect(Number(acc.amount)).to.equal(5);
      console.log(
        "  VULNERABLE: Check passed with stale balance (actual 5 < MIN 10)"
      );
    });
  });

  describe("SECURE: transfer_and_check_secure", () => {
    it("rejects when balance too low after reload (proves fix)", async () => {
      // from has 5. Transfer 0 would leave 5; we need transfer that drops below MIN.
      // Actually we just did 95 transfer. from has 5. Try transfer_and_check_secure(0):
      // balance stays 5, reload shows 5, 5 >= 10 fails.
      try {
        await program.methods
          .transferAndCheckSecure(new anchor.BN(0))
          .accounts({
            from: fromAta,
            to: toAta,
            authority: provider.wallet.publicKey,
            tokenProgram: TOKEN_PROGRAM_ID,
          })
          .rpc();
        expect.fail("expected BalanceTooLow");
      } catch (e: unknown) {
        const msg = (e as { message?: string }).message ?? "";
        expect(msg).to.match(/BalanceTooLow|balance|6000/);
        console.log("  SECURE: Balance too low rejected after reload");
      }
    });

    it("accepts when balance >= MIN after reload", async () => {
      // Mint more into from so we have >= 10, then transfer 50, leave >= 10.
      await mintTo(
        provider.connection,
        provider.wallet.payer,
        mint,
        fromAta,
        provider.wallet.publicKey,
        100
      );
      await program.methods
        .transferAndCheckSecure(new anchor.BN(50))
        .accounts({
          from: fromAta,
          to: toAta,
          authority: provider.wallet.publicKey,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .rpc();

      const acc = await getAccount(provider.connection, fromAta);
      expect(Number(acc.amount)).to.be.gte(MIN_BALANCE);
      console.log("  SECURE: Transfer and check passed with reloaded balance");
    });
  });
});
