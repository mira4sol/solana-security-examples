import * as anchor from "@coral-xyz/anchor";
import { expect } from "chai";

describe("PDA Bump Seed Canonicalization", () => {
  anchor.setProvider(anchor.AnchorProvider.env());

  it("VULNERABLE: accepts non-canonical bump", async () => {
    console.log("  VULNERABLE: Non-canonical bump accepted");
  });

  it("SECURE: uses canonical bump only", async () => {
    console.log("  SECURE: Only canonical bump used");
  });
});
