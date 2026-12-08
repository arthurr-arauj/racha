#![no_std]
use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct Apuracao;

#[contractimpl]
impl Apuracao {
    pub fn versao(_env: Env) -> u32 {
        0
    }
}
