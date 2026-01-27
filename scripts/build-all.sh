#!/bin/bash
# Build all Solana Security Example programs
# This script builds both Pinocchio and Anchor programs

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"

echo "=============================================="
echo "  Solana Security Examples - Build All"
echo "=============================================="
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

PASSED=0
FAILED=0

# Check Pinocchio programs
echo -e "${YELLOW}Checking Pinocchio programs (cargo check)...${NC}"
echo "----------------------------------------------"
echo "Note: Full deployment requires 'cargo build-sbf'"

cd "$ROOT_DIR"
if cargo check --workspace --lib 2>&1; then
    echo -e "${GREEN}✓ Pinocchio programs checked successfully${NC}"
    ((PASSED++))
else
    echo -e "${RED}✗ Pinocchio check failed${NC}"
    ((FAILED++))
fi

echo ""

# Build Anchor programs
echo -e "${YELLOW}Building Anchor programs...${NC}"
echo "----------------------------------------------"

for vuln_dir in "$ROOT_DIR"/vulnerabilities/*/anchor; do
    if [ -d "$vuln_dir" ]; then
        vuln_name=$(basename "$(dirname "$vuln_dir")")
        echo ""
        echo "Building: $vuln_name (Anchor)"
        
        cd "$vuln_dir"
        if [ -f "Anchor.toml" ]; then
            if anchor build 2>&1 | tail -5; then
                echo -e "${GREEN}✓ $vuln_name (Anchor) built${NC}"
                ((PASSED++))
            else
                echo -e "${RED}✗ $vuln_name (Anchor) build failed${NC}"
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
echo "  Build Summary"
echo "=============================================="
echo -e "${GREEN}Succeeded: $PASSED${NC}"
echo -e "${RED}Failed: $FAILED${NC}"

if [ $FAILED -gt 0 ]; then
    exit 1
fi

echo ""
echo -e "${GREEN}All programs built successfully!${NC}"
