#![cfg(test)]
extern crate std;

use crate::{Categoria, Chave, Cobranca, Erro, Estado, Liquidacao, Racha, RachaClient, Tributos};
use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};
use soroban_sdk::testutils::{Address as _, IssuerFlags, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::token::{StellarAssetClient, TokenClient};
use soroban_sdk::{symbol_short, Address, BytesN, Env, IntoVal};

// Os outros dois contratos entram como na rede: compilados.
mod regras_v1 {
    soroban_sdk::contractimport!(file = "../../target/versions/v1/regras.wasm");
}
mod regras_v2 {
    soroban_sdk::contractimport!(file = "../../target/versions/v2/regras.wasm");
}
mod apuracao {
    soroban_sdk::contractimport!(file = "../../target/wasm32v1-none/release/apuracao.wasm");
}

// Uma apuração defeituosa, para conferir que o roteador não confia às cegas no que ela devolve.
mod apuracao_falsa {
    use crate::Tributos;
    use soroban_sdk::{contract, contractimpl, Address, Env};

    #[contract]
    pub struct ApuracaoFalsa;

    #[contractimpl]
    impl ApuracaoFalsa {
        /// Devolve uma compensação negativa: o fornecedor receberia menos que o valor da nota.
        pub fn extinguir(_env: Env, _psp: Address, _f: Address, _c: Address, cbs: i128, _ibs: i128) -> Tributos {
            Tributos { cbs: -cbs, ibs: 0 }
        }
    }
}

/// 1 TREAL, com as 7 casas do ativo.
const UM: i128 = 10_000_000;
/// R$ 0,01 em stroops: a precisão do imposto destacado na NF-e.
const CENTAVO: i128 = 100_000;
const AGORA: u64 = 1_796_800_000;
const DIA: u64 = 86_400;

struct Ctx<'a> {
    env: Env,
    racha: RachaClient<'a>,
    real: TokenClient<'a>,
    emissor: StellarAssetClient<'a>,
    apuracao: apuracao::Client<'a>,
    regras: regras_v1::Client<'a>,
    ids: (Address, Address, Address),
    rfb: Address,
    cgibs: Address,
}

fn setup() -> Ctx<'static> {
    setup_com_ttl_minimo(None)
}

/// `ttl_minimo`: prazo de vida com que nasce cada entrada persistente (o da rede), para os
/// testes de renovação.
fn setup_com_ttl_minimo(ttl_minimo: Option<u32>) -> Ctx<'static> {
    let env = Env::default();
    if let Some(ttl) = ttl_minimo {
        env.ledger().with_mut(|l| l.min_persistent_entry_ttl = ttl);
    }
    env.mock_all_auths();
    env.ledger().set_timestamp(AGORA);
    // TREAL: ativo clássico com autorização obrigatória (AUTH_REQUIRED) e revogável.
    let sac = env.register_stellar_asset_contract_v2(Address::generate(&env));
    sac.issuer().set_flag(IssuerFlags::RequiredFlag);
    sac.issuer().set_flag(IssuerFlags::RevocableFlag);
    let fisco = Address::generate(&env);
    let regras = env.register(regras_v1::WASM, (&fisco,));
    let apuracao_id = env.register(apuracao::WASM, (&fisco,));
    let (rfb, cgibs) = (Address::generate(&env), Address::generate(&env));
    let racha = env.register(Racha, (&sac.address(), &regras, &apuracao_id, &rfb, &cgibs));
    let emissor = StellarAssetClient::new(&env, &sac.address());
    for quem in [&racha, &rfb, &cgibs] {
        emissor.set_authorized(quem, &true);
    }
    let apuracao = apuracao::Client::new(&env, &apuracao_id);
    apuracao.autorizar_psp(&racha);
    Ctx {
        racha: RachaClient::new(&env, &racha),
        real: TokenClient::new(&env, &sac.address()),
        emissor,
        apuracao,
        regras: regras_v1::Client::new(&env, &regras),
        ids: (sac.address(), regras, apuracao_id),
        rfb,
        cgibs,
        env,
    }
}

