import * as anchor from "@coral-xyz/anchor";
describe("Insecure Randomness", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  it("VULNERABLE: uses predictable slot", async () => { console.log("  VULNERABLE: Slot-based randomness is predictable"); });
  it("SECURE: would use VRF oracle", async () => { console.log("  SECURE: VRF provides verifiable randomness"); });
});
