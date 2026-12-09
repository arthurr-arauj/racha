#![cfg(test)]
extern crate std;

use crate::{Apuracao, ApuracaoClient, Chave, Compensado, CreditoApropriado, Erro, Tributos};
use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};
use soroban_sdk::testutils::{Address as _, Events as _, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::{Address, Env, Event as _, IntoVal};

fn apuracao(env: &Env) -> (ApuracaoClient<'_>, Address) {
    let fisco = Address::generate(env);
    let id = env.register(Apuracao, (&fisco,));
    (ApuracaoClient::new(env, &id), fisco)
}

fn t(cbs: i128, ibs: i128) -> Tributos {
    Tributos { cbs, ibs }
}

#[test]
fn so_o_fisco_autoriza_psp() {
    let env = Env::default();
    let (ap, fisco) = apuracao(&env);
    let psp = Address::generate(&env);
    // O próprio PSP não se autoriza.
    env.mock_auths(&[MockAuth {
        address: &psp,
        invoke: &MockAuthInvoke { contract: &ap.address, fn_name: "autorizar_psp", args: (&psp,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(ap.try_autorizar_psp(&psp).is_err());
    assert!(!ap.e_psp(&psp));
    env.mock_auths(&[MockAuth {
        address: &fisco,
        invoke: &MockAuthInvoke { contract: &ap.address, fn_name: "autorizar_psp", args: (&psp,).into_val(&env), sub_invokes: &[] },
    }]);
    ap.autorizar_psp(&psp);
    assert!(ap.e_psp(&psp));
}

#[test]
fn autorizar_psp_e_idempotente() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let psp = Address::generate(&env);
    ap.autorizar_psp(&psp);
    ap.autorizar_psp(&psp);
    assert!(ap.e_psp(&psp));
}

#[test]
fn psp_nao_autorizado_nao_extingue() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    assert_eq!(ap.try_extinguir(&psp, &forn, &comp, &10, &1), Err(Ok(Erro::PspNaoAutorizado)));
    assert_eq!(ap.creditos(&comp), t(0, 0));
}

#[test]
fn so_o_proprio_psp_assina_a_extincao() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp, outro) =
        (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    // Alguém que não é o PSP tenta lançar crédito em nome dele.
    env.mock_auths(&[MockAuth {
        address: &outro,
        invoke: &MockAuthInvoke {
            contract: &ap.address,
            fn_name: "extinguir",
            args: (&psp, &forn, &comp, 10_i128, 1_i128).into_val(&env),
            sub_invokes: &[],
        },
    }]);
    assert!(ap.try_extinguir(&psp, &forn, &comp, &10, &1).is_err());
    assert_eq!(ap.creditos(&comp), t(0, 0));
}

#[test]
fn extinguir_compensa_pelo_menor_e_credita_o_comprador_inteiro() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, origem, forn, comp) =
        (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    // O fornecedor comprou antes e ficou com 50 de crédito de CBS e 3 de IBS.
    assert_eq!(ap.extinguir(&psp, &origem, &forn, &50, &3), t(0, 0));
    assert_eq!(ap.creditos(&forn), t(50, 3));
    // Agora ele vende com 90 de CBS e 10 de IBS: o crédito abate o que dá, e o comprador
    // fica com o imposto inteiro da nota como crédito (o débito foi todo extinto).
    assert_eq!(ap.extinguir(&psp, &forn, &comp, &90, &10), t(50, 3));
    assert_eq!(ap.creditos(&forn), t(0, 0));
    assert_eq!(ap.creditos(&comp), t(90, 10));
}

#[test]
fn fisco_revoga_psp() {
    let env = Env::default();
    let (ap, fisco) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    env.mock_all_auths();
    ap.autorizar_psp(&psp);
    ap.extinguir(&psp, &forn, &comp, &10, &1);
    // O próprio PSP não se revoga e ninguém além do fisco o revoga.
    env.mock_auths(&[MockAuth {
        address: &psp,
        invoke: &MockAuthInvoke { contract: &ap.address, fn_name: "revogar_psp", args: (&psp,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(ap.try_revogar_psp(&psp).is_err());
    assert!(ap.e_psp(&psp));
    env.mock_auths(&[MockAuth {
        address: &fisco,
        invoke: &MockAuthInvoke { contract: &ap.address, fn_name: "revogar_psp", args: (&psp,).into_val(&env), sub_invokes: &[] },
    }]);
    ap.revogar_psp(&psp);
    assert!(!ap.e_psp(&psp));
    env.mock_all_auths();
    assert_eq!(ap.try_extinguir(&psp, &forn, &comp, &10, &1), Err(Ok(Erro::PspNaoAutorizado)));
    assert_eq!(ap.creditos(&comp), t(10, 1));
}

#[test]
fn troca_de_admin_exige_o_atual_e_o_novo() {
    let env = Env::default();
    let (ap, fisco) = apuracao(&env);
    let novo = Address::generate(&env);
    env.mock_auths(&[MockAuth {
        address: &novo,
        invoke: &MockAuthInvoke { contract: &ap.address, fn_name: "trocar_admin", args: (&novo,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(ap.try_trocar_admin(&novo).is_err());
    assert_eq!(ap.admin(), fisco);
    // Só o atual assinando também não basta: o novo prova que controla a conta.
    env.mock_auths(&[MockAuth {
        address: &fisco,
        invoke: &MockAuthInvoke { contract: &ap.address, fn_name: "trocar_admin", args: (&novo,).into_val(&env), sub_invokes: &[] },
    }]);
    assert!(ap.try_trocar_admin(&novo).is_err());
    assert_eq!(ap.admin(), fisco);
    env.mock_all_auths();
    ap.trocar_admin(&novo);
    assert_eq!(ap.admin(), novo);
}

#[test]
fn sem_compensacao_nao_grava_o_fornecedor() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    ap.extinguir(&psp, &forn, &comp, &10, &1);
    // O fornecedor não tinha crédito: nenhuma entrada zerada dele fica na rede (custa aluguel).
    let tem = env.as_contract(&ap.address, || env.storage().persistent().has(&Chave::Creditos(forn.clone())));
    assert!(!tem);
    assert_eq!(ap.creditos(&forn), t(0, 0));
}

#[test]
fn credito_de_cbs_nao_abate_ibs() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, origem, forn, comp) =
        (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    ap.extinguir(&psp, &origem, &forn, &100, &0);
    assert_eq!(ap.extinguir(&psp, &forn, &comp, &10, &10), t(10, 0));
    assert_eq!(ap.creditos(&forn), t(90, 0));
}

#[test]
fn valores_negativos_e_mesma_empresa_recusados() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    assert_eq!(ap.try_extinguir(&psp, &forn, &comp, &-1, &0), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(ap.try_extinguir(&psp, &forn, &comp, &0, &-1), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(ap.try_extinguir(&psp, &forn, &forn, &1, &1), Err(Ok(Erro::MesmaEmpresa)));
    assert_eq!(ap.creditos(&forn), t(0, 0));
}

#[test]
fn imposto_zero_nao_grava_credito() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    // Nota da Cesta Básica (alíquota zero): nada a creditar ao comprador.
    assert_eq!(ap.extinguir(&psp, &forn, &comp, &0, &0), t(0, 0));
    let tem = env.as_contract(&ap.address, || env.storage().persistent().has(&Chave::Creditos(comp.clone())));
    assert!(!tem);
    assert_eq!(ap.creditos(&comp), t(0, 0));
}

#[test]
fn credito_esgotado_continua_gravado() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, origem, forn, comp) =
        (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    ap.extinguir(&psp, &origem, &forn, &10, &1);
    // A venda seguinte consome todo o crédito do fornecedor. A entrada dele fica, zerada: apagá-la
    // não devolveria aluguel, e a próxima compra dele pagaria a criação de novo.
    assert_eq!(ap.extinguir(&psp, &forn, &comp, &90, &10), t(10, 1));
    let tem = env.as_contract(&ap.address, || env.storage().persistent().has(&Chave::Creditos(forn.clone())));
    assert!(tem);
    assert_eq!(ap.creditos(&forn), t(0, 0));
    assert_eq!(ap.creditos(&comp), t(90, 10));
}

#[test]
fn extinguir_renova_a_autorizacao_do_psp() {
    let env = Env::default();
    // As entradas nascem com 1.100.000 ledgers de vida, acima dos 60 dias que o contrato renova.
    env.ledger().with_mut(|l| l.min_persistent_entry_ttl = 1_100_000);
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    // 600.000 ledgers depois, sobram 500.000: abaixo do limite de renovação (30 dias).
    env.ledger().with_mut(|l| l.sequence_number += 600_000);
    ap.extinguir(&psp, &forn, &comp, &10, &1);
    let ttl = env.as_contract(&ap.address, || env.storage().persistent().get_ttl(&Chave::Psp(psp.clone())));
    assert!(ttl >= 1_000_000, "autorização do PSP: {ttl}");
}

#[test]
fn compensacao_de_cada_tributo_limitada_ao_da_nota() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, origem, forn, comp) =
        (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    // O fornecedor tem crédito de sobra nos dois tributos: 100 de CBS e 20 de IBS.
    ap.extinguir(&psp, &origem, &forn, &100, &20);
    // A nota tem 90 de CBS e 10 de IBS: cada tributo compensa até o próprio valor na nota.
    assert_eq!(ap.extinguir(&psp, &forn, &comp, &90, &10), t(90, 10));
    assert_eq!(ap.creditos(&forn), t(10, 10));
}

#[test]
fn nota_so_com_cbs_ou_so_com_ibs_gera_credito() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp, outro) = (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    // Itens de R$ 1,00 em 2026: CBS de um centavo e IBS de 0,1 centavo, que a NF-e arredonda a zero.
    ap.extinguir(&psp, &forn, &comp, &100_000, &0);
    assert_eq!(ap.creditos(&comp), t(100_000, 0));
    // E o contrário, só IBS.
    ap.extinguir(&psp, &forn, &outro, &0, &100_000);
    assert_eq!(ap.creditos(&outro), t(0, 100_000));
}

#[test]
fn renovar_estende_a_apuracao_e_a_extincao_nao() {
    let env = Env::default();
    env.ledger().with_mut(|l| l.min_persistent_entry_ttl = 1_100_000);
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, forn, comp) = (Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    let ttl = || env.as_contract(&ap.address, || env.storage().instance().get_ttl());
    // Com 600.000 ledgers de vida, acima do limite de renovação (30 dias), o renovar não mexe.
    env.ledger().with_mut(|l| l.sequence_number += 500_000);
    let antes = ttl();
    ap.renovar();
    assert_eq!(ttl(), antes);
    // Com 500.000, abaixo do limite.
    env.ledger().with_mut(|l| l.sequence_number += 100_000);
    let antes = ttl();
    // A liquidação de uma nota não paga a renovação da apuração; o fisco renova num job.
    ap.extinguir(&psp, &forn, &comp, &10, &1);
    assert_eq!(ttl(), antes);
    ap.renovar();
    assert!(ttl() >= 1_000_000, "instância: {}", ttl());
}

#[test]
fn eventos_da_compensacao_e_do_credito() {
    let env = Env::default();
    env.mock_all_auths();
    let (ap, _) = apuracao(&env);
    let (psp, origem, forn, comp) =
        (Address::generate(&env), Address::generate(&env), Address::generate(&env), Address::generate(&env));
    ap.autorizar_psp(&psp);
    ap.extinguir(&psp, &origem, &forn, &50, &3);
    ap.extinguir(&psp, &forn, &comp, &90, &10);
    // A extinção publica o que o crédito do fornecedor compensou e o crédito novo do comprador.
    let esperado = std::vec![
        Compensado { fornecedor: forn.clone(), cbs: 50, ibs: 3 }.to_xdr(&env, &ap.address),
        CreditoApropriado { empresa: comp.clone(), cbs: 90, ibs: 10 }.to_xdr(&env, &ap.address),
    ];
    assert_eq!(env.events().all().filter_by_contract(&ap.address), esperado);
}
