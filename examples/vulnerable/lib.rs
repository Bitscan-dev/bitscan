// Example vulnerable-ish contract for Bitscan demos
use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    // Missing require_auth on the caller
    pub fn withdraw(env: Env, caller: Address, to: Address, amount: i128) {
        // token.transfer(...) would go here
        let _ = (env, caller, to, amount);
    }
}
