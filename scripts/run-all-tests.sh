#!/bin/bash
# Run all tests for Solana Security Examples
# This script runs both Pinocchio (Rust) and Anchor (TypeScript) tests

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"

echo "=============================================="
echo "  Solana Security Examples - Test Runner"
echo "=============================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

PASSED=0
FAILED=0

# Run Pinocchio tests
echo -e "${YELLOW}Running Pinocchio tests...${NC}"
echo "----------------------------------------------"

cd "$ROOT_DIR"
if cargo test --workspace 2>&1; then
    echo -e "${GREEN}✓ Pinocchio tests passed${NC}"
    ((PASSED++))
else
    echo -e "${RED}✗ Pinocchio tests failed${NC}"
    ((FAILED++))
fi

echo ""

# Run Anchor tests for each vulnerability
echo -e "${YELLOW}Running Anchor tests...${NC}"
echo "----------------------------------------------"

for vuln_dir in "$ROOT_DIR"/vulnerabilities/*/anchor; do
    if [ -d "$vuln_dir" ]; then
        vuln_name=$(basename "$(dirname "$vuln_dir")")
        echo ""
        echo "Testing: $vuln_name (Anchor)"
        
        cd "$vuln_dir"
        if [ -f "Anchor.toml" ]; then
            yarn install --silent 2>/dev/null || true
            anchor build 2>&1 || true
            for so in target/sbpf-solana-solana/release/*.so; do
                [ -f "$so" ] || continue
                base=$(basename "$so")
                if [ ! -f "target/deploy/$base" ]; then
                    mkdir -p target/deploy
                    cp "$so" "target/deploy/$base" || true
                fi
            done
            if anchor test --skip-build 2>&1; then
                echo -e "${GREEN}✓ $vuln_name (Anchor) passed${NC}"
                ((PASSED++))
            else
                echo -e "${RED}✗ $vuln_name (Anchor) failed${NC}"
                ((FAILED++))
            fi
        else
            echo -e "${YELLOW}⚠ Skipping $vuln_name (no Anchor.toml)${NC}"
        fi
    fi
done

# Summary
echo ""
echo "=============================================="
echo "  Test Summary"
echo "=============================================="
echo -e "${GREEN}Passed: $PASSED${NC}"
echo -e "${RED}Failed: $FAILED${NC}"

if [ $FAILED -gt 0 ]; then
    exit 1
fi

echo ""
echo -e "${GREEN}All tests passed!${NC}"
