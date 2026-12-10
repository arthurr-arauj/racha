#![cfg(test)]
extern crate std;

use crate::{ano_da_nota, Cancelada, Categoria, Chave, Cobranca, Emitida, Erro, Estado, Linha, Liquidacao, Liquidada, Paga, Racha, RachaClient, Tributos};
use soroban_sdk::testutils::storage::{Instance as _, Persistent as _};
use soroban_sdk::testutils::{
    Address as _, AuthorizedFunction, AuthorizedInvocation, Events as _, IssuerFlags, Ledger as _, MockAuth, MockAuthInvoke,
};
use soroban_sdk::token::{StellarAssetClient, TokenClient};
use soroban_sdk::{symbol_short, vec, Address, BytesN, Env, Event as _, IntoVal, Symbol, Val, Vec};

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
        /// `cbs` e `ibs`: o que ela soma ao imposto da nota na compensação que devolve.
        pub fn __constructor(env: Env, cbs: i128, ibs: i128) {
            env.storage().instance().set(&0u32, &(cbs, ibs));
        }
        pub fn extinguir(env: Env, _psp: Address, _f: Address, _c: Address, cbs: i128, ibs: i128) -> Tributos {
            let (mais_cbs, mais_ibs): (i128, i128) = env.storage().instance().get(&0u32).unwrap();
            Tributos { cbs: cbs + mais_cbs, ibs: ibs + mais_ibs }
        }
    }
}

// Regras que recusam a consulta por um motivo que não é o ano (erro #2).
mod regras_falsa {
    use crate::{Aliquotas, Categoria};
    use soroban_sdk::{contract, contracterror, contractimpl, Env};

    #[contracterror]
    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    #[repr(u32)]
    pub enum ErroFalso {
        Outro = 2,
    }

    #[contract]
    pub struct RegrasFalsa;

    #[contractimpl]
    impl RegrasFalsa {
        pub fn aliquotas(_env: Env, _categoria: Categoria, _ano: u32) -> Result<Aliquotas, ErroFalso> {
            Err(ErroFalso::Outro)
        }
        pub fn vigencia(_env: Env) -> u32 {
            2026
        }
    }
}

/// 1 TREAL, com as 7 casas do ativo.
const UM: i128 = 10_000_000;
/// R$ 0,01 em stroops: a precisão dos valores e do imposto na NF-e.
const CENTAVO: i128 = 100_000;

/// O imposto que a NF-e destaca num item de `valor_item`: o valor pela alíquota (em partes por
/// milhão), arredondado ao centavo mais próximo (meio centavo para cima).
fn destaque(valor_item: i128, ppm: u32) -> i128 {
    (valor_item * ppm as i128 + 1_000_000 * CENTAVO / 2) / (1_000_000 * CENTAVO) * CENTAVO
}
const MEIO_CENTAVO: i128 = 50_000;
const AGORA: u64 = 1_796_800_000;
/// Fuso de Brasília na NF-e: 3 horas atrás do UTC.
const BRASILIA: u32 = 3;
const DIA: u64 = 86_400;
/// 28/12/2026 e 4/1/2027, ao meio-dia em Brasília.
const DEZ_28_2026: u64 = 1_798_470_000;
const JAN_04_2027: u64 = 1_799_074_800;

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
    /// Linha de `itens` itens de `valor_item` na categoria, com a CBS, o IBS estadual e o IBS
    /// municipal que a NF-e destaca em cada um, pelas alíquotas do `ano` da nota.
    fn itens(&self, itens: u32, valor_item: i128, cat: Categoria, ano: u32) -> Linha {
        let c = match cat {
            Categoria::Padrao => regras_v1::Categoria::Padrao,
            Categoria::Reduzida60 => regras_v1::Categoria::Reduzida60,
            Categoria::Zero => regras_v1::Categoria::Zero,
        };
        let a = self.regras.aliquotas(&c, &ano);
        let d = |ppm: u32| destaque(valor_item, ppm);
        Linha {
            categoria: cat,
            valor_item,
            itens,
            cbs_item: d(a.cbs_ppm),
            ibs_uf_item: d(a.ibs_uf_ppm),
            ibs_mun_item: d(a.ibs_mun_ppm),
        }
    }
    /// Uma linha de um item, com o imposto que a NF-e emitida em `emissao` (Brasília) destacaria.
    fn linha(&self, valor: i128, cat: Categoria, emissao: u64) -> Linha {
        self.itens(1, valor, cat, ano_da_nota(emissao, BRASILIA))
    }
    fn emitir(&self, forn: &Address, comp: &Address, valor: i128, cat: Categoria, n: u8) -> u64 {
        self.emitir_com(forn, comp, &valor, &cat, &self.nfe(n), &(AGORA + 30 * DIA))
    }
    /// Emite a cobrança de uma nota emitida agora, de um item, com o imposto destacado que ela teria.
    fn emitir_com(&self, forn: &Address, comp: &Address, valor: &i128, cat: &Categoria, nfe: &BytesN<32>, venc: &u64) -> u64 {
        self.emitir_nota(forn, comp, *valor, *cat, nfe, self.env.ledger().timestamp(), *venc)
    }
    /// Emite a cobrança de uma nota emitida em `emissao`.
    fn emitir_nota(&self, forn: &Address, comp: &Address, valor: i128, cat: Categoria, nfe: &BytesN<32>, emissao: u64, venc: u64) -> u64 {
        self.racha.emitir(forn, comp, nfe, &emissao, &BRASILIA, &venc, &vec![&self.env, self.linha(valor, cat, emissao)])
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
        let agora = self.env.ledger().timestamp();
        let linhas = vec![&self.env, self.linha(*valor, *cat, agora)];
        match self.racha.try_emitir(forn, comp, nfe, &agora, &BRASILIA, venc, &linhas) {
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
    // R$ 0,01, o menor valor de item: a CBS (0,00009) e o IBS saem zero.
    let c = t.cobranca(t.emitir(&forn, &comp, CENTAVO, Categoria::Padrao, 1));
    assert_eq!((c.cbs, c.ibs, c.total), (0, 0, CENTAVO));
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
    let falsa = t.emitir(&golpe, &comp, CENTAVO, Categoria::Padrao, 9);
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
    // A nota é a mesma, emitida em dezembro: a cobrança nova, em janeiro, usa as alíquotas de 2026.
    let nova = t.emitir_nota(&forn, &comp, 500 * UM, Categoria::Padrao, &t.nfe(3), AGORA, AGORA + 60 * DIA);
    assert_ne!(nova, id);
    t.pagar(nova, 505 * UM);
    t.racha.liquidar(&nova);
    assert_eq!(t.real.balance(&forn), 500 * UM);
    assert_eq!(t.real.balance(&comp), 1495 * UM);
    // Liquidada, a nota não é cobrada de novo.
    let linhas = vec![&t.env, t.linha(500 * UM, Categoria::Padrao, AGORA)];
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(3), &AGORA, &BRASILIA, &(AGORA + 60 * DIA), &linhas);
    assert_eq!(r, Err(Ok(Erro::NfeRepetida)));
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
fn liquidacao_com_o_fornecedor_ou_a_receita_suspensos_desfaz_tudo() {
    for suspenso in ["fornecedor", "Receita"] {
        let t = setup();
        let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
        let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
        t.pagar(id, 1010 * UM);
        // O fornecedor recebe primeiro e a Receita em seguida: a falha de qualquer um desfaz tudo.
        let quem = if suspenso == "fornecedor" { forn.clone() } else { t.rfb.clone() };
        t.emissor.set_authorized(&quem, &false);
        assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::TransferenciaRecusada)), "{suspenso}");
        assert_eq!((t.real.balance(&forn), t.real.balance(&t.rfb), t.real.balance(&t.cgibs)), (0, 0, 0));
        assert_eq!(t.real.balance(&t.racha.address), 1010 * UM);
        assert_eq!(t.creditos(&comp), (0, 0));
        assert_eq!(t.cobranca(id).estado, Estado::Quitada);
        t.emissor.set_authorized(&quem, &true);
        t.racha.liquidar(&id);
        assert_eq!((t.real.balance(&forn), t.real.balance(&t.rfb), t.real.balance(&t.cgibs)), (1000 * UM, 9 * UM, UM));
    }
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
    let (ativo, regras, _) = t.ids.clone();
    // A nota tem CBS de 9 e IBS de 1. A apuração defeituosa devolve uma compensação um stroop
    // abaixo de zero ou um stroop acima do imposto, na CBS ou no IBS.
    for (n, (mais_cbs, mais_ibs)) in [(-9 * UM - 1, 0), (0, -UM - 1), (1, 0), (0, 1)].into_iter().enumerate() {
        let falsa = t.env.register(apuracao_falsa::ApuracaoFalsa, (mais_cbs, mais_ibs));
        let outro = t.env.register(Racha, (&ativo, &regras, &falsa, &t.rfb, &t.cgibs));
        t.emissor.set_authorized(&outro, &true);
        let outro = RachaClient::new(&t.env, &outro);
        let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
        let nota = t.nfe(n as u8 + 1);
        let id = outro.emitir(&forn, &comp, &nota, &AGORA, &BRASILIA, &(AGORA + DIA), &vec![&t.env, t.linha(1000 * UM, Categoria::Padrao, AGORA)]);
        outro.pagar(&id, &forn, &nota, &(1010 * UM));
        // Compensação fora de 0..=imposto: o roteador recusa antes de mover qualquer dinheiro.
        assert_eq!(outro.try_liquidar(&id), Err(Ok(Erro::ApuracaoRecusou)));
        assert_eq!(outro.cobranca(&id).unwrap().estado, Estado::Quitada);
        assert_eq!((t.real.balance(&forn), t.real.balance(&outro.address)), (0, 1010 * UM));
    }
    assert_eq!((t.real.balance(&t.rfb), t.real.balance(&t.cgibs)), (0, 0));
}