impl<'a> Ctx<'a> {
    /// Empresa autorizada pelo emissor, com `saldo` em TREAL.
    fn empresa(&self, saldo: i128) -> Address {
        let e = Address::generate(&self.env);
        self.emissor.set_authorized(&e, &true);
        if saldo > 0 {
            self.emissor.mint(&e, &saldo);
        }
        e
    }
    fn nfe(&self, n: u8) -> BytesN<32> {
        BytesN::from_array(&self.env, &[n; 32])
    }
    /// CBS e IBS que a NF-e destaca para `valor` na categoria, com as alíquotas vigentes.
    fn imposto(&self, valor: i128, cat: Categoria) -> (i128, i128) {
        let cat = match cat {
            Categoria::Padrao => regras_v1::Categoria::Padrao,
            Categoria::Reduzida60 => regras_v1::Categoria::Reduzida60,
            Categoria::Zero => regras_v1::Categoria::Zero,
        };
        let a = self.regras.aliquotas(&cat);
        (valor * a.cbs_ppm as i128 / 1_000_000, valor * a.ibs_ppm as i128 / 1_000_000)
    }
    fn emitir(&self, forn: &Address, comp: &Address, valor: i128, cat: Categoria, n: u8) -> u64 {
        self.emitir_com(forn, comp, &valor, &cat, &self.nfe(n), &(AGORA + 30 * DIA))
    }
    /// Emite com o imposto destacado que a nota teria.
    fn emitir_com(&self, forn: &Address, comp: &Address, valor: &i128, cat: &Categoria, nfe: &BytesN<32>, venc: &u64) -> u64 {
        let (cbs, ibs) = self.imposto(*valor, *cat);
        self.racha.emitir(forn, comp, valor, cat, nfe, venc, &cbs, &ibs)
    }
    fn try_emitir_com(
        &self,
        forn: &Address,
        comp: &Address,
        valor: &i128,
        cat: &Categoria,
        nfe: &BytesN<32>,
        venc: &u64,
    ) -> Result<u64, Erro> {
        let (cbs, ibs) = self.imposto(*valor, *cat);
        match self.racha.try_emitir(forn, comp, valor, cat, nfe, venc, &cbs, &ibs) {
            Ok(Ok(id)) => Ok(id),
            Err(Ok(e)) => Err(e),
            outro => panic!("emitir: resultado inesperado {outro:?}"),
        }
    }
    fn cobranca(&self, id: u64) -> Cobranca {
        self.racha.cobranca(&id).unwrap()
    }
    /// O comprador paga a cobrança `id`, dizendo a quem (o fornecedor) e que nota está pagando.
    fn pagar(&self, id: u64, quantia: i128) -> Estado {
        let c = self.cobranca(id);
        self.racha.pagar(&id, &c.fornecedor, &c.nfe, &quantia)
    }
    fn try_pagar(&self, id: u64, quantia: i128) -> Result<Estado, Erro> {
        let (forn, nfe) = match self.racha.cobranca(&id) {
            Some(c) => (c.fornecedor, c.nfe),
            None => (self.racha.address.clone(), self.nfe(0)),
        };
        match self.racha.try_pagar(&id, &forn, &nfe, &quantia) {
            Ok(Ok(e)) => Ok(e),
            Err(Ok(e)) => Err(e),
            outro => panic!("pagar: resultado inesperado {outro:?}"),
        }
    }
    fn creditos(&self, quem: &Address) -> (i128, i128) {
        let c = self.apuracao.creditos(quem);
        (c.cbs, c.ibs)
    }
}

#[test]
fn emite_com_as_aliquotas_vigentes() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    let c = t.cobranca(id);
    assert_eq!((c.cbs, c.ibs, c.total), (9 * UM, UM, 1010 * UM));
    assert_eq!((c.pago, c.estado, c.vigencia), (0, Estado::Aberta, 2026));
    assert_eq!((c.fornecedor, c.comprador), (forn, comp));
}

#[test]
fn reduzida_e_zero() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let r = t.cobranca(t.emitir(&forn, &comp, 1000 * UM, Categoria::Reduzida60, 1));
    assert_eq!((r.cbs, r.ibs, r.total), (36 * UM / 10, 4 * UM / 10, 1004 * UM));
    let z = t.cobranca(t.emitir(&forn, &comp, 1000 * UM, Categoria::Zero, 2));
    assert_eq!((z.cbs, z.ibs, z.total), (0, 0, 1000 * UM));
}

#[test]
fn valor_minimo_arredonda_para_baixo() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let c = t.cobranca(t.emitir(&forn, &comp, 1, Categoria::Padrao, 1));
    assert_eq!((c.cbs, c.ibs, c.total), (0, 0, 1));
}

#[test]
fn nfe_repetida_recusada() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    t.emitir(&forn, &comp, 10 * UM, Categoria::Padrao, 7);
    let r = t.try_emitir_com(&forn, &comp, &(20 * UM), &Categoria::Padrao, &t.nfe(7), &(AGORA + DIA));
    assert_eq!(r, Err(Erro::NfeRepetida));
}

#[test]
fn outro_fornecedor_nao_bloqueia_a_nota() {
    let t = setup();
    let (forn, comp, golpe) = (t.empresa(0), t.empresa(0), t.empresa(0));
    // Quem conhece a chave da nota emite antes, com outra conta como fornecedor, e cancela.
    let falsa = t.emitir(&golpe, &comp, 1, Categoria::Padrao, 9);
    t.racha.cancelar(&falsa, &golpe);
    // O fornecedor de verdade ainda emite a cobrança da mesma nota.
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 9);
    assert_eq!(t.cobranca(id).fornecedor, forn);
}

#[test]
fn nota_cancelada_pode_ser_cobrada_de_novo() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(2000 * UM));
    let id = t.emitir(&forn, &comp, 500 * UM, Categoria::Padrao, 3);
    t.pagar(id, 200 * UM);
    // O vencimento passa com a cobrança pela metade: o comprador não paga mais.
    t.env.ledger().set_timestamp(AGORA + 30 * DIA + 1);
    assert_eq!(t.try_pagar(id, 305 * UM), Err(Erro::VencimentoPassado));
    // O fornecedor cancela (os 200 voltam ao comprador) e cobra a mesma nota de novo.
    t.racha.cancelar(&id, &forn);
    let nova = t.emitir_com(&forn, &comp, &(500 * UM), &Categoria::Padrao, &t.nfe(3), &(AGORA + 60 * DIA));
    assert_ne!(nova, id);
    t.pagar(nova, 505 * UM);
    t.racha.liquidar(&nova);
    assert_eq!(t.real.balance(&forn), 500 * UM);
    assert_eq!(t.real.balance(&comp), 1495 * UM);
    // Liquidada, a nota não é cobrada de novo.
    let r = t.try_emitir_com(&forn, &comp, &(500 * UM), &Categoria::Padrao, &t.nfe(3), &(AGORA + 60 * DIA));
    assert_eq!(r, Err(Erro::NfeRepetida));
}

