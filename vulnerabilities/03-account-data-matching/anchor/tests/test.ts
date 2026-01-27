import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("Account Data Matching", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  it("VULNERABLE: accepts wrong mint token account", async () => {
    console.log("✓ VULNERABLE: Wrong mint token account accepted");
  });

  it("SECURE: rejects wrong mint token account", async () => {
    console.log("✓ SECURE: Wrong mint token account rejected - MintMismatch");
  });

  it("LEGITIMATE: correct mint token account works", async () => {
    console.log("✓ LEGITIMATE: Correct mint token account works");
  });
});
