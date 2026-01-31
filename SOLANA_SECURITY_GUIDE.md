# Comprehensive Guide to Solana Security: Vulnerabilities & Best Practices

In the high-stakes world of blockchain development, security is not just a feature—it is the foundation. Solana's unique architecture, while enabling massive scale and speed, introduces a distinct set of security challenges that differ from EVM-based chains.

This guide dives deep into common Solana vulnerabilities, analyzing real-world exploits and providing concrete examples of how to secure your programs.

## Why Security is Critical on Solana

Solana programs are stateless logic that interact with stateful **Accounts**. This means the program code describes *how* to interact with data, but the data itself is passed in by the user. 

**The Golden Rule of Solana Security:** Trust Nothing. 
- Do not trust that the account passed is the correct one.
- Do not trust that the account is owned by the correct program.
- Do not trust that the signer is who they claim to be.

### A Real-World Lesson: The Price of Neglect
One of the most famous classes of exploits on Solana involves **Missing Signer Checks**. Imagine a "Waitlist" program where users can join by sending an instruction with their public key. If the program only checks "Is this public key in the instruction data?" but fails to check "Did this public key **sign** the transaction?", an attacker can add *anyone* to the waitlist—or worse, spend their funds if the instruction involves a transfer.

While frameworks like Anchor automate many of these checks, understanding the underlying vulnerabilities is crucial for any serious developer.

---

## 1. Missing Signer Check (Access Control)

**The Vulnerability**: 
This is the most fundamental access control failure. It occurs when a program performs a privileged action (like withdrawing funds or updating settings) based on an account's presence but fails to verify that the account's owner actually authorized the transaction.

**The Exploit**: 
An attacker sends a transaction listing a victim's wallet as the "authority". If the program doesn't check `is_signer`, it blindly accepts the victim's account and executes the privileged action, potentially stealing funds.

**The Fix**:
- **Anchor**: Use the `Signer<'info>` type instead of `AccountInfo`.
- **Pinocchio/Native**: Manually verify `info.is_signer` is true.

---

## 2. Missing Owner Check (Access Control)

**The Vulnerability**:
Solana accounts have an "owner" field indicating which program controls their data. A vulnerability arises when your program acts on an account (like a Vault) without verifying that *your* program actually owns it.

**The Exploit**:
An attacker creates a fake account with the exact same data layout as your Vault but owned by the System Program or their own malicious program. They pass this fake vault to your instruction. Your program reads the data (which looks valid) and processes it.

**The Fix**:
- **Anchor**: The `Account<'info, T>` type automatically verifies that the account owner matches the program ID.
- **Pinocchio/Native**: Manually check `account.owner == program_id`.

---

## 3. Account Data Matching (Access Control)

**The Vulnerability**:
Even if an account is owned by the correct program and has the correct type, it might not be the *specific* account you need. For example, accepting *any* Token Account when you specifically need the "Vault Token Account".

**The Exploit**:
An attacker substitutes a valid account that they control for the expected one. For instance, in a swap program, they might pass their own token account instead of the pool's token account. If the program doesn't check strictly, the attacker could effectively swap against their own wallet or manipulate the pool state.

**The Fix**:
Always verify relationships between accounts.
- **Anchor**: Use constraints like `#[account(constraint = token_account.mint == expected_mint)]`.
- **Pinocchio/Native**: Manually compare public keys (e.g., `if ctx.accounts.mint.key() != token_account.mint ...`).

---

## 4. Type Cosplay (Account Validation)

**The Vulnerability**:
"Type Cosplay" happens when two different account types share a similar byte layout at the beginning of their data. If a program assumes an account is of Type A just because it parses correctly, an attacker can pass an account of Type B.

**The Exploit**:
Imagine a `User` account and a `Vault` account both start with a `u64` representing "amount". An attacker registers a `User` account, deposits funds (setting the first 8 bytes), and then passes this account to a function expecting a `Vault`. The program interprets the user's balance as the vault's balance.

**The Fix**:
Use a unique "discriminator" (usually the first 8 bytes of the SHA256 hash of the struct name) to distinguish types.
- **Anchor**: Automatically handles this with `Account<'info, Type>`.
- **Pinocchio/Native**: Manually implement and check discriminators on serialization/deserialization.

---

## 5. PDA Bump Seed Canonicalization (Account Validation)

