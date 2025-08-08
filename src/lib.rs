// lib.rs - Main ERC-20 Token Contract for Stylus
#![cfg_attr(not(feature = "export-abi"), no_main)]
extern crate alloc;

use stylus_sdk::{
    alloy_primitives::{Address, U256},
    prelude::*,
    storage::{StorageAddress, StorageMap, StorageU256, StorageString},
};
use alloy_sol_types::{sol, SolError};

use alloc::{string::String, vec::Vec};

// Event definitions
sol! {
    event Transfer(address indexed from, address indexed to, uint256 value);
    event Approval(address indexed owner, address indexed spender, uint256 value);
}

// Custom errors
sol! {
    error InsufficientBalance();
    error InsufficientAllowance();
    error TransferToZeroAddress();
    error ApproveToZeroAddress();
}

#[storage]
#[entrypoint]
pub struct ERC20 {
    name: StorageString,
    symbol: StorageString,
    decimals: StorageU256,
    total_supply: StorageU256,
    balances: StorageMap<Address, StorageU256>,
    allowances: StorageMap<Address, StorageMap<Address, StorageU256>>,
    owner: StorageAddress,
}

#[public]
impl ERC20 {
    /// Constructor - initializes the token with name, symbol, decimals, and initial supply
    pub fn init(&mut self, name: String, symbol: String, decimals: u8, initial_supply: U256) -> Result<(), Vec<u8>> {
        let deployer = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        
        self.name.set_str(name);
        self.symbol.set_str(symbol);
        self.decimals.set(U256::from(decimals));
        self.total_supply.set(initial_supply);
        self.owner.set(deployer);
        
        // Mint initial supply to deployer
        self.balances.setter(deployer).set(initial_supply);
        
        // Emit Transfer event from zero address to deployer
        // TODO: Add proper event logging
        
        Ok(())
    }

    /// Returns the name of the token
    pub fn name(&self) -> Result<String, Vec<u8>> {
        Ok(self.name.get_string())
    }

    /// Returns the symbol of the token
    pub fn symbol(&self) -> Result<String, Vec<u8>> {
        Ok(self.symbol.get_string())
    }

    /// Returns the number of decimals
    pub fn decimals(&self) -> Result<u8, Vec<u8>> {
        Ok(self.decimals.get().as_limbs()[0] as u8)
    }

    /// Returns the total supply of tokens
    pub fn total_supply(&self) -> Result<U256, Vec<u8>> {
        Ok(self.total_supply.get())
    }

    /// Returns the balance of the specified account
    pub fn balance_of(&self, owner: Address) -> Result<U256, Vec<u8>> {
        Ok(self.balances.get(owner))
    }

    /// Transfers tokens from the caller to the specified address
    pub fn transfer(&mut self, to: Address, amount: U256) -> Result<bool, Vec<u8>> {
        let from = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        self._transfer(from, to, amount)?;
        Ok(true)
    }

    /// Approves the specified address to spend tokens on behalf of the caller
    pub fn approve(&mut self, spender: Address, amount: U256) -> Result<bool, Vec<u8>> {
        let owner = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        
        if spender == Address::ZERO {
            return Err(ApproveToZeroAddress {}.abi_encode());
        }
        
        self.allowances.setter(owner).setter(spender).set(amount);
        
        // TODO: Add proper event logging
        
        Ok(true)
    }

    /// Returns the allowance of spender for owner's tokens
    pub fn allowance(&self, owner: Address, spender: Address) -> Result<U256, Vec<u8>> {
        Ok(self.allowances.get(owner).get(spender))
    }

    /// Transfers tokens from one address to another using allowance
    pub fn transfer_from(&mut self, from: Address, to: Address, amount: U256) -> Result<bool, Vec<u8>> {
        let spender = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        
        // Check allowance
        let current_allowance = self.allowances.get(from).get(spender);
        if current_allowance < amount {
            return Err(InsufficientAllowance {}.abi_encode());
        }
        
        // Update allowance (subtract the amount being transferred)
        self.allowances.setter(from).setter(spender).set(current_allowance - amount);
        
        // Perform the transfer
        self._transfer(from, to, amount)?;
        
        Ok(true)
    }

    /// Increases the allowance of spender
    pub fn increase_allowance(&mut self, spender: Address, added_value: U256) -> Result<bool, Vec<u8>> {
        let owner = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        let current_allowance = self.allowances.get(owner).get(spender);
        self.allowances.setter(owner).setter(spender).set(current_allowance + added_value);
        
        // TODO: Add proper event logging
        
        Ok(true)
    }

    /// Decreases the allowance of spender
    pub fn decrease_allowance(&mut self, spender: Address, subtracted_value: U256) -> Result<bool, Vec<u8>> {
        let owner = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        let current_allowance = self.allowances.get(owner).get(spender);
        
        if current_allowance < subtracted_value {
            return Err(InsufficientAllowance {}.abi_encode());
        }
        
        let new_allowance = current_allowance - subtracted_value;
        self.allowances.setter(owner).setter(spender).set(new_allowance);
        
        // TODO: Add proper event logging
        
        Ok(true)
    }

    /// Mint new tokens (owner only)
    pub fn mint(&mut self, to: Address, amount: U256) -> Result<bool, Vec<u8>> {
        let caller = Address::from([0u8; 20]); // In actual deployment, this would be msg.sender
        let owner = self.owner.get();
        
        // Only owner can mint
        if caller != owner {
            return Err(b"Only owner can mint".to_vec());
        }
        
        if to == Address::ZERO {
            return Err(TransferToZeroAddress {}.abi_encode());
        }
        
        // Update total supply and recipient balance
        let new_total_supply = self.total_supply.get() + amount;
        self.total_supply.set(new_total_supply);
        
        let current_balance = self.balances.get(to);
        self.balances.setter(to).set(current_balance + amount);
        
        // TODO: Add proper event logging
        
        Ok(true)
    }

    /// Internal transfer function
    fn _transfer(&mut self, from: Address, to: Address, amount: U256) -> Result<(), Vec<u8>> {
        if to == Address::ZERO {
            return Err(TransferToZeroAddress {}.abi_encode());
        }
        
        let from_balance = self.balances.get(from);
        if from_balance < amount {
            return Err(InsufficientBalance {}.abi_encode());
        }
        
        // Update balances
        self.balances.setter(from).set(from_balance - amount);
        let to_balance = self.balances.get(to);
        self.balances.setter(to).set(to_balance + amount);
        
        // TODO: Add proper event logging
        
        Ok(())
    }
}