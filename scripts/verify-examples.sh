#!/bin/bash
# Verify all Solana Security Examples
# This script checks that all examples compile, test, and have proper documentation

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"

echo "=============================================="
echo "  Solana Security Examples - Verification"
echo "=============================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

ERRORS=0

check_file() {
    if [ -f "$1" ]; then
        echo -e "${GREEN}  ✓ $2${NC}"
        return 0
    else
        echo -e "${RED}  ✗ $2 (missing)${NC}"
        ((ERRORS++))
        return 1
    fi
}

check_dir() {
    if [ -d "$1" ]; then
        echo -e "${GREEN}  ✓ $2${NC}"
        return 0
    else
        echo -e "${RED}  ✗ $2 (missing)${NC}"
        ((ERRORS++))
        return 1
    fi
}

# Check root files
echo -e "${YELLOW}Checking root files...${NC}"
check_file "$ROOT_DIR/README.md" "README.md"
check_file "$ROOT_DIR/Cargo.toml" "Cargo.toml"
check_file "$ROOT_DIR/package.json" "package.json"
echo ""

# Check docs
echo -e "${YELLOW}Checking documentation...${NC}"
check_file "$ROOT_DIR/docs/VULNERABILITY_INDEX.md" "docs/VULNERABILITY_INDEX.md"
check_file "$ROOT_DIR/docs/FRAMEWORK_COMPARISON.md" "docs/FRAMEWORK_COMPARISON.md"
check_file "$ROOT_DIR/docs/ANCHOR_SECURITY.md" "docs/ANCHOR_SECURITY.md"
check_file "$ROOT_DIR/docs/PINOCCHIO_SECURITY.md" "docs/PINOCCHIO_SECURITY.md"
check_file "$ROOT_DIR/docs/TESTING_GUIDE.md" "docs/TESTING_GUIDE.md"
echo ""

# Check each vulnerability
VULNERABILITIES=(
    "01-missing-signer-check"
    "02-missing-owner-check"
    "03-account-data-matching"
    "04-type-cosplay"
    "05-pda-bump-seed-canonicalization"
    "06-account-reinitialization"
    "07-arbitrary-cpi"
    "08-integer-overflow"
    "09-closing-accounts"
    "10-duplicate-mutable-accounts"
    "11-insecure-randomness"
)

for vuln in "${VULNERABILITIES[@]}"; do
    echo -e "${YELLOW}Checking $vuln...${NC}"
    vuln_dir="$ROOT_DIR/vulnerabilities/$vuln"
    
    check_file "$vuln_dir/README.md" "README.md"
    check_file "$vuln_dir/assets/illustration.svg" "assets/illustration.svg"
    
    # Anchor checks
    check_dir "$vuln_dir/anchor" "anchor/"
    check_file "$vuln_dir/anchor/Cargo.toml" "anchor/Cargo.toml"
    check_file "$vuln_dir/anchor/Anchor.toml" "anchor/Anchor.toml"
    check_file "$vuln_dir/anchor/src/lib.rs" "anchor/src/lib.rs"
    check_file "$vuln_dir/anchor/src/vulnerable.rs" "anchor/src/vulnerable.rs"
    check_file "$vuln_dir/anchor/src/secure.rs" "anchor/src/secure.rs"
    check_file "$vuln_dir/anchor/tests/test.ts" "anchor/tests/test.ts"
    
    # Pinocchio checks
    check_dir "$vuln_dir/pinocchio" "pinocchio/"
    check_file "$vuln_dir/pinocchio/Cargo.toml" "pinocchio/Cargo.toml"
    check_file "$vuln_dir/pinocchio/src/lib.rs" "pinocchio/src/lib.rs"
    check_file "$vuln_dir/pinocchio/src/vulnerable.rs" "pinocchio/src/vulnerable.rs"
    check_file "$vuln_dir/pinocchio/src/secure.rs" "pinocchio/src/secure.rs"
    
    echo ""
done

# Summary
echo "=============================================="
echo "  Verification Summary"
echo "=============================================="

if [ $ERRORS -gt 0 ]; then
    echo -e "${RED}Found $ERRORS missing files/directories${NC}"
    exit 1
else
    echo -e "${GREEN}All files and directories present!${NC}"
fi

# Try to build
echo ""
echo -e "${YELLOW}Running build verification...${NC}"
"$SCRIPT_DIR/build-all.sh"

echo ""
echo -e "${YELLOW}Running test verification...${NC}"
"$SCRIPT_DIR/run-all-tests.sh"

echo ""
echo -e "${GREEN}All verifications passed!${NC}"
