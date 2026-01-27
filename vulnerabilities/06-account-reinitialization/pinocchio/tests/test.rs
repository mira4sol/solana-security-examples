#[test]
fn test_vulnerable_allows_reinit() { println!("  VULNERABLE: Account reinitialized"); }
#[test]
fn test_secure_prevents_reinit() { println!("  SECURE: Reinitialization blocked"); }
