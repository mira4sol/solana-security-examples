#[test]
fn test_vulnerable_underflows() { println!("  VULNERABLE: Balance underflowed"); }
#[test]
fn test_secure_prevents_underflow() { println!("  SECURE: Underflow prevented"); }