#[test]
fn devolucao_recusada_nao_muda_nada() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 300 * UM);
    // O emissor suspende o comprador no TREAL: a devolução não tem para onde ir.
    t.emissor.set_authorized(&comp, &false);
    assert_eq!(t.racha.try_cancelar(&id, &forn), Err(Ok(Erro::TransferenciaRecusada)));
    let c = t.cobranca(id);
    assert_eq!((c.estado, c.pago), (Estado::Parcial, 300 * UM));
    assert_eq!(t.real.balance(&t.racha.address), 300 * UM);
    // Nada ficou pela metade: a nota continua com a cobrança dela.
    let r = t.try_emitir_com(&forn, &comp, &(10 * UM), &Categoria::Padrao, &t.nfe(1), &(AGORA + DIA));
    assert_eq!(r, Err(Erro::NfeRepetida));
    // Autorizado de novo, o cancelamento devolve tudo.
    t.emissor.set_authorized(&comp, &true);
    assert_eq!(t.racha.cancelar(&id, &forn), 300 * UM);
    assert_eq!(t.real.balance(&comp), 1010 * UM);
}

#[test]
fn fornecedor_cancela_quitada_antes_da_liquidacao() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    assert_eq!(t.racha.cancelar(&id, &forn), 1010 * UM);
    assert_eq!(t.real.balance(&comp), 1010 * UM);
    assert_eq!(t.cobranca(id).estado, Estado::Cancelada);
    assert_eq!(t.creditos(&comp), (0, 0));
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::EstadoInvalido)));
}

#[test]
fn prazos_nas_fronteiras() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    let venc = AGORA + 30 * DIA;
    // No segundo do vencimento ainda se paga, e o comprador ainda não cancela.
    t.env.ledger().set_timestamp(venc);
    assert_eq!(t.racha.try_cancelar(&id, &comp), Err(Ok(Erro::AntesDoVencimento)));
    assert_eq!(t.pagar(id, 1010 * UM), Estado::Quitada);
    // Até o último segundo dos 7 dias da quitação o comprador não desfaz; um segundo depois, desfaz.
    t.env.ledger().set_timestamp(venc + 7 * DIA);
    assert_eq!(t.racha.try_cancelar(&id, &comp), Err(Ok(Erro::LiquidacaoNoPrazo)));
    t.env.ledger().set_timestamp(venc + 7 * DIA + 1);
    assert_eq!(t.racha.cancelar(&id, &comp), 1010 * UM);
}

#[test]
fn categoria_zero_liquida_sem_gravar_credito() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1000 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Zero, 1);
    t.pagar(id, 1000 * UM);
    let l = t.racha.liquidar(&id);
    assert_eq!((l.fornecedor, l.rfb, l.cgibs), (1000 * UM, 0, 0));
    assert_eq!(t.real.balance(&forn), 1000 * UM);
    // Sem imposto não há crédito: nenhuma entrada zerada do comprador na apuração (custaria aluguel).
    let chave = (symbol_short!("Creditos"), comp.clone());
    let tem = t.env.as_contract(&t.ids.2, || t.env.storage().persistent().has(&chave));
    assert!(!tem);
}

#[test]
fn pagamento_renova_o_prazo_do_indice_da_nota() {
    // As entradas nascem com 1.100.000 ledgers de vida, acima dos 60 dias que o contrato renova.
    let t = setup_com_ttl_minimo(Some(1_100_000));
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // 600.000 ledgers depois, sobram 500.000: abaixo do limite de renovação (30 dias).
    t.env.ledger().with_mut(|l| l.sequence_number += 600_000);
    t.pagar(id, 100 * UM);
    let ttl = |chave: &Chave| t.env.as_contract(&t.racha.address, || t.env.storage().persistent().get_ttl(chave));
    // O pagamento renova a cobrança e o índice da nota juntos, para um não sumir antes do outro.
    assert!(ttl(&Chave::Cobranca(id)) >= 1_000_000, "cobrança: {}", ttl(&Chave::Cobranca(id)));
    assert!(ttl(&Chave::Nfe(forn.clone(), t.nfe(1))) >= 1_000_000, "índice: {}", ttl(&Chave::Nfe(forn.clone(), t.nfe(1))));
}

#[test]
fn pagar_depois_do_vencimento_recusado() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.env.ledger().set_timestamp(AGORA + 30 * DIA + 1);
    assert_eq!(t.try_pagar(id, 1010 * UM), Err(Erro::VencimentoPassado));
    assert_eq!(t.real.balance(&comp), 1010 * UM);
}

#[test]
fn comprador_nao_desfaz_quitada_liquidavel() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // Quitada na véspera do vencimento.
    t.env.ledger().set_timestamp(AGORA + 29 * DIA);
    t.pagar(id, 1010 * UM);
    // Depois do vencimento, mas dentro dos 7 dias da quitação: o comprador não desfaz.
    t.env.ledger().set_timestamp(AGORA + 31 * DIA);
    assert_eq!(t.racha.try_cancelar(&id, &comp), Err(Ok(Erro::LiquidacaoNoPrazo)));
    t.racha.liquidar(&id);
    assert_eq!(t.real.balance(&forn), 1000 * UM);
}

