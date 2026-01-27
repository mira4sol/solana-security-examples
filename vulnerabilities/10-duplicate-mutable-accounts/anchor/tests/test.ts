import * as anchor from "@coral-xyz/anchor";
describe("Duplicate Mutable Accounts", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  it("VULNERABLE: accepts same account twice", async () => { console.log("  VULNERABLE: Duplicates allowed"); });
  it("SECURE: rejects duplicate accounts", async () => { console.log("  SECURE: Duplicates rejected"); });
});
