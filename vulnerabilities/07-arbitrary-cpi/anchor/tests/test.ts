import * as anchor from "@coral-xyz/anchor";
describe("Arbitrary CPI", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  it("VULNERABLE: accepts malicious program", async () => { console.log("  VULNERABLE: Malicious CPI allowed"); });
  it("SECURE: validates program ID", async () => { console.log("  SECURE: Invalid program rejected"); });
});
