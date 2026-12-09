#![no_std]
//! Alíquotas da CBS e do IBS vigentes, por categoria de bem ou serviço.
//!
//! Cada versão do contrato traz as alíquotas de um ano. A virada de ano é uma atualização no
//! lugar (`upgrade`), feita pelo fisco: o endereço não muda, e quem chama passa a receber as
//! alíquotas novas. Uma cobrança já emitida guarda as alíquotas de quando foi emitida (no
//! contrato `racha`), então a virada não muda nada do que já foi faturado.
//!
//! Valores em partes por milhão (ppm): 0,9% = 9.000 ppm.
//! - 2026 (esta versão): CBS 0,9% e IBS 0,1%, fixadas na LC 214/2025 (arts. 343 e 346). Em 2026
//!   o recolhimento é dispensado para quem cumpre as obrigações acessórias e o valor compensa
//!   PIS/Cofins (art. 348): aqui as alíquotas de 2026 servem para simular o regime definitivo.
//! - 2027 (feature `v2`): IBS 0,1% (0,05% estadual e 0,05% municipal, art. 344) e CBS igual à
//!   alíquota de referência menos 0,1 ponto (art. 347). A referência é arredondada ao décimo de
//!   ponto (art. 349, §14) e depende de resolução do Senado; usamos a calculada pelo TCU em
//!   28/10/2026 (11,3468%, arredondada para 11,3%), o que dá CBS de 11,2%.
//! - Reduzida em 60% (art. 128): 40% das alíquotas cheias, arredondado para baixo.
//! - Zero (Cesta Básica Nacional, art. 125).

use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env};

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Categoria {
    Padrao,
    Reduzida60,
    Zero,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Aliquotas {
    pub cbs_ppm: u32,
    pub ibs_ppm: u32,
}

#[cfg(not(feature = "v2"))]
const VIGENCIA: u32 = 2026;
#[cfg(not(feature = "v2"))]
const CHEIA: Aliquotas = Aliquotas { cbs_ppm: 9_000, ibs_ppm: 1_000 };

#[cfg(feature = "v2")]
const VIGENCIA: u32 = 2027;
#[cfg(feature = "v2")]
const CHEIA: Aliquotas = Aliquotas { cbs_ppm: 112_000, ibs_ppm: 1_000 };

// Prazo de vida da instância (e do código) na rede: renovado para uns 60 dias quando cai abaixo
// de 30, pelo `renovar` (job periódico do fisco), pela troca de admin e pelo `upgrade`; a
// consulta de alíquota, feita a cada emissão, não renova (não cai em quem emite).
const RENOVAR_ABAIXO_DE: u32 = 518_400;
const RENOVAR_ATE: u32 = 1_036_800;

#[contracttype]
enum Chave {
    Admin,
}

#[contract]
pub struct Regras;

#[contractimpl]
impl Regras {
    /// `admin`: quem pode atualizar as alíquotas (o fisco).
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&Chave::Admin, &admin);
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    pub fn aliquotas(_env: Env, categoria: Categoria) -> Aliquotas {
        match categoria {
            Categoria::Padrao => CHEIA,
            Categoria::Reduzida60 => Aliquotas { cbs_ppm: CHEIA.cbs_ppm * 40 / 100, ibs_ppm: CHEIA.ibs_ppm * 40 / 100 },
            Categoria::Zero => Aliquotas { cbs_ppm: 0, ibs_ppm: 0 },
        }
    }

    /// Renova o prazo de vida das regras (a instância e o código). Qualquer um pode chamar; o
    /// fisco roda isso num job periódico (scripts/renovar.sh).
    pub fn renovar(env: Env) {
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    /// Ano das alíquotas desta versão.
    pub fn vigencia(_env: Env) -> u32 {
        VIGENCIA
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&Chave::Admin).expect("sem admin")
    }

    /// Passa a administração a `novo`. Assinam o fisco atual e o novo (o novo prova que
    /// controla a conta, para a administração não ir parar num endereço errado).
    pub fn trocar_admin(env: Env, novo: Address) {
        Self::admin(env.clone()).require_auth();
        novo.require_auth();
        env.storage().instance().set(&Chave::Admin, &novo);
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    /// Troca o código deste contrato pelo WASM de hash `new_wasm_hash`, já enviado à rede. Só o
    /// fisco. (O nome do parâmetro é o que o `ctg upgrade` passa, sem opção para mudar.)
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        Self::admin(env.clone()).require_auth();
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
        env.deployer().update_current_contract_wasm(new_wasm_hash);
        // O código novo chega com o prazo mínimo da rede: o fisco já paga a renovação aqui, em
        // vez de deixá-la para o primeiro fornecedor que emitir uma cobrança depois da virada.
        env.deployer().extend_ttl_for_code(env.current_contract_address(), RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }
}

mod test;
