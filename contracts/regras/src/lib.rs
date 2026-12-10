#![no_std]
//! Alíquotas da CBS e do IBS, por ano e por categoria de bem ou serviço.
//!
//! Cada versão do contrato acrescenta as alíquotas de um ano à tabela: a virada é uma atualização
//! no lugar (`upgrade`) que o fisco faz antes de 1º de janeiro. O endereço não muda, o ano novo
//! entra e os anteriores continuam. Quem consulta informa o ano da nota fiscal: uma nota de
//! dezembro cobrada em janeiro usa as alíquotas do ano em que foi emitida. Ano que a tabela não
//! tem é recusado (`AnoSemAliquota`).
//!
//! Valores em partes por milhão (ppm): 0,9% = 9.000 ppm.
//! - 2026 (as duas versões): CBS 0,9% e IBS 0,1% (alíquota estadual), fixadas na LC 214/2025
//!   (arts. 343 e 346). Em
//!   2026 o recolhimento é dispensado para quem cumpre as obrigações acessórias e o valor compensa
//!   PIS/Cofins (art. 348): aqui as alíquotas de 2026 servem para simular o regime definitivo.
//! - 2027 (a partir da feature `v2`): IBS de 0,05% estadual e 0,05% municipal (art. 344) e CBS
//!   igual à alíquota da União menos 0,1 ponto (art. 347), que, sem lei federal específica, é a
//!   de referência (art. 14, §3º). A referência é arredondada ao
//!   décimo de ponto (art. 349, §14) e é fixada pelo Senado: 10,5%, aprovada pelo plenário em
//!   9/12/2026, o que dá CBS de 10,4%. (A primeira v2 usava a calculada pelo TCU em 28/10/2026,
//!   11,3468% arredondada para 11,3%, e dava CBS de 11,2%.)
//! - Reduzida em 60% (art. 128): 40% das alíquotas cheias, arredondado para baixo.
//!
//! O IBS vem em duas partes, a estadual e a municipal, porque a NF-e destaca e arredonda cada uma
//! no seu campo.
//! - Zero (Cesta Básica Nacional, art. 125).

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, BytesN, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Erro {
    /// A tabela desta versão não tem alíquotas para o ano pedido.
    AnoSemAliquota = 1,
}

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
    /// IBS dos estados e o dos municípios, separados como na NF-e.
    pub ibs_uf_ppm: u32,
    pub ibs_mun_ppm: u32,
}

/// Ano mais recente da tabela desta versão.
#[cfg(not(feature = "v2"))]
const VIGENCIA: u32 = 2026;
#[cfg(feature = "v2")]
const VIGENCIA: u32 = 2027;

/// Alíquotas cheias (categoria padrão) de cada ano da tabela.
fn cheia(ano: u32) -> Option<Aliquotas> {
    match ano {
        2026 => Some(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),
        #[cfg(feature = "v2")]
        2027 => Some(Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 }),
        _ => None,
    }
}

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

    /// Alíquotas da `categoria` para uma nota emitida em `ano`.
    pub fn aliquotas(_env: Env, categoria: Categoria, ano: u32) -> Result<Aliquotas, Erro> {
        let cheia = cheia(ano).ok_or(Erro::AnoSemAliquota)?;
        Ok(match categoria {
            Categoria::Padrao => cheia,
            Categoria::Reduzida60 => Aliquotas {
                cbs_ppm: cheia.cbs_ppm * 40 / 100,
                ibs_uf_ppm: cheia.ibs_uf_ppm * 40 / 100,
                ibs_mun_ppm: cheia.ibs_mun_ppm * 40 / 100,
            },
            Categoria::Zero => Aliquotas { cbs_ppm: 0, ibs_uf_ppm: 0, ibs_mun_ppm: 0 },
        })
    }

    /// Renova o prazo de vida das regras (a instância e o código). Qualquer um pode chamar; o
    /// fisco roda isso num job periódico (scripts/renovar.sh).
    pub fn renovar(env: Env) {
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    /// Ano mais recente da tabela desta versão.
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