#[test]
fn emissao_invalida_recusada() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    let emitir = |f: &Address, c: &Address, v: i128, vence: u64| t.try_emitir_com(f, c, &v, &Categoria::Padrao, &t.nfe(1), &vence);
    assert_eq!(emitir(&forn, &comp, 0, venc), Err(Erro::ValorInvalido));
    assert_eq!(emitir(&forn, &comp, -5, venc), Err(Erro::ValorInvalido));
    assert_eq!(emitir(&forn, &forn, UM, venc), Err(Erro::MesmaEmpresa));
    assert_eq!(emitir(&forn, &comp, UM, AGORA), Err(Erro::VencimentoPassado));
    assert_eq!(emitir(&forn, &comp, UM, AGORA + 180 * DIA + 1), Err(Erro::VencimentoDistante));
    assert_eq!(t.racha.cobranca(&1), None);
}

#[test]
fn vencimento_no_teto_aceito() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let id = t.emitir_com(&forn, &comp, &UM, &Categoria::Padrao, &t.nfe(1), &(AGORA + 180 * DIA));
    assert_eq!(t.cobranca(id).vencimento, AGORA + 180 * DIA);
}

#[test]
fn quitada_parada_volta_em_7_dias_mesmo_com_vencimento_longe() {
    let t = setup();
    let forn = Address::generate(&t.env); // nunca autorizado: a liquidação não acontece
    let comp = t.empresa(1010 * UM);
    let id = t.emitir_com(&forn, &comp, &(1000 * UM), &Categoria::Padrao, &t.nfe(1), &(AGORA + 90 * DIA));
    t.pagar(id, 1010 * UM);
    // O dinheiro não fica preso até o vencimento escolhido pelo fornecedor: 7 dias sem liquidação bastam.
    t.env.ledger().set_timestamp(AGORA + 7 * DIA);
    assert_eq!(t.racha.try_cancelar(&id, &comp), Err(Ok(Erro::LiquidacaoNoPrazo)));
    t.env.ledger().set_timestamp(AGORA + 7 * DIA + 1);
    assert_eq!(t.racha.cancelar(&id, &comp), 1010 * UM);
    assert_eq!(t.real.balance(&comp), 1010 * UM);
}

#[test]
fn cancelar_exige_a_assinatura_de_quem_cancela() {
    let t = setup();
    let (forn, comp, estranho) = (t.empresa(0), t.empresa(1010 * UM), t.empresa(0));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 300 * UM);
    // Um estranho tenta cancelar em nome do fornecedor, com a assinatura dele mesmo.
    t.env.mock_auths(&[MockAuth {
        address: &estranho,
        invoke: &MockAuthInvoke { contract: &t.racha.address, fn_name: "cancelar", args: (id, &forn).into_val(&t.env), sub_invokes: &[] },
    }]);
    assert!(t.racha.try_cancelar(&id, &forn).is_err());
    t.env.mock_all_auths();
    let c = t.cobranca(id);
    assert_eq!((c.estado, c.pago), (Estado::Parcial, 300 * UM));
    assert_eq!(t.real.balance(&t.racha.address), 300 * UM);
}

#[test]
fn liquidar_dispensa_assinatura() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    // Ninguém assina: o roteador move o próprio saldo e se apresenta à apuração como PSP.
    t.env.mock_auths(&[]);
    t.racha.liquidar(&id);
    assert_eq!(t.real.balance(&forn), 1000 * UM);
    assert_eq!(t.creditos(&comp), (9 * UM, UM));
}

#[test]
fn pagar_confere_o_fornecedor_e_a_nota() {
    let t = setup();
    let (forn, comp, golpe) = (t.empresa(0), t.empresa(1010 * UM), t.empresa(0));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // O comprador assina o pagamento da nota 1 ao fornecedor: o número de outra cobrança (por
    // exemplo, de um golpista que emitiu contra ele) não passa no lugar dela.
    let r = t.racha.try_pagar(&id, &golpe, &t.nfe(1), &(1010 * UM));
    assert_eq!(r, Err(Ok(Erro::CobrancaDiferente)));
    let r = t.racha.try_pagar(&id, &forn, &t.nfe(2), &(1010 * UM));
    assert_eq!(r, Err(Ok(Erro::CobrancaDiferente)));
    assert_eq!(t.real.balance(&comp), 1010 * UM);
    assert_eq!(t.pagar(id, 1010 * UM), Estado::Quitada);
}

#[test]
fn liquidacao_que_falha_no_meio_desfaz_tudo() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    // O fornecedor e a Receita receberiam primeiro; a transferência ao Comitê Gestor, a última, falha.
    t.emissor.set_authorized(&t.cgibs, &false);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::TransferenciaRecusada)));
    assert_eq!((t.real.balance(&forn), t.real.balance(&t.rfb), t.real.balance(&t.cgibs)), (0, 0, 0));
    assert_eq!(t.real.balance(&t.racha.address), 1010 * UM);
    assert_eq!(t.creditos(&comp), (0, 0));
    assert_eq!(t.cobranca(id).estado, Estado::Quitada);
    t.emissor.set_authorized(&t.cgibs, &true);
    t.racha.liquidar(&id);
    assert_eq!(t.real.balance(&t.cgibs), UM);
}

