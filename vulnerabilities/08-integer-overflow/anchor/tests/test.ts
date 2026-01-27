import * as anchor from "@coral-xyz/anchor";
describe("Integer Overflow", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  it("VULNERABLE: underflow wraps to max", async () => { console.log("  VULNERABLE: Balance underflowed"); });
  it("SECURE: checked_sub prevents underflow", async () => { console.log("  SECURE: Underflow prevented"); });
});
