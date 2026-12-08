#![no_std]
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct Regras;

#[contractimpl]
impl Regras {
    pub fn vigencia(_env: Env) -> u32 {
        0
    }
}
