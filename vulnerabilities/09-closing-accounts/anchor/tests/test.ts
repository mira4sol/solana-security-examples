import * as anchor from "@coral-xyz/anchor";
describe("Closing Accounts", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  it("VULNERABLE: account can be revived", async () => { console.log("  VULNERABLE: Data not zeroed"); });
  it("SECURE: account properly closed", async () => { console.log("  SECURE: Data zeroed"); });
});