#[test]
fn valor_acima_do_limite_do_ativo_recusado() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    // Acima do que uma conta Stellar guarda (i64), ou com o imposto passando desse limite.
    let teto = i64::MAX as i128 / CENTAVO * CENTAVO;
    let r = t.try_emitir_com(&forn, &comp, &(teto + CENTAVO), &Categoria::Zero, &t.nfe(1), &venc);
    assert_eq!(r, Err(Erro::ValorInvalido));
    let r = t.try_emitir_com(&forn, &comp, &teto, &Categoria::Padrao, &t.nfe(2), &venc);
    assert_eq!(r, Err(Erro::ValorInvalido));
    // Um item de valor absurdo é recusado nele, antes de multiplicar pela quantidade.
    let absurdo = Linha { categoria: Categoria::Zero, valor_item: i128::MAX / CENTAVO * CENTAVO, itens: 2, cbs_item: 0, ibs_uf_item: 0, ibs_mun_item: 0 };
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(4), &AGORA, &BRASILIA, &venc, &vec![&t.env, absurdo]);
    assert_eq!(r, Err(Ok(Erro::ValorInvalido)));
    // Duas linhas que, cada uma, cabem, mas cuja soma não cabe.
    let metade = t.itens(1, teto / 2 + CENTAVO, Categoria::Zero, 2026);
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(3), &AGORA, &BRASILIA, &venc, &vec![&t.env, metade, metade]);
    assert_eq!(r, Err(Ok(Erro::ValorInvalido)));
}

#[test]
fn so_o_fornecedor_emite() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let (nfe, venc) = (t.nfe(1), AGORA + DIA);
    let linhas = vec![&t.env, t.linha(10 * UM, Categoria::Padrao, AGORA)];
    // O comprador tenta emitir em nome do fornecedor.
    t.env.mock_auths(&[MockAuth {
        address: &comp,
        invoke: &MockAuthInvoke {
            contract: &t.racha.address,
            fn_name: "emitir",
            args: (&forn, &comp, &nfe, AGORA, BRASILIA, venc, linhas.clone()).into_val(&t.env),
            sub_invokes: &[],
        },
    }]);
    assert!(t.racha.try_emitir(&forn, &comp, &nfe, &AGORA, &BRASILIA, &venc, &linhas).is_err());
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

/// A chamada `funcao(args)` do roteador, como aparece na árvore de autorizações.
fn chamada(t: &Ctx, contrato: &Address, funcao: &str, args: Vec<Val>, dentro: std::vec::Vec<AuthorizedInvocation>) -> AuthorizedInvocation {
    AuthorizedInvocation {
        function: AuthorizedFunction::Contract((contrato.clone(), Symbol::new(&t.env, funcao), args)),
        sub_invocations: dentro,
    }
}