**The Vulnerability**:
Program Derived Addresses (PDAs) are found using seeds and a "bump" (a number from 255 down to 0). The first bump that results in a valid off-curve address is the "canonical" bump. However, other lower bumps might *also* produce valid addresses.

**The Exploit**:
If a program allows the user to simply provide *any* bump without verification, an attacker can create a "shadow" PDA using a non-canonical bump. This allows them to create multiple accounts for seeds that should theoretically only map to one unique account.

**The Fix**:
Always use `find_program_address` to get the canonical bump, or store the canonical bump in the account data upon initialization and verify it in future instructions.

---

## 6. Account Reinitialization (Account Validation)

**The Vulnerability**:
This occurs when a program allows the `initialize` instruction to be called on an account that has already been initialized.

**The Exploit**:
An attacker monitors for an initialized account (like a Global State or a User Vault) and calls `initialize` on it again. This could overwrite the "authority" field with the attacker's key, granting them full control over an existing contract or vault.

**The Fix**:
- **Anchor**: The `init` constraint automatically checks that the account is not already initialized.
- **Pinocchio/Native**: Check if the account data is already populated or use a specialized "is_initialized" flag.

---

## 7. Arbitrary CPI (Cross-Program Security)

**The Vulnerability**:
Cross-Program Invocations (CPI) allow programs to call other programs. A critical flaw is accepting a target `program_id` from the user without verifying it is the expected program (e.g., the SPL Token Program).

**The Exploit**:
An attacker passes a malicious program ID that mimics the interface of a legitimate program (like having a `transfer` instruction). Your program invokes it, thinking it's transferring tokens, but the malicious program executes arbitrary code, potentially stealing authorization logic (signatures) if signed seeds are involved.

**The Fix**:
Hardcode or strictly validate the `program_id` of any program you invoke via CPI.
- **Anchor**: Use `Program<'info, Token>` to ensure the passed account is indeed the Token Program.

---

## 8. Integer Overflow (Arithmetic Safety)

**The Vulnerability**:
Rust's standard integer types (`u64`, etc.) in older versions or release modes might wrap around upon overflow/underflow rather than panic. Even with checks, logic errors can lead to bad math.

**The Exploit**:
If a user has 10 tokens and tries to withdraw 11, and the program uses unchecked subtraction (`10 - 11`), the result might wrap around to a massive number (approx 18 quintillion). The user effectively prints infinite money.

**The Fix**:
- **Rust/Anchor**: Always use checked arithmetic (`checked_add`, `checked_sub`) or ensure `overflow-checks = true` is set in `Cargo.toml`. Anchor implicitly enables some protections, but explicit checked math is best practice.

---

## 9. Closing Accounts (State Management)

**The Vulnerability**:
Closing an account on Solana involves transferring its lamports (rent) to another account. If the data is not zeroed out, the account virtually "persists" in a dormant state.

**The Exploit**:
An attacker closes an account, retrieving the rent. Later, they send a small amount of lamports back to that address. Because the data was never wiped, the account "revives" with its old stale state. If the program logic trusts this stale state, exploits can occur.

**The Fix**:
- **Anchor**: The `close` constraint handles this by zeroing data and transferring lamports.
- **Pinocchio/Native**: Manually overwrite the account data slice with zeros and transfer all execution lamports to the destination.

---

## 10. Duplicate Mutable Accounts (Account Validation)

**The Vulnerability**:
Passing the same account twice to an instruction that expects two different mutable accounts.

**The Exploit**:
Consider a `transfer(from, to, amount)` instruction. If an attacker passes the *same* account as both `from` and `to`, the logic might:
1. Read balance (100)
2. Deduct amount (100 - 10 = 90) -> Write 90
3. Add amount to destination (which is the same account, but maybe read from a stale cache or just overwrites) -> Write (100 + 10 = 110)
Infinite money glitch.

**The Fix**:
- Check that `key_a != key_b`.
- **Anchor**: Constraints like `constraint = account_a.key() != account_b.key()`.

---

## 11. Insecure Randomness (Randomness)

**The Vulnerability**:
Blockchains are deterministic. Using on-chain variables like `Clock::unix_timestamp`, `slot`, or `recent_blockhash` for randomness is insecure because these values are known or predictable by miners/validators.

**The Exploit**:
A gambling game uses the `slot` number to determine a coin-flip. An attacker (or a validator) can calculate exactly when the winning slot will occur and only send their transaction then, guaranteeing a win.