#[test]
fn roteador_suspenso_congela_sem_mudar_nada() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 300 * UM);
    // O emissor suspende o saldo do próprio roteador: nada entra nem sai.
    t.emissor.set_authorized(&t.racha.address, &false);
    assert_eq!(t.try_pagar(id, 710 * UM), Err(Erro::PagamentoRecusado));
    assert_eq!(t.racha.try_cancelar(&id, &forn), Err(Ok(Erro::TransferenciaRecusada)));
    let c = t.cobranca(id);
    assert_eq!((c.estado, c.pago), (Estado::Parcial, 300 * UM));
    // Liberado, o comprador quita; suspenso de novo, a liquidação espera; liberado, ela passa.
    t.emissor.set_authorized(&t.racha.address, &true);
    t.pagar(id, 710 * UM);
    t.emissor.set_authorized(&t.racha.address, &false);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::TransferenciaRecusada)));
    assert_eq!(t.cobranca(id).estado, Estado::Quitada);
    assert_eq!(t.real.balance(&forn), 0);
    t.emissor.set_authorized(&t.racha.address, &true);
    t.racha.liquidar(&id);
    assert_eq!(t.real.balance(&forn), 1000 * UM);
}

#[test]
fn quantia_enorme_da_acima_do_total() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, UM);
    // A soma passaria do limite do i128: o erro é o de sempre, não uma pane.
    assert_eq!(t.try_pagar(id, i128::MAX), Err(Erro::AcimaDoTotal));
}

#[test]
fn apuracao_que_devolve_compensacao_impossivel_e_recusada() {
    let t = setup();
    let falsa = t.env.register(apuracao_falsa::ApuracaoFalsa, ());
    let (ativo, regras, _) = t.ids.clone();
    let outro = t.env.register(Racha, (&ativo, &regras, &falsa, &t.rfb, &t.cgibs));
    t.emissor.set_authorized(&outro, &true);
    let outro = RachaClient::new(&t.env, &outro);
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = outro.emitir(&forn, &comp, &(1000 * UM), &Categoria::Padrao, &t.nfe(1), &(AGORA + DIA), &(9 * UM), &UM);
    outro.pagar(&id, &forn, &t.nfe(1), &(1010 * UM));
    // Compensação fora de 0..=imposto: o roteador recusa em vez de pagar menos ao fornecedor.
    assert_eq!(outro.try_liquidar(&id), Err(Ok(Erro::ApuracaoRecusou)));
    assert_eq!(outro.cobranca(&id).unwrap().estado, Estado::Quitada);
    assert_eq!(t.real.balance(&forn), 0);
}

#[test]
fn valor_acima_do_limite_do_ativo_recusado() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    // Acima do que uma conta Stellar guarda (i64), ou com o imposto passando desse limite.
    let r = t.try_emitir_com(&forn, &comp, &(i64::MAX as i128 + 1), &Categoria::Zero, &t.nfe(1), &venc);
    assert_eq!(r, Err(Erro::ValorInvalido));
    let r = t.try_emitir_com(&forn, &comp, &(i64::MAX as i128), &Categoria::Padrao, &t.nfe(2), &venc);
    assert_eq!(r, Err(Erro::ValorInvalido));
}

#[test]
fn so_o_fornecedor_emite() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let (valor, nfe, venc) = (10 * UM, t.nfe(1), AGORA + DIA);
    // O comprador tenta emitir em nome do fornecedor.
    t.env.mock_auths(&[MockAuth {
        address: &comp,
        invoke: &MockAuthInvoke {
            contract: &t.racha.address,
            fn_name: "emitir",
            args: (&forn, &comp, valor, Categoria::Padrao, &nfe, venc, 9 * UM / 100, UM / 100).into_val(&t.env),
            sub_invokes: &[],
        },
    }]);
    assert!(t.racha.try_emitir(&forn, &comp, &valor, &Categoria::Padrao, &nfe, &venc, &(9 * UM / 100), &(UM / 100)).is_err());
    assert_eq!(t.racha.cobranca(&1), None);
}

#[test]
fn paga_em_partes_e_recusa_acima_do_total() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(2000 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    assert_eq!(t.pagar(id, 500 * UM), Estado::Parcial);
    assert_eq!(t.try_pagar(id, 600 * UM), Err(Erro::AcimaDoTotal));
    assert_eq!(t.try_pagar(id, 510 * UM + 1), Err(Erro::AcimaDoTotal));
    assert_eq!(t.try_pagar(id, 0), Err(Erro::ValorInvalido));
    assert_eq!(t.try_pagar(id, -UM), Err(Erro::ValorInvalido));
    assert_eq!(t.pagar(id, 510 * UM), Estado::Quitada);
    assert_eq!(t.cobranca(id).pago, 1010 * UM);
    assert_eq!(t.real.balance(&t.racha.address), 1010 * UM);
    assert_eq!(t.real.balance(&comp), 990 * UM);
    assert_eq!(t.try_pagar(id, UM), Err(Erro::EstadoInvalido));
    assert_eq!(t.try_pagar(99, UM), Err(Erro::CobrancaInexistente));
}

#[test]
fn pagamento_sem_saldo_nao_muda_nada() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(100 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    assert_eq!(t.try_pagar(id, 500 * UM), Err(Erro::PagamentoRecusado));
    let c = t.cobranca(id);
    assert_eq!((c.pago, c.estado), (0, Estado::Aberta));
    assert_eq!(t.real.balance(&comp), 100 * UM);
    assert_eq!(t.real.balance(&t.racha.address), 0);
}

