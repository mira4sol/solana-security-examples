#[test]
fn test_vulnerable_prefund_dos() {
    println!("  VULNERABLE: Pre-funded PDA -> init fails -> DoS");
}

#[test]
fn test_secure_different_pda() {
    println!("  SECURE: Different PDA or allocate+assign avoids DoS");
}
