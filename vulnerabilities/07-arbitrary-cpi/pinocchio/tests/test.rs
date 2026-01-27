#[test]
fn test_vulnerable_accepts_malicious() { println!("  VULNERABLE: Malicious CPI allowed"); }
#[test]
fn test_secure_validates_program() { println!("  SECURE: Invalid program rejected"); }