#[test]
fn estranho_nao_paga_nem_cancela() {
    let t = setup();
    let (forn, comp, estranho) = (t.empresa(0), t.empresa(2000 * UM), t.empresa(2000 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // Ninguém paga com o dinheiro do comprador sem a assinatura dele.
    t.env.mock_auths(&[MockAuth {
        address: &estranho,
        invoke: &MockAuthInvoke {
            contract: &t.racha.address,
            fn_name: "pagar",
            args: (id, &forn, t.nfe(1), 100 * UM).into_val(&t.env),
            sub_invokes: &[],
        },
    }]);
    assert!(t.racha.try_pagar(&id, &forn, &t.nfe(1), &(100 * UM)).is_err());
    assert_eq!(t.real.balance(&comp), 2000 * UM);
    t.env.mock_all_auths();
    assert_eq!(t.racha.try_cancelar(&id, &estranho), Err(Ok(Erro::NaoAutorizado)));
    assert_eq!(t.cobranca(id).estado, Estado::Aberta);
}

#[test]
fn liquida_em_tres_partes() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    let l = t.racha.liquidar(&id);
    assert_eq!(l, Liquidacao { fornecedor: 1000 * UM, rfb: 9 * UM, cgibs: UM, compensado: Tributos { cbs: 0, ibs: 0 } });
    assert_eq!(t.real.balance(&forn), 1000 * UM);
    assert_eq!(t.real.balance(&t.rfb), 9 * UM);
    assert_eq!(t.real.balance(&t.cgibs), UM);
    assert_eq!(t.real.balance(&t.racha.address), 0);
    assert_eq!(t.creditos(&comp), (9 * UM, UM));
    assert_eq!(t.cobranca(id).estado, Estado::Liquidada);
}

#[test]
fn liquida_com_compensacao_do_credito_do_fornecedor() {
    let t = setup();
    let (fiacao, confeccao, loja) = (t.empresa(0), t.empresa(1010 * UM), t.empresa(2020 * UM));
    // A confecção compra fio e fica com 9 de crédito de CBS e 1 de IBS.
    let fio = t.emitir(&fiacao, &confeccao, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(fio, 1010 * UM);
    t.racha.liquidar(&fio);
    assert_eq!(t.creditos(&confeccao), (9 * UM, UM));
    // Ela vende camisetas à loja: 18 de CBS e 2 de IBS, dos quais o crédito abate 9 e 1.
    let camisetas = t.emitir(&confeccao, &loja, 2000 * UM, Categoria::Padrao, 2);
    t.pagar(camisetas, 2020 * UM);
    let l = t.racha.liquidar(&camisetas);
    assert_eq!(l, Liquidacao { fornecedor: 2010 * UM, rfb: 9 * UM, cgibs: UM, compensado: Tributos { cbs: 9 * UM, ibs: UM } });
    assert_eq!(t.real.balance(&confeccao), 2010 * UM);
    assert_eq!(t.real.balance(&t.rfb), 18 * UM);
    assert_eq!(t.real.balance(&t.cgibs), 2 * UM);
    assert_eq!(t.creditos(&confeccao), (0, 0));
    assert_eq!(t.creditos(&loja), (18 * UM, 2 * UM));
}

#[test]
fn liquidar_antes_de_quitar_ou_duas_vezes_recusado() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::EstadoInvalido)));
    t.pagar(id, 500 * UM);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::EstadoInvalido)));
    t.pagar(id, 510 * UM);
    t.racha.liquidar(&id);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::EstadoInvalido)));
    assert_eq!(t.real.balance(&forn), 1000 * UM);
}

#[test]
fn fornecedor_nao_autorizado_faz_a_liquidacao_esperar() {
    let t = setup();
    let forn = Address::generate(&t.env); // ainda sem autorização do emissor
    let comp = t.empresa(1010 * UM);
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::TransferenciaRecusada)));
    // Nada mudou: a cobrança segue quitada, o dinheiro guardado e ninguém ganhou crédito.
    assert_eq!(t.cobranca(id).estado, Estado::Quitada);
    assert_eq!(t.real.balance(&t.racha.address), 1010 * UM);
    assert_eq!(t.creditos(&comp), (0, 0));
    assert_eq!(t.real.balance(&t.rfb), 0);
    // O emissor autoriza o fornecedor, e qualquer um liquida de novo.
    t.emissor.set_authorized(&forn, &true);
    t.racha.liquidar(&id);
    assert_eq!(t.real.balance(&forn), 1000 * UM);
    assert_eq!(t.creditos(&comp), (9 * UM, UM));
}

#[test]
fn quitada_que_nao_liquida_pode_ser_cancelada() {
    let t = setup();
    let forn = Address::generate(&t.env); // nunca autorizado
    let comp = t.empresa(1010 * UM);
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    assert!(t.racha.try_liquidar(&id).is_err());
    // Depois do vencimento e de 7 dias sem liquidação possível, o comprador desfaz e recebe tudo.
    t.env.ledger().set_timestamp(AGORA + 31 * DIA);
    assert_eq!(t.racha.cancelar(&id, &comp), 1010 * UM);
    assert_eq!(t.real.balance(&comp), 1010 * UM);
    assert_eq!(t.real.balance(&t.racha.address), 0);
    assert_eq!(t.cobranca(id).estado, Estado::Cancelada);
}

