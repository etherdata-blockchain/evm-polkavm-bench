//! Contracts module - bytecode loading and ABI encoding utilities

use alloy_primitives::{Bytes, U256};
use alloy_sol_types::{sol, SolCall};
use anyhow::{anyhow, Result};
use std::path::Path;

/// Test contract types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarpContract {
    Arithmetic,
    Storage,
    Loop,
    Keccak256,
}

impl WarpContract {
    /// Get the filename for this contract
    pub fn filename(&self) -> &'static str {
        match self {
            WarpContract::Arithmetic => "arithmetic",
            WarpContract::Storage => "storage",
            WarpContract::Loop => "loop",
            WarpContract::Keccak256 => "keccak256",
        }
    }
}

// Define Solidity interfaces for ABI encoding
sol! {
    interface IArithmetic {
        function compute(uint256 a, uint256 b) external pure returns (uint256);
        function computeMany(uint256 iterations) external pure returns (uint256);
    }

    interface IStorage {
        function writeSequential(uint256 count) external;
        function readSequential(uint256 count) external view returns (uint256);
        function writeRead(uint256 iterations) external;
    }

    interface ILoop {
        function simpleLoop(uint256 n) external pure returns (uint256);
        function nestedLoop(uint256 n) external pure returns (uint256);
        function whileLoop(uint256 n) external pure returns (uint256);
    }

    interface IKeccak256 {
        function hashOnce(bytes memory data) external pure returns (bytes32);
        function hashMany(uint256 iterations) external pure returns (bytes32);
        function hashVariableSize(uint256 dataSize) external pure returns (bytes32);
    }
}

/// Load EVM bytecode from file
pub fn load_evm_bytecode(contract: WarpContract) -> Result<Bytes> {
    let path = format!("contracts/bytecode/evm/{}.bin", contract.filename());
    load_hex_bytecode(&path)
}

/// Load PolkaVM bytecode from file
pub fn load_polkavm_bytecode(contract: WarpContract) -> Result<Vec<u8>> {
    let path = format!("contracts/bytecode/polkavm/{}.polkavm", contract.filename());
    load_raw_bytecode(&path)
}

/// Load hex-encoded bytecode from a file
fn load_hex_bytecode(path: &str) -> Result<Bytes> {
    let content = std::fs::read_to_string(path)
        .map_err(|e| anyhow!("Failed to read {}: {}", path, e))?;
    
    let hex_str = content.trim().trim_start_matches("0x");
    let bytes = hex::decode(hex_str)
        .map_err(|e| anyhow!("Failed to decode hex from {}: {}", path, e))?;
    
    Ok(Bytes::from(bytes))
}

/// Load raw bytecode from a file
fn load_raw_bytecode(path: &str) -> Result<Vec<u8>> {
    std::fs::read(path)
        .map_err(|e| anyhow!("Failed to read {}: {}", path, e))
}

/// Check if bytecode files exist
pub fn check_bytecode_exists(contract: WarpContract) -> (bool, bool) {
    let evm_path = format!("contracts/bytecode/evm/{}.bin", contract.filename());
    let polkavm_path = format!("contracts/bytecode/polkavm/{}.polkavm", contract.filename());
    
    (Path::new(&evm_path).exists(), Path::new(&polkavm_path).exists())
}

// ABI encoding helpers for Arithmetic contract
pub mod arithmetic {
    use super::*;

    pub fn encode_compute(a: U256, b: U256) -> Bytes {
        IArithmetic::computeCall { a, b }.abi_encode().into()
    }

    pub fn encode_compute_many(iterations: U256) -> Bytes {
        IArithmetic::computeManyCall { iterations }.abi_encode().into()
    }
}

// ABI encoding helpers for Storage contract
pub mod storage {
    use super::*;

    pub fn encode_write_sequential(count: U256) -> Bytes {
        IStorage::writeSequentialCall { count }.abi_encode().into()
    }

    pub fn encode_read_sequential(count: U256) -> Bytes {
        IStorage::readSequentialCall { count }.abi_encode().into()
    }

    pub fn encode_write_read(iterations: U256) -> Bytes {
        IStorage::writeReadCall { iterations }.abi_encode().into()
    }
}

// ABI encoding helpers for Loop contract
pub mod loop_contract {
    use super::*;

    pub fn encode_simple_loop(n: U256) -> Bytes {
        ILoop::simpleLoopCall { n }.abi_encode().into()
    }

    pub fn encode_nested_loop(n: U256) -> Bytes {
        ILoop::nestedLoopCall { n }.abi_encode().into()
    }

    pub fn encode_while_loop(n: U256) -> Bytes {
        ILoop::whileLoopCall { n }.abi_encode().into()
    }
}

// ABI encoding helpers for Keccak256 contract
pub mod keccak256 {
    use super::*;

    pub fn encode_hash_once(data: &[u8]) -> Bytes {
        IKeccak256::hashOnceCall { data: data.to_vec().into() }.abi_encode().into()
    }

    pub fn encode_hash_many(iterations: U256) -> Bytes {
        IKeccak256::hashManyCall { iterations }.abi_encode().into()
    }

    pub fn encode_hash_variable_size(data_size: U256) -> Bytes {
        IKeccak256::hashVariableSizeCall { dataSize: data_size }.abi_encode().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_abi_encoding() {
        let calldata = arithmetic::encode_compute(U256::from(100), U256::from(50));
        // Function selector for compute(uint256,uint256)
        assert!(!calldata.is_empty());
        assert_eq!(calldata.len(), 68); // 4 bytes selector + 2 * 32 bytes args
    }

    #[test]
    fn test_contract_filename() {
        assert_eq!(WarpContract::Arithmetic.filename(), "arithmetic");
        assert_eq!(WarpContract::Storage.filename(), "storage");
        assert_eq!(WarpContract::Loop.filename(), "loop");
        assert_eq!(WarpContract::Keccak256.filename(), "keccak256");
    }
}
