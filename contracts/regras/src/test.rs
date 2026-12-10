#![cfg(test)]
extern crate std;

use crate::{Aliquotas, Categoria, Erro, Regras, RegrasClient};
use soroban_sdk::testutils::storage::Instance as _;
use soroban_sdk::testutils::{Address as _, Deployer as _, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{Address, Env, IntoVal};

// As duas versões compiladas (scripts/build-versions.sh): a de 2026 e a de 2027.
mod v1 {
    soroban_sdk::contractimport!(file = "../../target/versions/v1/regras.wasm");
}
mod v2 {
    soroban_sdk::contractimport!(file = "../../target/versions/v2/regras.wasm");
}

fn nativo(env: &Env) -> (RegrasClient<'_>, Address) {
    let fisco = Address::generate(env);
    let id = env.register(Regras, (&fisco,));
    (RegrasClient::new(env, &id), fisco)
}

#[cfg(not(feature = "v2"))]
#[test]
fn aliquotas_de_2026_na_v1() {
    let env = Env::default();
    let (regras, _) = nativo(&env);
    assert_eq!(regras.vigencia(), 2026);
    assert_eq!(regras.aliquotas(&Categoria::Padrao, &2026), Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 });
    assert_eq!(regras.aliquotas(&Categoria::Reduzida60, &2026), Aliquotas { cbs_ppm: 3_600, ibs_uf_ppm: 400, ibs_mun_ppm: 0 });
    assert_eq!(regras.aliquotas(&Categoria::Zero, &2026), Aliquotas { cbs_ppm: 0, ibs_uf_ppm: 0, ibs_mun_ppm: 0 });
    // A tabela da v1 só tem 2026.
    assert_eq!(regras.try_aliquotas(&Categoria::Padrao, &2027), Err(Ok(Erro::AnoSemAliquota)));
    assert_eq!(regras.try_aliquotas(&Categoria::Padrao, &2025), Err(Ok(Erro::AnoSemAliquota)));
}

#[cfg(feature = "v2")]
#[test]
fn aliquotas_de_2027_na_v2() {
    let env = Env::default();
    let (regras, _) = nativo(&env);
    assert_eq!(regras.vigencia(), 2027);
    assert_eq!(regras.aliquotas(&Categoria::Padrao, &2027), Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 });
    assert_eq!(regras.aliquotas(&Categoria::Reduzida60, &2027), Aliquotas { cbs_ppm: 41_600, ibs_uf_ppm: 200, ibs_mun_ppm: 200 });
    assert_eq!(regras.aliquotas(&Categoria::Zero, &2027), Aliquotas { cbs_ppm: 0, ibs_uf_ppm: 0, ibs_mun_ppm: 0 });
    // O ano anterior continua na tabela, para as notas emitidas nele.
    assert_eq!(regras.aliquotas(&Categoria::Padrao, &2026), Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 });
    assert_eq!(regras.try_aliquotas(&Categoria::Padrao, &2028), Err(Ok(Erro::AnoSemAliquota)));
}

// O renovar e o upgrade também no código nativo (o deste commit, sem passar pelo WASM compilado),
// nas duas versões: um defeito neles aparece no `cargo test` e no `cargo mutants` sem recompilar.
#[test]
fn renovar_e_upgrade_no_codigo_nativo() {
    let env = Env::default();
    env.ledger().with_mut(|l| l.min_persistent_entry_ttl = 1_100_000);
    env.mock_all_auths();
    let (regras, _) = nativo(&env);
    let ttl = || env.as_contract(&regras.address, || env.storage().instance().get_ttl());
    // Com 600.000 ledgers de vida, acima do limite (30 dias), o renovar não mexe.
    env.ledger().with_mut(|l| l.sequence_number += 500_000);
    let antes = ttl();
    regras.renovar();
    assert_eq!(ttl(), antes);
    // Com 500.000, abaixo do limite, ele leva a instância a 60 dias.
    env.ledger().with_mut(|l| l.sequence_number += 100_000);
    regras.renovar();
    assert!(ttl() >= 1_000_000, "instância: {}", ttl());
    // O upgrade troca o código: depois dele, as regras respondem com a tabela da outra versão.
    let (outra, vigencia) = if cfg!(feature = "v2") { (v1::WASM, 2026) } else { (v2::WASM, 2027) };
    let nova = env.deployer().upload_contract_wasm(outra);
    regras.upgrade(&nova);
    assert_eq!(regras.vigencia(), vigencia);
}