#[test]
fn cada_assinatura_cobre_todos_os_argumentos() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let (ativo, racha) = (t.ids.0.clone(), t.racha.address.clone());
    // Emitir: o fornecedor assina a chamada inteira (comprador, nota, data, fuso, vencimento e
    // linhas), e só ele assina.
    let linhas = vec![&t.env, t.linha(1000 * UM, Categoria::Padrao, AGORA)];
    let venc = AGORA + 30 * DIA;
    let id = t.racha.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &venc, &linhas);
    let args = (&forn, &comp, t.nfe(1), AGORA, BRASILIA, venc, linhas.clone()).into_val(&t.env);
    assert_eq!(t.env.auths(), std::vec![(forn.clone(), chamada(&t, &racha, "emitir", args, std::vec![]))]);
    // Pagar: o comprador assina a cobrança, o fornecedor, a nota e a quantia, e dentro dela a
    // transferência dessa quantia para o roteador.
    t.racha.pagar(&id, &forn, &t.nfe(1), &(400 * UM));
    let transfer = chamada(&t, &ativo, "transfer", (&comp, &racha, 400 * UM).into_val(&t.env), std::vec![]);
    let args = (id, &forn, t.nfe(1), 400 * UM).into_val(&t.env);
    assert_eq!(t.env.auths(), std::vec![(comp.clone(), chamada(&t, &racha, "pagar", args, std::vec![transfer]))]);
    // A assinatura de um pagamento não serve para outro: a mesma assinatura do comprador, com a
    // transferência, não paga outra cobrança dele.
    let outra = t.emitir(&forn, &comp, 100 * UM, Categoria::Padrao, 2);
    t.env.mock_auths(&[MockAuth {
        address: &comp,
        invoke: &MockAuthInvoke {
            contract: &racha,
            fn_name: "pagar",
            args: (id, &forn, t.nfe(1), 10 * UM).into_val(&t.env),
            sub_invokes: &[MockAuthInvoke {
                contract: &ativo,
                fn_name: "transfer",
                args: (&comp, &racha, 10 * UM).into_val(&t.env),
                sub_invokes: &[],
            }],
        },
    }]);
    assert!(t.racha.try_pagar(&outra, &forn, &t.nfe(2), &(10 * UM)).is_err());
    assert_eq!(t.cobranca(outra).pago, 0);
    // Cancelar: quem cancela assina a cobrança e o próprio endereço.
    t.env.mock_all_auths();
    t.racha.cancelar(&id, &forn);
    let args = (id, &forn).into_val(&t.env);
    assert_eq!(t.env.auths(), std::vec![(forn.clone(), chamada(&t, &racha, "cancelar", args, std::vec![]))]);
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
    let id = outro.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &(AGORA + DIA), &vec![&t.env, t.linha(1000 * UM, Categoria::Padrao, AGORA)]);
    outro.pagar(&id, &forn, &t.nfe(1), &(1010 * UM));
    assert_eq!(outro.try_liquidar(&id), Err(Ok(Erro::ApuracaoRecusou)));
    assert_eq!(outro.cobranca(&id).unwrap().estado, Estado::Quitada);
    assert_eq!(t.real.balance(&forn), 0);
}

#[test]
fn o_ano_da_nota_define_as_aliquotas() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let de_dezembro = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    // 4/1/2027, antes da virada: uma nota de 2027 ainda não tem alíquotas na tabela.
    t.env.ledger().set_timestamp(JAN_04_2027);
    let venc = JAN_04_2027 + 30 * DIA;
    // R$ 1.000 em 2027: CBS 10,4%, IBS 0,05% estadual e 0,05% municipal.
    let em_2027 = Linha { categoria: Categoria::Padrao, valor_item: 1000 * UM, itens: 1, cbs_item: 104 * UM, ibs_uf_item: UM / 2, ibs_mun_item: UM / 2 };
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(2), &JAN_04_2027, &BRASILIA, &venc, &vec![&t.env, em_2027]);
    assert_eq!(r, Err(Ok(Erro::AnoSemAliquota)));
    // O fisco acrescenta 2027 à tabela, com uma atualização no lugar; 2026 continua nela.
    t.regras.upgrade(&t.env.deployer().upload_contract_wasm(regras_v2::WASM));
    let de_janeiro = t.racha.emitir(&forn, &comp, &t.nfe(2), &JAN_04_2027, &BRASILIA, &venc, &vec![&t.env, em_2027]);
    // Uma nota de 28/12/2026 cobrada em 4/1/2027 usa as alíquotas de 2026, as do ano dela.
    let em_2026 = Linha { cbs_item: 9 * UM, ibs_uf_item: UM, ibs_mun_item: 0, ..em_2027 };
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(3), &DEZ_28_2026, &BRASILIA, &venc, &vec![&t.env, em_2027]);
    assert_eq!(r, Err(Ok(Erro::ImpostoDivergente)));
    let atrasada = t.racha.emitir(&forn, &comp, &t.nfe(3), &DEZ_28_2026, &BRASILIA, &venc, &vec![&t.env, em_2026]);
    let (a, b, c) = (t.cobranca(de_dezembro), t.cobranca(de_janeiro), t.cobranca(atrasada));
    assert_eq!((a.vigencia, a.cbs, a.ibs), (2026, 9 * UM, UM));
    assert_eq!((b.vigencia, b.cbs, b.ibs), (2027, 104 * UM, UM));
    assert_eq!((c.vigencia, c.cbs, c.emissao), (2026, 9 * UM, DEZ_28_2026));
}

#[test]
fn ano_da_nota_confere_com_o_calendario_de_2020_a_2400() {
    // Cada dia de 2020 a 2400, no primeiro e no último segundo, nos quatro fusos do Brasil: o ano
    // é o do calendário, com os bissextos, os anos de século que não são (2100, 2200, 2300) e o
    // último dia do ciclo de 400 anos do algoritmo (29/2/2400).
    let mut dia: u64 = 18_262; // 1/1/2020, em dias desde 1/1/1970
    for ano in 2020u32..=2400 {
        let bissexto = (ano % 4 == 0 && ano % 100 != 0) || ano % 400 == 0;
        for _ in 0..365 + bissexto as u32 {
            for fuso in 2u32..=5 {
                let meia_noite = dia * 86_400 + fuso as u64 * 3_600;
                assert_eq!(ano_da_nota(meia_noite, fuso), ano, "dia {dia}, fuso {fuso}");
                assert_eq!(ano_da_nota(meia_noite + 86_399, fuso), ano, "dia {dia}, fuso {fuso}");
            }
            dia += 1;
        }
    }
    assert_eq!(dia, 157_420); // 1/1/2401
}

#[test]
fn ano_da_nota_no_fuso_dela() {
    // 31/12/2026 23:59:59 em Brasília é 1/1/2027 02:59:59 UTC: a nota ainda é de 2026.
    assert_eq!(ano_da_nota(1_798_772_399, BRASILIA), 2026);
    assert_eq!(ano_da_nota(1_798_772_400, BRASILIA), 2027);
    assert_eq!(ano_da_nota(AGORA, BRASILIA), 2026);
    assert_eq!(ano_da_nota(DEZ_28_2026, BRASILIA), 2026);
    assert_eq!(ano_da_nota(JAN_04_2027, BRASILIA), 2027);
    // 29/2/2028 ao meio-dia (ano bissexto) e 1/1/2029 à 0h em Brasília.
    assert_eq!(ano_da_nota(1_835_449_200, BRASILIA), 2028);
    assert_eq!(ano_da_nota(1_861_930_799, BRASILIA), 2028);
    assert_eq!(ano_da_nota(1_861_930_800, BRASILIA), 2029);
    // 1/1/2027 03:30 UTC: 0h30 de 2027 em Brasília, 23h30 de 31/12/2026 em Manaus (UTC-4).
    assert_eq!(ano_da_nota(1_798_774_200, 4), 2026);
    // No Acre (UTC-5), a virada é às 5h UTC; em Fernando de Noronha (UTC-2), às 2h.
    assert_eq!(ano_da_nota(1_798_779_599, 5), 2026);
    assert_eq!(ano_da_nota(1_798_779_600, 5), 2027);
    assert_eq!(ano_da_nota(1_798_768_799, 2), 2026);
    assert_eq!(ano_da_nota(1_798_768_800, 2), 2027);
}

