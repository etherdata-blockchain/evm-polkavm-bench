#!/bin/bash
# Compile Solidity contracts to both EVM and PolkaVM bytecode
# Requires: foundry-polkavm (https://paritytech.github.io/foundry-book-polkadot/)
#
# Usage:
#   ./scripts/compile.sh          # compile both EVM and PolkaVM
#   ./scripts/compile.sh evm      # compile EVM only
#   ./scripts/compile.sh polkavm  # compile PolkaVM only

set -e

CONTRACTS_DIR="contracts/src"
EVM_OUTPUT_DIR="contracts/bytecode/evm"
PVM_OUTPUT_DIR="contracts/bytecode/polkavm"
CONTRACTS=(arithmetic storage loop keccak256)

mkdir -p "$EVM_OUTPUT_DIR" "$PVM_OUTPUT_DIR"

# Check forge is available
if ! command -v forge &> /dev/null; then
    echo "Error: forge not found."
    echo "Install foundry-polkavm: https://paritytech.github.io/foundry-book-polkadot/"
    exit 1
fi

# ============================================================
# EVM compilation
# ============================================================
compile_evm() {
    echo "=== Compiling EVM bytecode ==="
    echo "Using: forge (foundry-polkavm)"
    forge build
    for contract in "${CONTRACTS[@]}"; do
        CONTRACT_NAME="$(echo "${contract:0:1}" | tr '[:lower:]' '[:upper:]')${contract:1}"
        JSON_FILE="out/${CONTRACT_NAME}.sol/${CONTRACT_NAME}.json"
        if [ -f "$JSON_FILE" ]; then
            # Extract deployedBytecode from forge output
            python3 -c "
import json, sys
with open('$JSON_FILE') as f:
    data = json.load(f)
bc = data.get('deployedBytecode', {}).get('object', '')
if bc.startswith('0x'):
    bc = bc[2:]
print(bc)
" > "$EVM_OUTPUT_DIR/$contract.bin"
            echo "  Generated $EVM_OUTPUT_DIR/$contract.bin"
        else
            echo "  Warning: $JSON_FILE not found"
        fi
    done
    echo ""
}

# ============================================================
# PolkaVM compilation
# ============================================================
compile_polkavm() {
    echo "=== Compiling PolkaVM bytecode ==="
    echo "Using: forge --resolc-compile (foundry-polkavm)"
    forge build --resolc-compile
    for contract in "${CONTRACTS[@]}"; do
        CONTRACT_NAME="$(echo "${contract:0:1}" | tr '[:lower:]' '[:upper:]')${contract:1}"
        JSON_FILE="out/${CONTRACT_NAME}.sol/${CONTRACT_NAME}.json"
        if [ -f "$JSON_FILE" ]; then
            # Extract deployedBytecode hex and convert to binary
            python3 -c "
import json, sys
with open('$JSON_FILE') as f:
    data = json.load(f)
bc = data.get('deployedBytecode', {}).get('object', '')
if bc.startswith('0x'):
    bc = bc[2:]
sys.stdout.buffer.write(bytes.fromhex(bc))
" > "$PVM_OUTPUT_DIR/$contract.polkavm"
            echo "  Generated $PVM_OUTPUT_DIR/$contract.polkavm"
        else
            echo "  Warning: $JSON_FILE not found"
        fi
    done
    echo ""
}

# ============================================================
# Main
# ============================================================
case "${1:-all}" in
    evm)
        compile_evm
        ;;
    polkavm|pvm)
        compile_polkavm
        ;;
    all|"")
        compile_evm
        compile_polkavm
        ;;
    *)
        echo "Usage: $0 [evm|polkavm|all]"
        exit 1
        ;;
esac

echo "Done! Bytecode files:"
echo "  EVM:     $(ls $EVM_OUTPUT_DIR/*.bin 2>/dev/null | wc -l) files in $EVM_OUTPUT_DIR/"
echo "  PolkaVM: $(ls $PVM_OUTPUT_DIR/*.polkavm 2>/dev/null | wc -l) files in $PVM_OUTPUT_DIR/"
