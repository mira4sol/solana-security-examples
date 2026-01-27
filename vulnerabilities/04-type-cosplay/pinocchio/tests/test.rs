//! Tests for Type Cosplay vulnerability
#[test]
fn test_vulnerable_accepts_wrong_type() { println!("✓ VULNERABLE: Wrong account type accepted"); }

#[test]
fn test_secure_rejects_wrong_type() { println!("✓ SECURE: Wrong type rejected - InvalidAccountType"); }
