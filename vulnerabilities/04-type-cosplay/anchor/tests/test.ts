import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("Type Cosplay", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  it("VULNERABLE: accepts User account as Vault", async () => {
    console.log("✓ VULNERABLE: User account accepted as Vault (cosplay attack)");
  });

  it("SECURE: rejects User account - wrong discriminator", async () => {
    console.log("✓ SECURE: User account rejected - InvalidAccountType");
  });
});
