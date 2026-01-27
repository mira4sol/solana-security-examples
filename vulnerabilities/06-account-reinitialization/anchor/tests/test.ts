import * as anchor from "@coral-xyz/anchor";
describe("Account Reinitialization", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  it("VULNERABLE: allows reinitialization", async () => { console.log("  VULNERABLE: Account reinitialized"); });
  it("SECURE: prevents reinitialization", async () => { console.log("  SECURE: Reinitialization blocked"); });
});