#[test]
fn nota_de_manaus_na_virada_usa_o_fuso_dela() {
    let t = setup();
    t.regras.upgrade(&t.env.deployer().upload_contract_wasm(regras_v2::WASM));
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    // Nota de 31/12/2026 às 23h30 em Manaus (1/1/2027 03:30 UTC), cobrada em 4/1/2027.
    let emissao = 1_798_774_200;
    t.env.ledger().set_timestamp(JAN_04_2027);
    let venc = JAN_04_2027 + DIA;
    let de_2026 = vec![&t.env, t.itens(1, 1000 * UM, Categoria::Padrao, 2026)];
    let de_2027 = vec![&t.env, t.itens(1, 1000 * UM, Categoria::Padrao, 2027)];
    // No fuso de Manaus, a nota é de 2026; lida em Brasília, seria de 2027.
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(1), &emissao, &4, &venc, &de_2027);
    assert_eq!(r, Err(Ok(Erro::ImpostoDivergente)));
    let id = t.racha.emitir(&forn, &comp, &t.nfe(1), &emissao, &4, &venc, &de_2026);
    assert_eq!((t.cobranca(id).vigencia, t.cobranca(id).cbs), (2026, 9 * UM));
    let id = t.racha.emitir(&forn, &comp, &t.nfe(2), &emissao, &BRASILIA, &venc, &de_2027);
    assert_eq!((t.cobranca(id).vigencia, t.cobranca(id).cbs), (2027, 104 * UM));
    // Em Fernando de Noronha (UTC-2), o mesmo instante já é 2027; no Acre (UTC-5), ainda 2026.
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(4), &emissao, &2, &venc, &de_2027);
    assert_eq!(t.cobranca(r.unwrap().unwrap()).vigencia, 2027);
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(5), &emissao, &5, &venc, &de_2026);
    assert_eq!(t.cobranca(r.unwrap().unwrap()).vigencia, 2026);
    // Fora dos fusos do Brasil (2 a 5 horas atrás do UTC), recusa.
    for fuso in [0, 1, 6, 12] {
        let r = t.racha.try_emitir(&forn, &comp, &t.nfe(3), &emissao, &fuso, &venc, &de_2026);
        assert_eq!(r, Err(Ok(Erro::FusoInvalido)), "fuso {fuso}");
    }
}

#[test]
fn nota_com_varios_itens_aceita_o_arredondamento_por_item() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    // 200 itens de R$ 10,05: a CBS de cada um (0,09045) sai 0,09 na nota, e o IBS (0,01005), 0,01.
    // Somados, 18,00 e 2,00, contra 18,09 e 2,01 calculados sobre o total.
    let item = |cbs_item: i128| Linha {
        categoria: Categoria::Padrao,
        valor_item: 1005 * UM / 100,
        itens: 200,
        cbs_item,
        ibs_uf_item: CENTAVO,
        ibs_mun_item: 0,
    };
    let id = t.racha.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &venc, &vec![&t.env, item(9 * CENTAVO)]);
    let c = t.cobranca(id);
    assert_eq!((c.valor, c.cbs, c.ibs, c.total), (2010 * UM, 18 * UM, 2 * UM, 2030 * UM));
    // 0,10 por item não é o arredondamento de 0,09045.
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(2), &AGORA, &BRASILIA, &venc, &vec![&t.env, item(10 * CENTAVO)]);
    assert_eq!(r, Err(Ok(Erro::ImpostoDivergente)));
}

#[test]
fn itens_baratos_conferidos_um_a_um() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    let item = |valor_item: i128, itens: u32, cbs_item: i128, ibs_uf_item: i128| Linha {
        categoria: Categoria::Padrao,
        valor_item,
        itens,
        cbs_item,
        ibs_uf_item,
        ibs_mun_item: 0,
    };
    let emitir = |n: u8, linhas: Vec<Linha>| t.racha.try_emitir(&forn, &comp, &t.nfe(n), &AGORA, &BRASILIA, &venc, &linhas);
    // 3 itens de R$ 4,00: CBS 0,036 e IBS 0,004 em cada, que a NF-e destaca como 0,04 e 0,00.
    // Somados, 0,12 e 0,00, contra 0,108 e 0,012 sobre o total: aceito.
    let id = emitir(1, vec![&t.env, item(4 * UM, 3, 4 * CENTAVO, 0)]).unwrap().unwrap();
    assert_eq!((t.cobranca(id).cbs, t.cobranca(id).ibs), (12 * CENTAVO, 0));
    // 10 itens de R$ 15,00: CBS 0,135 e IBS 0,015, exatamente no meio; a NF-e arredonda para cima.
    let id = emitir(2, vec![&t.env, item(15 * UM, 10, 14 * CENTAVO, 2 * CENTAVO)]).unwrap().unwrap();
    assert_eq!((t.cobranca(id).cbs, t.cobranca(id).ibs), (140 * CENTAVO, 20 * CENTAVO));
    // 20 itens de R$ 4,99: CBS 0,04491 e IBS 0,00499 em cada, destacados 0,04 e 0,00.
    let id = emitir(3, vec![&t.env, item(499 * CENTAVO, 20, 4 * CENTAVO, 0)]).unwrap().unwrap();
    assert_eq!((t.cobranca(id).valor, t.cobranca(id).cbs, t.cobranca(id).ibs), (9980 * CENTAVO, 80 * CENTAVO, 0));
    // Um centavo a mais ou a menos num item é recusado, por menor que seja o item.
    assert_eq!(emitir(4, vec![&t.env, item(4 * UM, 3, 5 * CENTAVO, 0)]), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(4, vec![&t.env, item(4 * UM, 3, 3 * CENTAVO, 0)]), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(4, vec![&t.env, item(4 * UM, 3, 4 * CENTAVO, CENTAVO)]), Err(Ok(Erro::ImpostoDivergente)));
}

