/**
 * Shared utilities for Anchor security example tests
 */

import { Keypair, PublicKey, Connection, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { Program, AnchorProvider, BN } from "@coral-xyz/anchor";

/**
 * Create a funded keypair for testing
 */
export async function createFundedKeypair(
  connection: Connection,
  lamports: number = LAMPORTS_PER_SOL
): Promise<Keypair> {
  const keypair = Keypair.generate();
  const signature = await connection.requestAirdrop(keypair.publicKey, lamports);
  await connection.confirmTransaction(signature);
  return keypair;
}

/**
 * Create an attacker keypair (unfunded, for exploit tests)
 */
export function createAttacker(): Keypair {
  return Keypair.generate();
}

/**
 * Wait for a transaction to be confirmed
 */
export async function confirmTransaction(
  connection: Connection,
  signature: string
): Promise<void> {
  const latestBlockhash = await connection.getLatestBlockhash();
  await connection.confirmTransaction({
    signature,
    ...latestBlockhash,
  });
}

/**
 * Assert that a transaction fails with a specific error
 */
export async function expectError(
  fn: () => Promise<any>,
  expectedError: string | RegExp
): Promise<void> {
  try {
    await fn();
    throw new Error("Expected transaction to fail, but it succeeded");
  } catch (error: any) {
    const errorMessage = error.message || error.toString();
    if (typeof expectedError === "string") {
      if (!errorMessage.includes(expectedError)) {
        throw new Error(
          `Expected error containing "${expectedError}", got: ${errorMessage}`
        );
      }
    } else {
      if (!expectedError.test(errorMessage)) {
        throw new Error(
          `Expected error matching ${expectedError}, got: ${errorMessage}`
        );
      }
    }
  }
}

/**
 * Create a test vault account data structure
 */
export interface TestVault {
  authority: PublicKey;
  balance: BN;
}

/**
 * Log test result with formatting
 */
export function logTestResult(
  testName: string,
  passed: boolean,
  message?: string
): void {
  const status = passed ? "✓" : "✗";
  const color = passed ? "\x1b[32m" : "\x1b[31m";
  const reset = "\x1b[0m";
  console.log(`${color}${status} ${testName}${reset}${message ? `: ${message}` : ""}`);
}

/**
 * Sleep for a specified number of milliseconds
 */
export function sleep(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}
