#![no_std]
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct Racha;

#[contractimpl]
impl Racha {
    pub fn versao(_env: Env) -> u32 {
        0
    }
}