#[test]
fn ibs_estadual_e_municipal_de_2027_arredondados_cada_um() {
    let t = setup();
    t.regras.upgrade(&t.env.deployer().upload_contract_wasm(regras_v2::WASM));
    t.env.ledger().set_timestamp(JAN_04_2027);
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = JAN_04_2027 + DIA;
    let item = |ibs_uf_item: i128, ibs_mun_item: i128| Linha {
        categoria: Categoria::Padrao,
        valor_item: 13 * UM,
        itens: 1,
        cbs_item: 135 * CENTAVO,
        ibs_uf_item,
        ibs_mun_item,
    };
    let emitir = |n: u8, l: Linha| t.racha.try_emitir(&forn, &comp, &t.nfe(n), &JAN_04_2027, &BRASILIA, &venc, &vec![&t.env, l]);
    // Um item de R$ 13,00 em 2027: CBS 1,352 (1,35), IBS estadual 0,0065 (0,01) e municipal
    // 0,0065 (0,01). O IBS da nota, 0,02, passa do calculado sobre o total (0,013): aceito.
    let id = emitir(1, item(CENTAVO, CENTAVO)).unwrap().unwrap();
    assert_eq!((t.cobranca(id).cbs, t.cobranca(id).ibs, t.cobranca(id).total), (135 * CENTAVO, 2 * CENTAVO, 1437 * CENTAVO));
    // Cada parte do IBS é conferida no campo dela.
    assert_eq!(emitir(2, item(2 * CENTAVO, 0)), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(2, item(CENTAVO, 2 * CENTAVO)), Err(Ok(Erro::ImpostoDivergente)));
}

#[test]
fn nota_mista_numa_cobranca_so() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1510 * UM));
    // Itens na alíquota padrão e itens da cesta básica (alíquota zero) na mesma nota.
    let linhas = vec![
        &t.env,
        t.itens(4, 250 * UM, Categoria::Padrao, 2026),
        t.itens(2, 250 * UM, Categoria::Zero, 2026),
    ];
    let id = t.racha.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &(AGORA + DIA), &linhas);
    let c = t.cobranca(id);
    assert_eq!((c.valor, c.cbs, c.ibs, c.total), (1500 * UM, 9 * UM, UM, 1510 * UM));
    t.pagar(id, 1510 * UM);
    t.racha.liquidar(&id);
    assert_eq!(t.real.balance(&forn), 1500 * UM);
    assert_eq!(t.creditos(&comp), (9 * UM, UM));
}

#[test]
fn nota_do_futuro_ou_de_mais_de_90_dias_recusada() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    let emitir = |n: u8, emissao: u64| {
        t.racha.try_emitir(&forn, &comp, &t.nfe(n), &emissao, &BRASILIA, &venc, &vec![&t.env, t.linha(10 * UM, Categoria::Padrao, emissao)])
    };
    // O ledger fica alguns segundos atrás do relógio da NF-e: até 10 minutos à frente passa.
    assert_eq!(emitir(1, AGORA + 10 * 60 + 1), Err(Ok(Erro::EmissaoForaDoPrazo)));
    assert!(emitir(2, AGORA + 10 * 60).is_ok());
    assert_eq!(emitir(1, AGORA - 90 * DIA - 1), Err(Ok(Erro::EmissaoForaDoPrazo)));
    assert!(emitir(1, AGORA - 90 * DIA).is_ok());
}