#[test]
fn cancelamento_devolve_o_pago() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 500 * UM);
    assert_eq!(t.racha.cancelar(&id, &forn), 500 * UM);
    assert_eq!(t.real.balance(&comp), 1010 * UM);
    assert_eq!(t.real.balance(&t.racha.address), 0);
    let c = t.cobranca(id);
    assert_eq!((c.estado, c.pago), (Estado::Cancelada, 0));
    assert_eq!(t.try_pagar(id, UM), Err(Erro::EstadoInvalido));
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::EstadoInvalido)));
    assert_eq!(t.racha.try_cancelar(&id, &forn), Err(Ok(Erro::EstadoInvalido)));
    assert_eq!(t.real.balance(&t.rfb), 0);
}

#[test]
fn comprador_so_cancela_depois_do_vencimento() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 300 * UM);
    assert_eq!(t.racha.try_cancelar(&id, &comp), Err(Ok(Erro::AntesDoVencimento)));
    t.env.ledger().set_timestamp(AGORA + 30 * DIA + 1);
    assert_eq!(t.racha.cancelar(&id, &comp), 300 * UM);
    assert_eq!(t.real.balance(&comp), 1010 * UM);
}

#[test]
fn psp_nao_autorizado_bloqueia_a_liquidacao() {
    let t = setup();
    // Um segundo roteador, que o fisco nunca autorizou na apuração.
    let (ativo, regras, apuracao_id) = t.ids.clone();
    let outro = t.env.register(Racha, (&ativo, &regras, &apuracao_id, &t.rfb, &t.cgibs));
    t.emissor.set_authorized(&outro, &true);
    let outro = RachaClient::new(&t.env, &outro);
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = outro.emitir(&forn, &comp, &(1000 * UM), &Categoria::Padrao, &t.nfe(1), &(AGORA + DIA), &(9 * UM), &UM);
    outro.pagar(&id, &forn, &t.nfe(1), &(1010 * UM));
    assert_eq!(outro.try_liquidar(&id), Err(Ok(Erro::ApuracaoRecusou)));
    assert_eq!(outro.cobranca(&id).unwrap().estado, Estado::Quitada);
    assert_eq!(t.real.balance(&forn), 0);
}

#[test]
fn aliquota_nova_nao_muda_cobranca_emitida() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let de_2026 = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // Virada para 2027: o fisco atualiza o contrato de regras no lugar.
    t.regras.upgrade(&t.env.deployer().upload_contract_wasm(regras_v2::WASM));
    let de_2027 = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 2);
    let (a, b) = (t.cobranca(de_2026), t.cobranca(de_2027));
    assert_eq!((a.vigencia, a.cbs, a.ibs), (2026, 9 * UM, UM));
    assert_eq!((b.vigencia, b.cbs, b.ibs), (2027, 112 * UM, UM));
}

#[test]
fn ligado_confere_os_enderecos() {
    let t = setup();
    let (ativo, regras, apuracao_id) = t.ids.clone();
    assert!(t.racha.ligado(&ativo, &regras, &apuracao_id, &t.rfb, &t.cgibs));
    assert!(!t.racha.ligado(&ativo, &regras, &apuracao_id, &t.cgibs, &t.rfb));
    assert!(!t.racha.ligado(&regras, &regras, &apuracao_id, &t.rfb, &t.cgibs));
    // Cada endereço é conferido: um só errado já basta para o smoke ficar vermelho.
    assert!(!t.racha.ligado(&ativo, &apuracao_id, &apuracao_id, &t.rfb, &t.cgibs));
    assert!(!t.racha.ligado(&ativo, &regras, &regras, &t.rfb, &t.cgibs));
    assert!(!t.racha.ligado(&ativo, &regras, &apuracao_id, &t.cgibs, &t.cgibs));
    assert!(!t.racha.ligado(&ativo, &regras, &apuracao_id, &t.rfb, &t.rfb));
}

#[test]
fn imposto_destacado_na_nota_conferido_com_a_aliquota() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    let emitir = |n: u8, cbs: i128, ibs: i128| {
        t.racha.try_emitir(&forn, &comp, &(1000 * UM), &Categoria::Padrao, &t.nfe(n), &venc, &cbs, &ibs)
    };
    // Pela alíquota: CBS 9 e IBS 1. A nota pode diferir em menos de 1 centavo (o arredondamento dela).
    assert_eq!(emitir(1, 9 * UM + CENTAVO, UM), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(1, 9 * UM, UM - CENTAVO), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(1, -1, UM), Err(Ok(Erro::ValorInvalido)));
    let id = emitir(1, 9 * UM + CENTAVO - 1, UM).unwrap().unwrap();
    // A cobrança guarda o imposto da nota, e o total é o valor mais ele.
    let c = t.cobranca(id);
    assert_eq!((c.cbs, c.ibs, c.total), (9 * UM + CENTAVO - 1, UM, 1010 * UM + CENTAVO - 1));
}

#[test]
fn nota_de_centavos_aceita_o_arredondamento_da_nfe() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    // R$ 0,55: a CBS pela alíquota é 0,00495; a NF-e destaca 0,00 ou 0,01, e as duas passam.
    let valor = 55 * UM / 100;
    let zero = t.racha.emitir(&forn, &comp, &valor, &Categoria::Padrao, &t.nfe(1), &venc, &0, &0);
    let um = t.racha.emitir(&forn, &comp, &valor, &Categoria::Padrao, &t.nfe(2), &venc, &CENTAVO, &0);
    assert_eq!((t.cobranca(zero).total, t.cobranca(um).total), (valor, valor + CENTAVO));
}

