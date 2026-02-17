//! EVM Runner - revm executor wrapper for benchmarking

use alloy_primitives::{Address, Bytes, U256};
use anyhow::{anyhow, Result};
use revm::{
    primitives::{AccountInfo, Bytecode, ExecutionResult, Output, TransactTo, TxEnv},
    Evm, InMemoryDB,
};

/// Contract address used for deployment
pub const CONTRACT_ADDRESS: Address = Address::new([0x42; 20]);

/// Caller address used for transactions
pub const CALLER_ADDRESS: Address = Address::new([0x01; 20]);

/// Gas limit for transactions (300M to support large iteration counts)
pub const GAS_LIMIT: u64 = 300_000_000;

/// EVM executor wrapper for benchmarking
pub struct RevmExecutor {
    db: InMemoryDB,
}

impl RevmExecutor {
    /// Create a new executor with empty state
    pub fn new() -> Self {
        let mut db = InMemoryDB::default();
        
        // Set up caller account with balance
        db.insert_account_info(
            CALLER_ADDRESS,
            AccountInfo {
                balance: U256::from(1_000_000_000_000_000_000u128), // 1 ETH
                nonce: 0,
                code_hash: Default::default(),
                code: None,
            },
        );
        
        Self { db }
    }

    /// Deploy bytecode to the contract address
    pub fn deploy(&mut self, bytecode: Bytes) -> Result<()> {
        let code = Bytecode::new_raw(bytecode);
        
        self.db.insert_account_info(
            CONTRACT_ADDRESS,
            AccountInfo {
                balance: U256::ZERO,
                nonce: 1,
                code_hash: code.hash_slow(),
                code: Some(code),
            },
        );
        
        Ok(())
    }

    /// Execute a contract call with given calldata
    pub fn call(&mut self, calldata: Bytes) -> Result<(u64, Bytes)> {
        let tx = TxEnv {
            caller: CALLER_ADDRESS,
            gas_limit: GAS_LIMIT,
            gas_price: U256::from(1),
            transact_to: TransactTo::Call(CONTRACT_ADDRESS),
            value: U256::ZERO,
            data: calldata,
            nonce: None,
            chain_id: Some(1),
            access_list: vec![],
            gas_priority_fee: None,
            blob_hashes: vec![],
            max_fee_per_blob_gas: None,
            authorization_list: None,
        };

        let mut evm = Evm::builder()
            .with_db(&mut self.db)
            .with_tx_env(tx)
            .build();

        let result = evm.transact_commit()?;
        
        match result {
            ExecutionResult::Success { gas_used, output, .. } => {
                let data = match output {
                    Output::Call(data) => data,
                    Output::Create(data, _) => data,
                };
                Ok((gas_used, data))
            }
            ExecutionResult::Revert { gas_used, output } => {
                Err(anyhow!("Execution reverted: gas_used={}, output={:?}", gas_used, output))
            }
            ExecutionResult::Halt { reason, gas_used } => {
                Err(anyhow!("Execution halted: {:?}, gas_used={}", reason, gas_used))
            }
        }
    }

    /// Reset storage state (useful between benchmark iterations)
    pub fn reset_storage(&mut self) {
        // Clear storage for contract address
        if let Some(account) = self.db.accounts.get_mut(&CONTRACT_ADDRESS) {
            account.storage.clear();
        }
    }
}

impl Default for RevmExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::{self, WarpContract};

    #[test]
    fn test_executor_creation() {
        let executor = RevmExecutor::new();
        assert!(executor.db.accounts.contains_key(&CALLER_ADDRESS));
    }

    #[test]
    fn test_call_arithmetic_compute() {
        let mut executor = RevmExecutor::new();
        let bytecode = contracts::load_evm_bytecode(WarpContract::Arithmetic).unwrap();
        executor.deploy(bytecode).unwrap();

        let calldata = contracts::arithmetic::encode_compute(
            U256::from(12345u64),
            U256::from(6789u64),
        );

        let result = executor.call(calldata);
        eprintln!("Result: {:?}", result);
        assert!(result.is_ok(), "Call failed: {:?}", result.err());

        let (gas_used, output) = result.unwrap();
        eprintln!("Gas used: {}, Output: {:?}", gas_used, output);
        assert!(!output.is_empty(), "Output should not be empty");
    }

    #[test]
    fn test_call_arithmetic_compute_many() {
        let mut executor = RevmExecutor::new();
        let bytecode = contracts::load_evm_bytecode(WarpContract::Arithmetic).unwrap();
        executor.deploy(bytecode).unwrap();

        let calldata =
            contracts::arithmetic::encode_compute_many(U256::from(100u64));

        let result = executor.call(calldata);
        eprintln!("Result: {:?}", result);
        assert!(result.is_ok(), "Call failed: {:?}", result.err());
    }

    #[test]
    fn test_call_loop_simple() {
        let mut executor = RevmExecutor::new();
        let bytecode = contracts::load_evm_bytecode(WarpContract::Loop).unwrap();
        executor.deploy(bytecode).unwrap();

        let calldata =
            contracts::loop_contract::encode_simple_loop(U256::from(100u64));

        let result = executor.call(calldata);
        eprintln!("Result: {:?}", result);
        assert!(result.is_ok(), "Call failed: {:?}", result.err());
    }

    #[test]
    fn test_call_storage_write() {
        let mut executor = RevmExecutor::new();
        let bytecode = contracts::load_evm_bytecode(WarpContract::Storage).unwrap();
        executor.deploy(bytecode).unwrap();

        let calldata =
            contracts::storage::encode_write_sequential(U256::from(5u64));

        let result = executor.call(calldata);
        eprintln!("Result: {:?}", result);
        assert!(result.is_ok(), "Call failed: {:?}", result.err());
    }

    #[test]
    fn test_call_keccak_hash_many() {
        let mut executor = RevmExecutor::new();
        let bytecode = contracts::load_evm_bytecode(WarpContract::Keccak256).unwrap();
        executor.deploy(bytecode).unwrap();

        let calldata = contracts::keccak256::encode_hash_many(U256::from(10u64));

        let result = executor.call(calldata);
        eprintln!("Result: {:?}", result);
        assert!(result.is_ok(), "Call failed: {:?}", result.err());

        let (gas_used, output) = result.unwrap();
        eprintln!("Gas used: {}, Output: {:?}", gas_used, output);
        assert_eq!(output.len(), 32, "Keccak256 output should be 32 bytes");
    }

    #[test]
    fn test_call_keccak_hash_variable_size() {
        let mut executor = RevmExecutor::new();
        let bytecode = contracts::load_evm_bytecode(WarpContract::Keccak256).unwrap();
        executor.deploy(bytecode).unwrap();

        // Test with 64 bytes of data
        let calldata = contracts::keccak256::encode_hash_variable_size(U256::from(64u64));

        let result = executor.call(calldata);
        eprintln!("Result: {:?}", result);
        assert!(result.is_ok(), "Call failed: {:?}", result.err());

        let (gas_used, output) = result.unwrap();
        eprintln!("Gas used: {}, Output: {:?}", gas_used, output);
        assert_eq!(output.len(), 32, "Keccak256 output should be 32 bytes");
    }
}