#[test]
fn so_o_fisco_atualiza() {
    let env = Env::default();
    let fisco = Address::generate(&env);
    let id = env.register(v1::WASM, (&fisco,));
    let regras = v1::Client::new(&env, &id);
    let nova = env.deployer().upload_contract_wasm(v2::WASM);
    let estranho = Address::generate(&env);
    env.mock_auths(&[MockAuth {
        address: &estranho,
        invoke: &MockAuthInvoke { contract: &id, fn_name: "upgrade", args: (&nova,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(regras.try_upgrade(&nova).is_err());
    assert_eq!(regras.vigencia(), 2026);
    // Com a assinatura do fisco, a mesma chamada passa: a recusa acima era só pela assinatura.
    env.mock_auths(&[MockAuth {
        address: &fisco,
        invoke: &MockAuthInvoke { contract: &id, fn_name: "upgrade", args: (&nova,).into_val(&env), sub_invokes: &[] },
    }]);
    regras.upgrade(&nova);
    assert_eq!(regras.vigencia(), 2027);
}

#[test]
fn upgrade_no_lugar_vira_2027_e_mantem_o_admin() {
    let env = Env::default();
    env.mock_all_auths();
    let fisco = Address::generate(&env);
    let id = env.register(v1::WASM, (&fisco,));
    let antes = v1::Client::new(&env, &id);
    assert_eq!(antes.vigencia(), 2026);
    antes.upgrade(&env.deployer().upload_contract_wasm(v2::WASM));
    let depois = v2::Client::new(&env, &id);
    assert_eq!(depois.vigencia(), 2027);
    assert_eq!(depois.admin(), fisco);
    assert_eq!(depois.aliquotas(&v2::Categoria::Padrao, &2027), v2::Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 });
    // A virada acrescenta o ano novo: as notas de 2026 continuam com as alíquotas de 2026.
    assert_eq!(depois.aliquotas(&v2::Categoria::Padrao, &2026), v2::Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 });
}

#[test]
fn upgrade_ja_renova_o_codigo_novo() {
    let env = Env::default();
    env.mock_all_auths();
    let fisco = Address::generate(&env);
    let id = env.register(v1::WASM, (&fisco,));
    let regras = v1::Client::new(&env, &id);
    regras.upgrade(&env.deployer().upload_contract_wasm(v2::WASM));
    // O código novo nasce com o prazo mínimo; quem paga a renovação para 60 dias é o fisco, na
    // própria atualização, e não o primeiro fornecedor que emitir uma cobrança depois dela.
    assert!(env.deployer().get_contract_code_ttl(&id) >= 518_400, "ttl do código: {}", env.deployer().get_contract_code_ttl(&id));
}

#[test]
fn troca_de_admin_exige_o_atual_e_o_novo() {
    let env = Env::default();
    let (regras, fisco) = nativo(&env);
    let novo = Address::generate(&env);
    // Só o novo assinando não basta.
    env.mock_auths(&[MockAuth {
        address: &novo,
        invoke: &MockAuthInvoke { contract: &regras.address, fn_name: "trocar_admin", args: (&novo,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(regras.try_trocar_admin(&novo).is_err());
    assert_eq!(regras.admin(), fisco);
    // Só o atual assinando também não basta.
    env.mock_auths(&[MockAuth {
        address: &fisco,
        invoke: &MockAuthInvoke { contract: &regras.address, fn_name: "trocar_admin", args: (&novo,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(regras.try_trocar_admin(&novo).is_err());
    assert_eq!(regras.admin(), fisco);
    env.mock_all_auths();
    regras.trocar_admin(&novo);
    assert_eq!(regras.admin(), novo);
}

#[test]
fn renovar_estende_as_regras_e_o_codigo_e_a_consulta_nao() {
    let env = Env::default();
    env.ledger().with_mut(|l| l.min_persistent_entry_ttl = 1_100_000);
    env.mock_all_auths();
    let fisco = Address::generate(&env);
    let id = env.register(v1::WASM, (&fisco,));
    let regras = v1::Client::new(&env, &id);
    env.ledger().with_mut(|l| l.sequence_number += 600_000);
    let instancia = || env.deployer().get_contract_instance_ttl(&id);
    let antes = instancia();
    // A consulta de alíquota, feita a cada emissão, não paga a renovação do contrato.
    regras.aliquotas(&v1::Categoria::Padrao, &2026);
    assert_eq!(instancia(), antes);
    // O fisco renova a instância e o código (o WASM, que é o que pesa) num job.
    regras.renovar();
    assert!(instancia() >= 1_000_000, "instância: {}", instancia());
    assert!(env.deployer().get_contract_code_ttl(&id) >= 1_000_000, "código: {}", env.deployer().get_contract_code_ttl(&id));
}