#[test]
fn linhas_invalidas_recusadas() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    let emitir = |linhas: Vec<Linha>| t.racha.try_emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &venc, &linhas);
    let boa = t.linha(10 * UM, Categoria::Padrao, AGORA);
    assert_eq!(emitir(Vec::new(&t.env)), Err(Ok(Erro::ValorInvalido)));
    let mut demais = Vec::new(&t.env);
    for _ in 0..51 {
        demais.push_back(boa);
    }
    assert_eq!(emitir(demais), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { itens: 0, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { itens: 991, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    // 990 itens por nota, somando as linhas.
    assert_eq!(emitir(vec![&t.env, Linha { itens: 500, ..boa }, Linha { itens: 491, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    // Uma quantidade absurda numa linha é recusada nela, antes de somar.
    assert_eq!(emitir(vec![&t.env, Linha { itens: u32::MAX, ..boa }, boa]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { cbs_item: -CENTAVO, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { ibs_uf_item: -CENTAVO, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { ibs_mun_item: -CENTAVO, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { valor_item: 0, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    // A NF-e tem centavos inteiros: frações de centavo no valor ou no imposto são recusadas.
    assert_eq!(emitir(vec![&t.env, Linha { valor_item: 10 * UM + 1, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { cbs_item: 9 * CENTAVO + MEIO_CENTAVO, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { ibs_uf_item: CENTAVO + 1, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(emitir(vec![&t.env, Linha { ibs_mun_item: 1, ..boa }]), Err(Ok(Erro::ValorInvalido)));
    assert_eq!(t.racha.cobranca(&1), None);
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
    let emitir = |n: u8, cbs_item: i128, ibs_uf_item: i128, ibs_mun_item: i128| {
        let linha = Linha { categoria: Categoria::Padrao, valor_item: 1000 * UM, itens: 1, cbs_item, ibs_uf_item, ibs_mun_item };
        t.racha.try_emitir(&forn, &comp, &t.nfe(n), &AGORA, &BRASILIA, &venc, &vec![&t.env, linha])
    };
    // Pela alíquota de 2026: CBS 9 e IBS estadual 1 (o municipal só começa em 2027). Um centavo
    // de diferença já não é o arredondamento.
    assert_eq!(emitir(1, 9 * UM + CENTAVO, UM, 0), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(1, 9 * UM - CENTAVO, UM, 0), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(1, 9 * UM, UM - CENTAVO, 0), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(1, 9 * UM, UM, CENTAVO), Err(Ok(Erro::ImpostoDivergente)));
    // O IBS no campo do município, em vez do estado, também não.
    assert_eq!(emitir(1, 9 * UM, 0, UM), Err(Ok(Erro::ImpostoDivergente)));
    assert_eq!(emitir(1, -CENTAVO, UM, 0), Err(Ok(Erro::ValorInvalido)));
    let id = emitir(1, 9 * UM, UM, 0).unwrap().unwrap();
    // A cobrança guarda o imposto da nota, e o total é o valor mais ele.
    let c = t.cobranca(id);
    assert_eq!((c.cbs, c.ibs, c.total), (9 * UM, UM, 1010 * UM));
}

#[test]
fn nota_de_centavos_aceita_o_arredondamento_da_nfe() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    // R$ 0,55: a CBS pela alíquota é 0,00495, que a NF-e arredonda para 0,00; 0,01 não seria o
    // arredondamento e é recusado.
    let valor = 55 * UM / 100;
    let linha = |cbs_item: i128| {
        vec![&t.env, Linha { categoria: Categoria::Padrao, valor_item: valor, itens: 1, cbs_item, ibs_uf_item: 0, ibs_mun_item: 0 }]
    };
    let zero = t.racha.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &venc, &linha(0));
    assert_eq!(t.cobranca(zero).total, valor);
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(2), &AGORA, &BRASILIA, &venc, &linha(CENTAVO));
    assert_eq!(r, Err(Ok(Erro::ImpostoDivergente)));
}

#[test]
fn renovar_estende_o_roteador_e_as_operacoes_de_cliente_nao() {
    let t = setup_com_ttl_minimo(Some(1_100_000));
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    let ttl = || t.env.as_contract(&t.racha.address, || t.env.storage().instance().get_ttl());
    // 500.000 ledgers depois, sobram 600.000: acima do limite de renovação (30 dias, 518.400
    // ledgers), e o renovar não mexe.
    t.env.ledger().with_mut(|l| l.sequence_number += 500_000);
    let antes = ttl();
    t.racha.renovar();
    assert_eq!(ttl(), antes);
    // 100.000 depois, sobram 500.000: abaixo do limite.
    t.env.ledger().with_mut(|l| l.sequence_number += 100_000);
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
    // Três sementes, cada uma uma sequência diferente de 250 operações.
    for semente in [20_261_209_u64, 7, 1_234_567] {
        sequencia_sorteada(semente);
    }
}

fn sequencia_sorteada(semente: u64) {
    let t = setup();
    // O tempo passa da virada do ano: a tabela das regras precisa de 2026 e de 2027.
    t.regras.upgrade(&t.env.deployer().upload_contract_wasm(regras_v2::WASM));
    let empresas: std::vec::Vec<Address> = (0..4).map(|_| t.empresa(100_000 * UM)).collect();
    let mut cobrancas: std::vec::Vec<u64> = std::vec::Vec::new();
    // O crédito (CBS, IBS) que cada empresa deve ter na apuração, calculado pelo teste.
    let mut credito = [(0i128, 0i128); 4];
    let mut s = Sorteio(semente);
    let mut agora = AGORA;
    let categorias = [Categoria::Padrao, Categoria::Reduzida60, Categoria::Zero];
    // Cada nota emitida, para cobrar de novo a que for cancelada: o id da cobrança, o fornecedor,
    // o comprador, o hash, a emissão, o fuso e as linhas.
    let mut notas: std::vec::Vec<(u64, usize, usize, BytesN<32>, u64, u32, Vec<Linha>)> = std::vec::Vec::new();
    let (mut de_varias_linhas, mut fora_de_brasilia, mut cobradas_de_novo) = (0, 0, 0);
    // 250 operações sorteadas entre emitir (de uma a três linhas, num dos quatro fusos, com a
    // nota de até dois dias antes), pagar (tudo ou parte), liquidar, cancelar (pelo fornecedor
    // ou pelo comprador), cobrar de novo uma nota cancelada e deixar o tempo passar; muitas
    // falham, de propósito.
    for passo in 0..250u32 {
        let escolha = s.ate(7);
        if escolha <= 1 || cobrancas.is_empty() {
            let f = s.ate(4) as usize;
            let c = (f + 1 + s.ate(3) as usize) % 4;
            let fuso = 2 + s.ate(4) as u32;
            let emissao = agora - s.ate(3) * DIA;
            let ano = ano_da_nota(emissao, fuso);
            let mut linhas = vec![&t.env];
            for _ in 0..1 + s.ate(3) {
                let valor = (1 + s.ate(2_000)) as i128 * UM / 10;
                let itens = 1 + s.ate(3) as u32;
                let cat = categorias[s.ate(3) as usize];
                // A tabela das regras vai até 2027: uma nota de 2028 fica sem linha e é recusada.
                if ano <= 2027 {
                    linhas.push_back(t.itens(itens, valor, cat, ano));
                }
            }
            let mut n = [0u8; 32];
            n[..4].copy_from_slice(&passo.to_be_bytes());
            let nfe = BytesN::from_array(&t.env, &n);
            let venc = agora + (1 + s.ate(20)) * DIA;
            if let Ok(Ok(id)) = t.racha.try_emitir(&empresas[f], &empresas[c], &nfe, &emissao, &fuso, &venc, &linhas) {
                cobrancas.push(id);
                de_varias_linhas += (linhas.len() > 1) as u32;
                fora_de_brasilia += (fuso != BRASILIA) as u32;
                notas.push((id, f, c, nfe, emissao, fuso, linhas));
            }
        } else if escolha == 5 {
            // A nota de uma cobrança cancelada, cobrada de novo, igual (mesmas linhas, emissão e
            // fuso), com um vencimento novo: tem de ser aceita, por mais tempo que tenha passado.
            let canceladas: std::vec::Vec<usize> = (0..notas.len())
                .filter(|&i| t.cobranca(notas[i].0).estado == Estado::Cancelada)
                .filter(|&i| !notas.iter().any(|o| o.3 == notas[i].3 && o.0 > notas[i].0))
                .collect();
            if !canceladas.is_empty() {
                let (_, f, c, nfe, emissao, fuso, linhas) = notas[canceladas[s.ate(canceladas.len() as u64) as usize]].clone();
                let venc = agora + (1 + s.ate(20)) * DIA;
                let id = t.racha.emitir(&empresas[f], &empresas[c], &nfe, &emissao, &fuso, &venc, &linhas);
                assert_eq!(t.cobranca(id).emissao, emissao, "semente {semente}, passo {passo}");
                cobrancas.push(id);
                cobradas_de_novo += 1;
                notas.push((id, f, c, nfe, emissao, fuso, linhas));
            }
        } else {
            // A liquidação sorteia entre as quitadas, quando há alguma; o resto, entre todas.
            let quitadas: std::vec::Vec<u64> = match escolha {
                3 => cobrancas.iter().copied().filter(|id| t.cobranca(*id).estado == Estado::Quitada).collect(),
                _ => std::vec::Vec::new(),
            };
            let id = match quitadas.is_empty() {
                true => cobrancas[s.ate(cobrancas.len() as u64) as usize],
                false => quitadas[s.ate(quitadas.len() as u64) as usize],
            };
            let c = t.cobranca(id);
            match escolha {
                2 => {
                    let falta = c.total - c.pago;
                    let quantia = if s.ate(2) == 0 { falta } else { 1 + s.ate(falta.max(1) as u64) as i128 };
                    let _ = t.try_pagar(id, quantia);
                }
                3 => {
                    if let Ok(Ok(l)) = t.racha.try_liquidar(&id) {
                        // O livro de créditos, à parte: o fornecedor usa o crédito que tem, até o
                        // imposto da nota, tributo por tributo, e o comprador ganha o imposto inteiro.
                        let f = empresas.iter().position(|e| *e == c.fornecedor).unwrap();
                        let b = empresas.iter().position(|e| *e == c.comprador).unwrap();
                        let usado = (credito[f].0.min(c.cbs), credito[f].1.min(c.ibs));
                        assert_eq!((l.compensado.cbs, l.compensado.ibs), usado, "semente {semente}, passo {passo}");
                        credito[f] = (credito[f].0 - usado.0, credito[f].1 - usado.1);
                        credito[b] = (credito[b].0 + c.cbs, credito[b].1 + c.ibs);
                    }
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
        assert_eq!(t.real.balance(&t.racha.address), guardado, "semente {semente}, passo {passo}");
        // A apuração tem, para cada empresa, o crédito calculado à parte; e o crédito de todas é o
        // imposto que chegou à Receita (CBS) e ao Comitê Gestor (IBS): cada crédito lançado ao
        // comprador saiu de um imposto recolhido ou compensado do fornecedor.
        for (e, esperado) in empresas.iter().zip(credito.iter()) {
            assert_eq!(t.creditos(e), *esperado, "semente {semente}, passo {passo}");
        }
        let soma = credito.iter().fold((0, 0), |a, c| (a.0 + c.0, a.1 + c.1));
        assert_eq!(soma, (t.real.balance(&t.rfb), t.real.balance(&t.cgibs)), "semente {semente}, passo {passo}");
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
    // Notas de várias linhas, notas fora do fuso de Brasília e notas canceladas cobradas de novo.
    assert!(de_varias_linhas > 0 && fora_de_brasilia > 0 && cobradas_de_novo > 0, "semente {semente}: {de_varias_linhas}, {fora_de_brasilia}, {cobradas_de_novo}");
}

#[test]
fn itens_declarados_a_mais_nao_zeram_o_imposto() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let venc = AGORA + DIA;
    // Um item de R$ 1.010 (CBS 9,09 e IBS 1,01) declarado como 990 itens sem imposto: cada item
    // tem o valor dele, e o imposto de cada um é conferido.
    let sem_imposto = Linha { categoria: Categoria::Padrao, valor_item: 1010 * UM, itens: 990, cbs_item: 0, ibs_uf_item: 0, ibs_mun_item: 0 };
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &venc, &vec![&t.env, sem_imposto]);
    assert_eq!(r, Err(Ok(Erro::ImpostoDivergente)));
    // Com o imposto de cada item, a quantidade multiplica o valor e o imposto da nota.
    let certo = t.itens(990, 1010 * UM, Categoria::Padrao, 2026);
    let id = t.racha.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &venc, &vec![&t.env, certo]);
    let c = t.cobranca(id);
    assert_eq!((c.valor, c.cbs, c.ibs), (999_900 * UM, 899_910 * UM / 100, 99_990 * UM / 100));
}

#[test]
fn nota_cancelada_depois_de_90_dias_volta_com_a_mesma_data() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(2000 * UM));
    let linhas = vec![&t.env, t.linha(500 * UM, Categoria::Padrao, AGORA)];
    // A nota é de dois dias antes da primeira cobrança.
    t.env.ledger().set_timestamp(AGORA + 2 * DIA);
    let id = t.racha.emitir(&forn, &comp, &t.nfe(5), &AGORA, &BRASILIA, &(AGORA + 120 * DIA), &linhas);
    t.pagar(id, 200 * UM);
    // 121 dias depois da nota (fora da janela de 90 dias), o fornecedor cancela e cobra de novo.
    t.env.ledger().set_timestamp(AGORA + 121 * DIA);
    t.racha.cancelar(&id, &forn);
    let venc = AGORA + 150 * DIA;
    // Com outra data de emissão, não (nem com a da primeira cobrança): a nota é a mesma.
    for outra in [AGORA + DIA, AGORA + 2 * DIA] {
        let r = t.racha.try_emitir(&forn, &comp, &t.nfe(5), &outra, &BRASILIA, &venc, &linhas);
        assert_eq!(r, Err(Ok(Erro::NotaDiferente)));
    }
    let nova = t.racha.emitir(&forn, &comp, &t.nfe(5), &AGORA, &BRASILIA, &venc, &linhas);
    let c = t.cobranca(nova);
    assert_eq!((c.emissao, c.fuso, c.vigencia, c.cbs), (AGORA, BRASILIA, 2026, 45 * UM / 10));
    // Uma nota nova, nunca cobrada, segue a janela de 90 dias.
    let r = t.racha.try_emitir(&forn, &comp, &t.nfe(6), &AGORA, &BRASILIA, &venc, &linhas);
    assert_eq!(r, Err(Ok(Erro::EmissaoForaDoPrazo)));
}

#[test]
fn nota_cancelada_so_volta_igual() {
    let t = setup();
    t.regras.upgrade(&t.env.deployer().upload_contract_wasm(regras_v2::WASM));
    let (forn, comp, outro) = (t.empresa(0), t.empresa(0), t.empresa(0));
    // Uma cobrança pequena, emitida e cancelada em dezembro de 2026.
    let pequena = vec![&t.env, t.itens(1, UM, Categoria::Padrao, 2026)];
    let id = t.racha.emitir(&forn, &comp, &t.nfe(7), &AGORA, &BRASILIA, &(AGORA + DIA), &pequena);
    t.racha.cancelar(&id, &forn);
    // 300 dias depois, a chave da nota não serve para outra cobrança com as alíquotas de 2026.
    t.env.ledger().set_timestamp(AGORA + 300 * DIA);
    let venc = AGORA + 301 * DIA;
    let emitir = |comprador: &Address, fuso: u32, linhas: &Vec<Linha>| {
        t.racha.try_emitir(&forn, comprador, &t.nfe(7), &AGORA, &fuso, &venc, linhas)
    };
    let grande = vec![&t.env, t.itens(1, 1_000_000 * UM, Categoria::Padrao, 2026)];
    assert_eq!(emitir(&outro, BRASILIA, &grande), Err(Ok(Erro::NotaDiferente)));
    assert_eq!(emitir(&comp, BRASILIA, &grande), Err(Ok(Erro::NotaDiferente)));
    assert_eq!(emitir(&outro, BRASILIA, &pequena), Err(Ok(Erro::NotaDiferente)));
    assert_eq!(emitir(&comp, 4, &pequena), Err(Ok(Erro::NotaDiferente)));
    let duas = vec![&t.env, t.itens(1, UM, Categoria::Padrao, 2026), t.itens(1, UM, Categoria::Zero, 2026)];
    assert_eq!(emitir(&comp, BRASILIA, &duas), Err(Ok(Erro::NotaDiferente)));
    // A mesma nota, com outro vencimento, volta.
    let nova = emitir(&comp, BRASILIA, &pequena).unwrap().unwrap();
    let c = t.cobranca(nova);
    assert_eq!((c.comprador, c.valor, c.vigencia, c.vencimento), (comp, UM, 2026, venc));
}

#[test]
fn o_maximo_de_linhas_cabe_no_limite_de_eventos_da_rede() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    // 50 linhas, cada uma com outro valor e itens nas três categorias: 990 itens no total.
    let categorias = [Categoria::Padrao, Categoria::Reduzida60, Categoria::Zero];
    let mut linhas = Vec::new(&t.env);
    for i in 0..50u32 {
        let itens = if i < 40 { 20 } else { 19 };
        linhas.push_back(t.itens(itens, 1_000_000 * UM + i as i128 * 1_234 * CENTAVO, categorias[i as usize % 3], 2026));
    }
    let id = t.racha.emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &(AGORA + DIA), &linhas);
    // O evento da emissão leva as linhas e fica abaixo do limite da rede (16.384 bytes por
    // transação, tx_max_contract_events_size_bytes da testnet).
    let eventos = t.env.events().all().filter_by_contract(&t.racha.address);
    let tamanho: usize = eventos.events().iter().map(|e| {
        use soroban_sdk::xdr::{Limits, WriteXdr};
        e.to_xdr(Limits::none()).unwrap().len()
    }).sum();
    assert!(tamanho < 16_384, "evento de {tamanho} bytes");
    assert!(tamanho > 8_000, "evento de {tamanho} bytes: as linhas estão nele?");
    assert_eq!(t.cobranca(id).estado, Estado::Aberta);
}

#[test]
fn psp_revogado_pelo_fisco_faz_a_liquidacao_esperar() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(id, 1010 * UM);
    // O fisco revoga o roteador na apuração: a liquidação é recusada e nada se mexe.
    t.apuracao.revogar_psp(&t.racha.address);
    assert_eq!(t.racha.try_liquidar(&id), Err(Ok(Erro::ApuracaoRecusou)));
    assert_eq!(t.cobranca(id).estado, Estado::Quitada);
    assert_eq!((t.real.balance(&t.racha.address), t.real.balance(&forn), t.real.balance(&t.rfb)), (1010 * UM, 0, 0));
    // Autorizado de novo, a mesma cobrança liquida.
    t.apuracao.autorizar_psp(&t.racha.address);
    t.racha.liquidar(&id);
    assert_eq!((t.real.balance(&forn), t.real.balance(&t.rfb), t.real.balance(&t.cgibs)), (1000 * UM, 9 * UM, UM));
}

#[test]
fn regras_que_recusam_por_outro_motivo() {
    let t = setup();
    let falsa = t.env.register(regras_falsa::RegrasFalsa, ());
    let (ativo, _, apuracao_id) = t.ids.clone();
    let outro = RachaClient::new(&t.env, &t.env.register(Racha, (&ativo, &falsa, &apuracao_id, &t.rfb, &t.cgibs)));
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    let linhas = vec![&t.env, t.linha(10 * UM, Categoria::Padrao, AGORA)];
    // Uma recusa das regras que não é a falta do ano não aparece como "ano sem alíquota".
    let r = outro.try_emitir(&forn, &comp, &t.nfe(1), &AGORA, &BRASILIA, &(AGORA + DIA), &linhas);
    assert_eq!(r, Err(Ok(Erro::RegrasRecusaram)));
}

#[test]
fn eventos_do_pagamento_e_do_cancelamento() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(1010 * UM));
    let id = t.emitir(&forn, &comp, 1000 * UM, Categoria::Padrao, 1);
    let eventos = || t.env.events().all().filter_by_contract(&t.racha.address);
    // Cada parte paga publica quanto entrou e quanto a cobrança já tem.
    t.pagar(id, 300 * UM);
    assert_eq!(eventos(), std::vec![Paga { id, quantia: 300 * UM, pago: 300 * UM }.to_xdr(&t.env, &t.racha.address)]);
    t.pagar(id, 200 * UM);
    assert_eq!(eventos(), std::vec![Paga { id, quantia: 200 * UM, pago: 500 * UM }.to_xdr(&t.env, &t.racha.address)]);
    // O cancelamento publica quanto voltou ao comprador.
    t.racha.cancelar(&id, &forn);
    assert_eq!(eventos(), std::vec![Cancelada { id, devolvido: 500 * UM }.to_xdr(&t.env, &t.racha.address)]);
}

#[test]
fn eventos_trazem_a_nota_e_a_liquidacao() {
    let t = setup();
    let (fiacao, confeccao, loja) = (t.empresa(0), t.empresa(1010 * UM), t.empresa(2020 * UM));
    let fio = t.emitir(&fiacao, &confeccao, 1000 * UM, Categoria::Padrao, 1);
    t.pagar(fio, 1010 * UM);
    t.racha.liquidar(&fio);
    // A emissão publica a nota inteira: a data e o fuso da NF-e (que escolhem o ano das
    // alíquotas), o vencimento e as linhas, como o fornecedor os informou.
    let linhas = vec![&t.env, t.linha(2000 * UM, Categoria::Padrao, AGORA)];
    let emissao = AGORA - DIA;
    let id = t.racha.emitir(&confeccao, &loja, &t.nfe(2), &emissao, &4, &(AGORA + DIA), &linhas);
    let emitida = Emitida {
        id,
        fornecedor: confeccao.clone(),
        comprador: loja.clone(),
        nfe: t.nfe(2),
        emissao,
        fuso: 4,
        vencimento: AGORA + DIA,
        vigencia: 2026,
        valor: 2000 * UM,
        cbs: 18 * UM,
        ibs: 2 * UM,
        total: 2020 * UM,
        linhas,
    };
    assert_eq!(t.env.events().all().filter_by_contract(&t.racha.address), std::vec![emitida.to_xdr(&t.env, &t.racha.address)]);
    assert_eq!(t.cobranca(id).fuso, 4);
    // A liquidação publica para onde foi o dinheiro e quanto o crédito da confecção compensou.
    t.pagar(id, 2020 * UM);
    t.racha.liquidar(&id);
    let liquidada = Liquidada { id, fornecedor: 2010 * UM, rfb: 9 * UM, cgibs: UM, compensado_cbs: 9 * UM, compensado_ibs: UM };
    assert_eq!(t.env.events().all().filter_by_contract(&t.racha.address), std::vec![liquidada.to_xdr(&t.env, &t.racha.address)]);
}

#[test]
fn ultima_diz_quantas_cobrancas_o_roteador_emitiu() {
    let t = setup();
    let (forn, comp) = (t.empresa(0), t.empresa(0));
    assert_eq!(t.racha.ultima(), 0);
    t.emitir(&forn, &comp, 10 * UM, Categoria::Padrao, 1);
    t.emitir(&forn, &comp, 10 * UM, Categoria::Padrao, 2);
    // Uma emissão recusada não conta.
    assert_eq!(t.try_emitir_com(&forn, &comp, &(10 * UM), &Categoria::Padrao, &t.nfe(2), &(AGORA + DIA)), Err(Erro::NfeRepetida));
    assert_eq!(t.racha.ultima(), 2);
}