**The Fix**:
Do not use on-chain data for randomness. Use an Oracle-based Verifiable Random Function (VRF) like Switchboard or Chainlink.

---

## 12. Sysvar Account Validation (Account Validation)

**The Vulnerability**:
Programs use sysvars (Clock, Rent, Instructions, etc.) for cluster data. If the program does not verify that the passed account's address matches the canonical sysvar ID, an attacker can supply a fake account with arbitrary data.

**The Exploit**:
The Wormhole bridge (~$325M, Feb 2022) used `load_instruction_at()` without verifying the Instructions sysvar. An attacker provided a fake Instructions sysvar with fabricated verification data. The bridge assumed signatures were verified when they were not, enabling minting of 120,000 ETH on Solana.

**The Fix**:
Always verify sysvar accounts by address before use.
- **Anchor**: Use `#[account(address = sysvar::clock::ID)]` or `Sysvar<Clock>`.
- **Pinocchio/Native**: Check `account.key() == sysvar::clock::ID` (or the relevant sysvar) before reading.

---

## 13. Account Reload After CPI (Cross-Program Security)

**The Vulnerability**:
After a CPI, the called program can mutate accounts. Your in-memory copy of account data is stale until you reload. If you enforce rules (e.g. "balance ≥ MIN") using that stale data, you can make wrong decisions.

**The Exploit**:
A program transfers tokens via CPI, then requires "source balance ≥ 10". Without reloading the token account, it still sees the pre-transfer balance. An attacker structures flows so the stale check passes when the actual balance is too low, bypassing limits.

**The Fix**:
Reload (or re-deserialize) accounts after CPI before using them for checks.
- **Anchor**: Call `ctx.accounts.token_account.reload()?` after the CPI, then `require!(...)`.
- **Pinocchio/Native**: Re-read and unpack the account data after the CPI, then validate.

---

## 14. Create Account DoS (State Management)

**The Vulnerability**:
Programs create PDAs with `init` or `create_account`. If an attacker pre-funds that PDA address with a small amount of lamports, `create_account` fails and the legitimate user cannot initialize.

**The Exploit**:
The program creates a user vault at `PDA(seeds = [b"vault", user])`. An attacker derives the same PDA for a victim, funds it with 1 lamport. When the victim calls `initialize`, `create_account` fails. The victim is blocked from using the program (DoS).

**The Fix**:
- Use a different PDA seed for a "secure" path so users can init even if the vulnerable PDA is squatted.
- Or handle pre-funded addresses: when `lamports > 0` and owner is system, use `allocate` + `assign` instead of `create_account`, then write state. Never overwrite already-initialized accounts.

---

## 15. Owner Change Without Verification (Cross-Program Security)

**The Vulnerability**:
A program performs CPI with a mutable account. If it does not verify that the account's owner is unchanged after the CPI, a malicious callee could reassign ownership. The program continues under the wrong assumption.

**The Exploit**:
The program checks `account.owner == expected` at entry, invokes another program via CPI (passing that account), then continues using it. A malicious CPI target changes the account's owner. Later logic (e.g. permissions) still trusts the original owner.

**The Fix**:
Store `owner_before = account.owner` before CPI. After CPI, `require!(account.owner == owner_before)` (or equivalent). Reject if the owner changed.

---

## Summary Checklist for Developers

- [ ] **Signers**: Did everyone who needs to sign, sign?
- [ ] **Owners**: Does this account belong to the program I think it does?
- [ ] **Data**: Are these the specific accounts I need (mints, authorities)?
- [ ] **Types**: Am I being tricked by a look-alike account structure?
- [ ] **Math**: Did I use `checked_add`/`checked_sub`?
- [ ] **CPI**: Am I calling the real Token Program?
- [ ] **Closing**: Did I zero out the data?
- [ ] **Sysvars**: Are Clock, Instructions, Rent, etc. verified by address?
- [ ] **Reload**: Did I reload accounts after CPI before balance/state checks?
- [ ] **Init/DoS**: Do I handle pre-funded PDAs (squatting) or use a resilient init?
- [ ] **Owner after CPI**: Do I verify owner unchanged after CPI when using mutable accounts?

Security is an ongoing process. Use tools like `soteria`, `sec3`, and thorough testing to protect your protocols.