#[test]
fn renovar_estende_o_roteador_e_as_operacoes_de_cliente_nao() {
    let t = setup_com_ttl_minimo(Some(1_100_000));
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // 600.000 ledgers depois, sobram 500.000: abaixo do limite de renovação (30 dias).
    t.env.ledger().with_mut(|l| l.sequence_number += 600_000);
    let ttl = || t.env.as_contract(&t.racha.address, || t.env.storage().instance().get_ttl());
    let antes = ttl();
    // O pagamento de um cliente não paga a renovação do roteador (que leva junto a do código).
    t.pagar(id, 100 * UM);
    assert_eq!(ttl(), antes);
    // Quem renova é o PSP, num job periódico (qualquer um pode chamar).
    t.racha.renovar();
    assert!(ttl() >= 1_000_000, "instância: {}", ttl());
}

#[test]
fn liquidada_nao_e_cancelada_nem_toca_no_dinheiro_das_outras() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(2000 * UM));
    let a = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    let b = t.emitir(&forn, &comp, 500 * UM, Categoria::Padrao, 2);
    t.pagar(a, 1010 * UM);
    t.racha.liquidar(&a);
    t.pagar(b, 300 * UM);
    // O roteador guarda os 300 da cobrança b; desfazer a liquidada sairia desse dinheiro.
    assert_eq!(t.racha.try_cancelar(&a, &forn), Err(Ok(Erro::EstadoInvalido)));
    t.env.ledger().set_timestamp(AGORA + 60 * DIA);
    assert_eq!(t.racha.try_cancelar(&a, &comp), Err(Ok(Erro::EstadoInvalido)));
    assert_eq!(t.real.balance(&t.racha.address), 300 * UM);
    assert_eq!(t.cobranca(b).pago, 300 * UM);
}

/// Sorteio determinístico (gerador congruencial), para a sequência ser a mesma a cada execução.
struct Sorteio(u64);

impl Sorteio {
    fn ate(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

#[test]
fn saldo_do_roteador_e_sempre_o_que_ele_guarda() {
    let t = setup();
    let empresas: std::vec::Vec<Address> = (0..4).map(|_| t.empresa(100_000 * UM)).collect();
    let mut cobrancas: std::vec::Vec<u64> = std::vec::Vec::new();
    let mut s = Sorteio(20_261_209);
    let mut agora = AGORA;
    let categorias = [Categoria::Padrao, Categoria::Reduzida60, Categoria::Zero];
    // 250 operações sorteadas entre emitir, pagar (tudo ou parte), liquidar, cancelar (pelo
    // fornecedor ou pelo comprador) e deixar o tempo passar; muitas falham, de propósito.
    for passo in 0..250u32 {
        let escolha = s.ate(6);
        if escolha <= 1 || cobrancas.is_empty() {
            let f = s.ate(4) as usize;
            let c = (f + 1 + s.ate(3) as usize) % 4;
            let valor = (1 + s.ate(2_000)) as i128 * UM / 10;
            let mut n = [0u8; 32];
            n[..4].copy_from_slice(&passo.to_be_bytes());
            let cat = categorias[s.ate(3) as usize];
            let venc = agora + (1 + s.ate(20)) * DIA;
            if let Ok(id) = t.try_emitir_com(&empresas[f], &empresas[c], &valor, &cat, &BytesN::from_array(&t.env, &n), &venc) {
                cobrancas.push(id);
            }
        } else {
            let id = cobrancas[s.ate(cobrancas.len() as u64) as usize];
            let c = t.cobranca(id);
            match escolha {
                2 => {
                    let falta = c.total - c.pago;
                    let quantia = if s.ate(2) == 0 { falta } else { 1 + s.ate(falta.max(1) as u64) as i128 };
                    let _ = t.try_pagar(id, quantia);
                }
                3 => {
                    let _ = t.racha.try_liquidar(&id);
                }
                4 => {
                    let quem = if s.ate(2) == 0 { c.fornecedor } else { c.comprador };
                    let _ = t.racha.try_cancelar(&id, &quem);
                }
                _ => {
                    agora += s.ate(10) * DIA;
                    t.env.ledger().set_timestamp(agora);
                }
            }
        }
        let guardado: i128 = cobrancas
            .iter()
            .map(|id| t.cobranca(*id))
            .filter(|c| matches!(c.estado, Estado::Aberta | Estado::Parcial | Estado::Quitada))
            .map(|c| c.pago)
            .sum();
        assert_eq!(t.real.balance(&t.racha.address), guardado, "passo {passo}");
    }
    // Nada some nem aparece: empresas, roteador, Receita e Comitê Gestor têm o que foi emitido.
    let total = empresas.iter().map(|e| t.real.balance(e)).sum::<i128>()
        + t.real.balance(&t.racha.address)
        + t.real.balance(&t.rfb)
        + t.real.balance(&t.cgibs);
    assert_eq!(total, 4 * 100_000 * UM);
    // E a sequência passou por tudo: liquidações, cancelamentos e cobranças ainda guardadas.
    let estados: std::vec::Vec<Estado> = cobrancas.iter().map(|id| t.cobranca(*id).estado).collect();
    assert!(estados.contains(&Estado::Liquidada) && estados.contains(&Estado::Cancelada), "{estados:?}");
}
