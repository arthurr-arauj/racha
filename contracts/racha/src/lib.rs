#![no_std]
//! Roteador de pagamentos de um PSP com o split payment da CBS e do IBS (LC 214/2025, arts. 31 a 35).
//!
//! O fornecedor emite a cobrança de uma nota fiscal: a data e o fuso da emissão e os itens, em
//! linhas de itens com o mesmo valor e a mesma categoria, cada uma com a CBS, o IBS estadual e o
//! IBS municipal destacados em cada item. O roteador confere item a item com as alíquotas do ano
//! da nota no contrato `regras` (no máximo meio centavo de diferença, o arredondamento da NF-e) e
//! grava os totais na cobrança. O comprador paga em uma ou mais partes, em TREAL, e o dinheiro fica guardado aqui até a cobrança ser quitada. Na
//! liquidação, que qualquer um pode pedir, o roteador consulta o contrato `apuracao`: o crédito
//! do fornecedor extingue parte do imposto, e só o que sobra vai à Receita (CBS) e ao Comitê
//! Gestor (IBS); o fornecedor recebe o valor da nota mais o que foi compensado. Tudo numa
//! transação só: se qualquer transferência falhar, nada acontece e a cobrança continua quitada.
//!
//! Estados: Aberta, Parcial, Quitada, Liquidada, Cancelada. O vencimento fica a no máximo 180
//! dias da emissão da cobrança (não da NF-e), e o comprador paga até ele. O fornecedor pode cancelar antes da liquidação.
//! O comprador cancela uma cobrança aberta ou parcial depois do vencimento, e uma quitada que
//! ninguém liquidou em 7 dias (por exemplo, com o fornecedor sem autorização do emissor), seja
//! qual for o vencimento. O cancelamento devolve o que foi pago. Cada fornecedor tem uma cobrança
//! por nota (hash da chave de acesso); depois de cancelada, a nota fica livre para uma cobrança
//! nova da mesma nota: mesma data, mesmo comprador e mesmas linhas, com outro vencimento.

use soroban_sdk::{
    contract, contractclient, contracterror, contractevent, contractimpl, contracttype, token, xdr::ToXdr, Address, BytesN,
    Env, Vec,
};

const DIA: u32 = 17_280;
const RENOVAR_ATE: u32 = 60 * DIA;
const RENOVAR_ABAIXO_DE: u32 = RENOVAR_ATE - 30 * DIA;
const MILHAO: i128 = 1_000_000;
/// R$ 0,01 em stroops do TREAL (7 casas): a precisão dos valores e do imposto na NF-e.
const CENTAVO: i128 = 100_000;
/// A NF-e arredonda o imposto de cada item ao centavo mais próximo: no máximo meio centavo de
/// diferença em cada item.
const MEIO_CENTAVO: i128 = 50_000;
/// Uma NF-e tem no máximo 990 itens. Uma cobrança tem no máximo 50 linhas (valores distintos de
/// item), o que deixa o evento da emissão abaixo do limite de 16 KB da rede.
const MAX_ITENS: u32 = 990;
const MAX_LINHAS: u32 = 50;
/// A cobrança tem de ser emitida em até 90 dias depois da nota.
const PRAZO_EMISSAO: u64 = 90 * 86_400;
/// Folga de relógio para a data de emissão: o horário do ledger fica alguns segundos atrás do da
/// NF-e, e uma cobrança emitida logo depois da nota não pode parecer "do futuro".
const FOLGA_RELOGIO: u64 = 10 * 60;
/// Código do erro `AnoSemAliquota` no contrato de regras.
const ANO_SEM_ALIQUOTA_NAS_REGRAS: u32 = 1;
/// Fusos do Brasil, em horas atrás do UTC, como no campo dhEmi da NF-e: 2 em Fernando de
/// Noronha, 3 em Brasília, 4 no Amazonas e em Mato Grosso, 5 no Acre.
const FUSO_MINIMO: u32 = 2;
const FUSO_MAXIMO: u32 = 5;
/// Prazo que o fornecedor (ou qualquer um) tem para liquidar uma cobrança quitada antes que o
/// comprador possa desfazê-la.
const PRAZO_LIQUIDACAO: u64 = 7 * 86_400;
/// Vencimento mais distante aceito na emissão: o dinheiro de um pagamento parcial não fica
/// preso por mais que isso.
const PRAZO_MAXIMO: u64 = 180 * 86_400;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Erro {
    /// Valor ou imposto negativo, zero (o valor), fora dos centavos inteiros ou acima do que uma
    /// conta Stellar guarda (i64), contando o imposto; ou linhas e itens além dos limites.
    ValorInvalido = 1,
    /// Já existe cobrança em aberto, quitada ou liquidada para esta nota fiscal.
    NfeRepetida = 2,
    CobrancaInexistente = 3,
    /// A operação não vale no estado atual da cobrança.
    EstadoInvalido = 4,
    /// O pagamento passaria do total da cobrança.
    AcimaDoTotal = 5,
    /// Quem pediu o cancelamento não é o fornecedor nem o comprador.
    NaoAutorizado = 6,
    /// O comprador só cancela uma cobrança aberta ou parcial depois do vencimento.
    AntesDoVencimento = 7,
    MesmaEmpresa = 8,
    VencimentoPassado = 9,
    /// O ativo recusou o pagamento (sem saldo, ou comprador sem autorização do emissor).
    PagamentoRecusado = 10,
    /// O ativo recusou uma transferência da liquidação ou do cancelamento (destino sem
    /// autorização do emissor): nada foi feito, e dá para tentar de novo depois.
    TransferenciaRecusada = 11,
    /// O sistema de apuração recusou a operação (por exemplo, PSP não autorizado).
    ApuracaoRecusou = 12,
    /// A cobrança quitada ainda está no prazo de liquidação (7 dias depois da quitação).
    LiquidacaoNoPrazo = 13,
    /// Vencimento a mais de 180 dias da emissão da cobrança.
    VencimentoDistante = 14,
    /// O fornecedor ou a nota informados no pagamento não são os da cobrança.
    CobrancaDiferente = 15,
    /// O imposto destacado num item difere do calculado pela alíquota em mais de meio centavo
    /// (o arredondamento da NF-e).
    ImpostoDivergente = 16,
    /// A nota é do futuro (mais de 10 minutos à frente do ledger) ou de mais de 90 dias atrás.
    EmissaoForaDoPrazo = 17,
    /// O contrato de regras não tem alíquotas para o ano da nota.
    AnoSemAliquota = 18,
    /// O contrato de regras recusou a consulta por outro motivo.
    RegrasRecusaram = 19,
    /// A nota, já cobrada antes (e cancelada), volta diferente: outra data de emissão, outro
    /// fuso, outro comprador ou outras linhas.
    NotaDiferente = 20,
    /// O fuso da nota não é um dos do Brasil (2 a 5 horas atrás do UTC).
    FusoInvalido = 21,
}

/// O que o roteador guarda sobre cada nota de cada fornecedor: a última cobrança dela, a data de
/// emissão, o hash do conteúdo com que foi cobrada (comprador, fuso e linhas) e se ela está livre
/// (a cobrança foi cancelada).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndiceNota {
    pub cobranca: u64,
    pub emissao: u64,
    pub conteudo: BytesN<32>,
    pub livre: bool,
}

// Tipos e interfaces dos outros dois contratos (iguais aos de `regras` e `apuracao`).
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
    pub ibs_uf_ppm: u32,
    pub ibs_mun_ppm: u32,
}

#[contracttype]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Tributos {
    pub cbs: i128,
    pub ibs: i128,
}

#[allow(dead_code)]
#[contractclient(name = "RegrasClient")]
trait Regras {
    fn aliquotas(env: Env, categoria: Categoria, ano: u32) -> Aliquotas;
    fn vigencia(env: Env) -> u32;
}

/// Uma linha da cobrança: os itens da nota com o mesmo valor e a mesma categoria. A NF-e calcula
/// e arredonda o imposto de cada item, e o roteador confere cada um.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Linha {
    pub categoria: Categoria,
    /// Valor de cada item (a base de cálculo dele na NF-e, em centavos inteiros), sem o IBS e a CBS.
    pub valor_item: i128,
    /// Quantos itens da nota têm esse valor e essa categoria.
    pub itens: u32,
    /// CBS, IBS estadual e IBS municipal destacados em cada item (em centavos inteiros).
    pub cbs_item: i128,
    pub ibs_uf_item: i128,
    pub ibs_mun_item: i128,
}

#[allow(dead_code)]
#[contractclient(name = "ApuracaoClient")]
trait Apuracao {
    fn extinguir(env: Env, psp: Address, fornecedor: Address, comprador: Address, cbs: i128, ibs: i128) -> Tributos;
}

#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Estado {
    Aberta,
    Parcial,
    Quitada,
    Liquidada,
    Cancelada,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cobranca {
    pub fornecedor: Address,
    pub comprador: Address,
    /// Valor da operação (soma das linhas), sem o IBS e a CBS (que são cobrados "por fora").
    pub valor: i128,
    /// Hash da chave de acesso da NF-e.
    pub nfe: BytesN<32>,
    /// Emissão da NF-e (segundos Unix).
    pub emissao: u64,
    /// Fuso da emissão, em horas atrás do UTC (o do campo dhEmi da NF-e).
    pub fuso: u32,
    /// Segundos do ledger.
    pub vencimento: u64,
    pub cbs: i128,
    pub ibs: i128,
    pub total: i128,
    pub pago: i128,
    pub estado: Estado,
    /// Ano da nota, o das alíquotas usadas na conferência.
    pub vigencia: u32,
    /// Quando a cobrança ficou quitada (segundos do ledger; 0 antes disso).
    pub quitada_em: u64,
}

/// Para onde foi o dinheiro de uma liquidação.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Liquidacao {
    pub fornecedor: i128,
    pub rfb: i128,
    pub cgibs: i128,
    pub compensado: Tributos,
}

#[contracttype]
enum Chave {
    Ativo,
    Regras,
    Apuracao,
    Rfb,
    Cgibs,
    Contador,
    Cobranca(u64),
    Nfe(Address, BytesN<32>),
}

#[contractevent]
pub struct Emitida {
    #[topic]
    pub id: u64,
    pub fornecedor: Address,
    pub comprador: Address,
    pub nfe: BytesN<32>,
    /// A data e o fuso da emissão da NF-e, como o fornecedor os informou: escolhem o ano das
    /// alíquotas (`vigencia`), e o fisco os confere com o dhEmi da nota autorizada.
    pub emissao: u64,
    pub fuso: u32,
    pub vencimento: u64,
    pub vigencia: u32,
    pub valor: i128,
    pub cbs: i128,
    pub ibs: i128,
    pub total: i128,
    /// As linhas da nota, como o fornecedor as informou (para a auditoria do fisco).
    pub linhas: Vec<Linha>,
}

#[contractevent]
pub struct Paga {
    #[topic]
    pub id: u64,
    pub quantia: i128,
    pub pago: i128,
}

#[contractevent]
pub struct Liquidada {
    #[topic]
    pub id: u64,
    pub fornecedor: i128,
    pub rfb: i128,
    pub cgibs: i128,
    pub compensado_cbs: i128,
    pub compensado_ibs: i128,
}

#[contractevent]
pub struct Cancelada {
    #[topic]
    pub id: u64,
    pub devolvido: i128,
}

/// Ano civil de um instante (segundos Unix) no fuso da nota (horas atrás do UTC): o ano da nota
/// fiscal. Algoritmo "civil from days" de Howard Hinnant, em inteiros.
fn ano_da_nota(instante: u64, fuso: u32) -> u32 {
    let dias = (instante.saturating_sub(fuso as u64 * 3_600) / 86_400) as i64 + 719_468;
    let era = dias.div_euclid(146_097);
    let dia_da_era = dias.rem_euclid(146_097);
    let ano_da_era = (dia_da_era - dia_da_era / 1_460 + dia_da_era / 36_524 - dia_da_era / 146_096) / 365;
    let dia_do_ano = dia_da_era - (365 * ano_da_era + ano_da_era / 4 - ano_da_era / 100);
    let mes_desde_marco = (5 * dia_do_ano + 2) / 153;
    let janeiro_ou_fevereiro = mes_desde_marco >= 10;
    (ano_da_era + era * 400 + janeiro_ou_fevereiro as i64) as u32
}

fn endereco(env: &Env, chave: &Chave) -> Address {
    env.storage().instance().get(chave).expect("roteador sem ligação")
}

fn ler(env: &Env, id: u64) -> Result<Cobranca, Erro> {
    env.storage().persistent().get(&Chave::Cobranca(id)).ok_or(Erro::CobrancaInexistente)
}

/// Grava a cobrança e renova o prazo de vida dela e o do índice da nota. No cancelamento, a nota
/// fica livre para uma cobrança nova da mesma nota (mesma data e mesmo conteúdo).
fn guardar(env: &Env, id: u64, c: &Cobranca) {
    let s = env.storage().persistent();
    let chave = Chave::Cobranca(id);
    s.set(&chave, c);
    s.extend_ttl(&chave, RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    let nota = Chave::Nfe(c.fornecedor.clone(), c.nfe.clone());
    if c.estado == Estado::Cancelada {
        if let Some(mut i) = s.get::<_, IndiceNota>(&nota) {
            i.livre = true;
            s.set(&nota, &i);
        }
    }
    s.extend_ttl(&nota, RENOVAR_ABAIXO_DE, RENOVAR_ATE);
}

/// O imposto destacado em um item (`destacado`) é o calculado pela alíquota (`ppm`, em partes por
/// milhão) sobre o valor do item, arredondado ao centavo: no máximo meio centavo de diferença.
/// Conta em inteiros, sem arredondar o calculado.
fn confere_item(valor_item: i128, ppm: u32, destacado: i128) -> bool {
    (destacado * MILHAO - valor_item * ppm as i128).abs() <= MEIO_CENTAVO * MILHAO
}

/// Valor em centavos inteiros e dentro do que uma conta Stellar guarda (i64).
fn em_centavos(valor: i128) -> bool {
    valor >= 0 && valor <= i64::MAX as i128 && valor % CENTAVO == 0
}

/// Transfere do roteador para `para`; zero não gera chamada.
fn enviar(env: &Env, ativo: &token::Client, para: &Address, quantia: i128) -> Result<(), Erro> {
    if quantia == 0 {
        return Ok(());
    }
    match ativo.try_transfer(&env.current_contract_address(), para, &quantia) {
        Ok(Ok(())) => Ok(()),
        _ => Err(Erro::TransferenciaRecusada),
    }
}

#[contract]
pub struct Racha;

#[contractimpl]
impl Racha {
    /// `ativo`: o SAC do TREAL. `regras` e `apuracao`: os outros dois contratos.
    /// `rfb` e `cgibs`: quem recebe a CBS e o IBS.
    pub fn __constructor(env: Env, ativo: Address, regras: Address, apuracao: Address, rfb: Address, cgibs: Address) {
        let s = env.storage().instance();
        s.set(&Chave::Ativo, &ativo);
        s.set(&Chave::Regras, &regras);
        s.set(&Chave::Apuracao, &apuracao);
        s.set(&Chave::Rfb, &rfb);
        s.set(&Chave::Cgibs, &cgibs);
        s.set(&Chave::Contador, &0u64);
        s.extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    /// O fornecedor emite a cobrança de uma nota: o hash da chave de acesso, a data de emissão, o
    /// fuso dela (horas atrás do UTC, como no dhEmi da NF-e) e as linhas (os itens com o mesmo
    /// valor e a mesma categoria, com a CBS, o IBS estadual e o IBS municipal destacados em cada
    /// item). Quem origina a transação informa ao PSP os valores dos tributos (LC 214/2025, art.
    /// 32, §1º, II). O roteador confere cada item com as alíquotas do ano da nota, no fuso dela: no
    /// máximo meio centavo de diferença, o arredondamento da NF-e. A nota tem de ser de até 90 dias
    /// atrás (com 10 minutos de folga de relógio para a frente); uma nota cancelada volta só igual.
    /// Quem paga não escolhe a categoria nem o imposto. Devolve o número da cobrança.
    pub fn emitir(
        env: Env,
        fornecedor: Address,
        comprador: Address,
        nfe: BytesN<32>,
        emissao: u64,
        fuso: u32,
        vencimento: u64,
        linhas: Vec<Linha>,
    ) -> Result<u64, Erro> {
        fornecedor.require_auth();
        if fornecedor == comprador {
            return Err(Erro::MesmaEmpresa);
        }
        if linhas.is_empty() || linhas.len() > MAX_LINHAS {
            return Err(Erro::ValorInvalido);
        }
        if !(FUSO_MINIMO..=FUSO_MAXIMO).contains(&fuso) {
            return Err(Erro::FusoInvalido);
        }
        let agora = env.ledger().timestamp();
        if vencimento <= agora {
            return Err(Erro::VencimentoPassado);
        }
        if vencimento - agora > PRAZO_MAXIMO {
            return Err(Erro::VencimentoDistante);
        }
        // Uma nota cancelada volta sem a janela de 90 dias (ela foi aceita dentro da janela na
        // primeira cobrança), mas só igual: mesma data, mesmo fuso, mesmo comprador, mesmas linhas.
        let conteudo: BytesN<32> = env.crypto().sha256(&(comprador.clone(), fuso, linhas.clone()).to_xdr(&env)).into();
        let chave_nfe = Chave::Nfe(fornecedor.clone(), nfe.clone());
        match env.storage().persistent().get::<_, IndiceNota>(&chave_nfe) {
            Some(i) if !i.livre => return Err(Erro::NfeRepetida),
            Some(i) if i.emissao != emissao || i.conteudo != conteudo => return Err(Erro::NotaDiferente),
            Some(_) => {}
            None => {
                if emissao > agora + FOLGA_RELOGIO || agora.saturating_sub(emissao) > PRAZO_EMISSAO {
                    return Err(Erro::EmissaoForaDoPrazo);
                }
            }
        }
        let ano = ano_da_nota(emissao, fuso);
        let regras = RegrasClient::new(&env, &endereco(&env, &Chave::Regras));
        // As alíquotas de cada categoria, consultadas uma vez só.
        let mut tabela: [Option<Aliquotas>; 3] = [None; 3];
        let (mut valor, mut cbs, mut ibs, mut itens) = (0i128, 0i128, 0i128, 0u32);
        for l in linhas.iter() {
            if l.valor_item == 0
                || !em_centavos(l.valor_item)
                || !em_centavos(l.cbs_item)
                || !em_centavos(l.ibs_uf_item)
                || !em_centavos(l.ibs_mun_item)
                || l.itens == 0
                || l.itens > MAX_ITENS
            {
                return Err(Erro::ValorInvalido);
            }
            let posicao = l.categoria as usize;
            let a = match tabela[posicao] {
                Some(a) => a,
                None => {
                    let a = match regras.try_aliquotas(&l.categoria, &ano) {
                        Ok(Ok(a)) => a,
                        Err(Ok(e)) if e == soroban_sdk::Error::from_contract_error(ANO_SEM_ALIQUOTA_NAS_REGRAS) => {
                            return Err(Erro::AnoSemAliquota)
                        }
                        _ => return Err(Erro::RegrasRecusaram),
                    };
                    tabela[posicao] = Some(a);
                    a
                }
            };
            if !confere_item(l.valor_item, a.cbs_ppm, l.cbs_item)
                || !confere_item(l.valor_item, a.ibs_uf_ppm, l.ibs_uf_item)
                || !confere_item(l.valor_item, a.ibs_mun_ppm, l.ibs_mun_item)
            {
                return Err(Erro::ImpostoDivergente);
            }
            let n = l.itens as i128;
            valor += l.valor_item * n;
            cbs += l.cbs_item * n;
            ibs += (l.ibs_uf_item + l.ibs_mun_item) * n;
            itens += l.itens;
        }
        let total = valor + cbs + ibs;
        if itens > MAX_ITENS || total > i64::MAX as i128 {
            return Err(Erro::ValorInvalido);
        }
        let id: u64 = env.storage().instance().get::<_, u64>(&Chave::Contador).unwrap_or(0) + 1;
        env.storage().instance().set(&Chave::Contador, &id);
        let c = Cobranca {
            fornecedor: fornecedor.clone(),
            comprador: comprador.clone(),
            valor,
            nfe: nfe.clone(),
            emissao,
            fuso,
            vencimento,
            cbs,
            ibs,
            total,
            pago: 0,
            estado: Estado::Aberta,
            vigencia: ano,
            quitada_em: 0,
        };
        env.storage().persistent().set(&chave_nfe, &IndiceNota { cobranca: id, emissao, conteudo, livre: false });
        guardar(&env, id, &c);
        Emitida { id, fornecedor, comprador, nfe, emissao, fuso, vencimento, vigencia: ano, valor, cbs, ibs, total, linhas }.publish(&env);
        Ok(id)
    }

    /// O comprador paga `quantia` da cobrança `id`; o dinheiro fica guardado no roteador. Ele
    /// informa também o fornecedor e a nota: a assinatura dele diz a quem e o que está pagando, e
    /// o número de outra cobrança não passa no lugar desta.
    pub fn pagar(env: Env, id: u64, fornecedor: Address, nfe: BytesN<32>, quantia: i128) -> Result<Estado, Erro> {
        let mut c = ler(&env, id)?;
        if c.fornecedor != fornecedor || c.nfe != nfe {
            return Err(Erro::CobrancaDiferente);
        }
        if !matches!(c.estado, Estado::Aberta | Estado::Parcial) {
            return Err(Erro::EstadoInvalido);
        }
        c.comprador.require_auth();
        if quantia <= 0 {
            return Err(Erro::ValorInvalido);
        }
        if env.ledger().timestamp() > c.vencimento {
            return Err(Erro::VencimentoPassado);
        }
        let pago = c.pago.checked_add(quantia).filter(|p| *p <= c.total).ok_or(Erro::AcimaDoTotal)?;
        let ativo = token::Client::new(&env, &endereco(&env, &Chave::Ativo));
        if !matches!(ativo.try_transfer(&c.comprador, &env.current_contract_address(), &quantia), Ok(Ok(()))) {
            return Err(Erro::PagamentoRecusado);
        }
        c.pago = pago;
        if c.pago == c.total {
            c.estado = Estado::Quitada;
            c.quitada_em = env.ledger().timestamp();
        } else {
            c.estado = Estado::Parcial;
        }
        guardar(&env, id, &c);
        Paga { id, quantia, pago: c.pago }.publish(&env);
        Ok(c.estado)
    }

    /// Liquida uma cobrança quitada: compensa o crédito do fornecedor na apuração e divide o
    /// dinheiro entre o fornecedor, a Receita e o Comitê Gestor. Qualquer um pode pedir.
    pub fn liquidar(env: Env, id: u64) -> Result<Liquidacao, Erro> {
        let mut c = ler(&env, id)?;
        if c.estado != Estado::Quitada {
            return Err(Erro::EstadoInvalido);
        }
        let apuracao = ApuracaoClient::new(&env, &endereco(&env, &Chave::Apuracao));
        let compensado = match apuracao.try_extinguir(
            &env.current_contract_address(),
            &c.fornecedor,
            &c.comprador,
            &c.cbs,
            &c.ibs,
        ) {
            Ok(Ok(t)) => t,
            _ => return Err(Erro::ApuracaoRecusou),
        };
        // A compensação vai de zero ao imposto da nota; fora disso, a apuração está errada e
        // nada é pago.
        if !(0..=c.cbs).contains(&compensado.cbs) || !(0..=c.ibs).contains(&compensado.ibs) {
            return Err(Erro::ApuracaoRecusou);
        }
        let l = Liquidacao {
            fornecedor: c.valor + compensado.cbs + compensado.ibs,
            rfb: c.cbs - compensado.cbs,
            cgibs: c.ibs - compensado.ibs,
            compensado,
        };
        c.estado = Estado::Liquidada;
        guardar(&env, id, &c);
        let ativo = token::Client::new(&env, &endereco(&env, &Chave::Ativo));
        enviar(&env, &ativo, &c.fornecedor, l.fornecedor)?;
        enviar(&env, &ativo, &endereco(&env, &Chave::Rfb), l.rfb)?;
        enviar(&env, &ativo, &endereco(&env, &Chave::Cgibs), l.cgibs)?;
        Liquidada {
            id,
            fornecedor: l.fornecedor,
            rfb: l.rfb,
            cgibs: l.cgibs,
            compensado_cbs: compensado.cbs,
            compensado_ibs: compensado.ibs,
        }
        .publish(&env);
        Ok(l)
    }

    /// Cancela a cobrança e devolve ao comprador o que ele pagou. `quem` é o fornecedor (a
    /// qualquer momento antes da liquidação) ou o comprador (aberta ou parcial: depois do
    /// vencimento; quitada: 7 dias depois da quitação). A nota fica livre para uma cobrança nova.
    /// Se a devolução falhar (comprador suspenso pelo emissor), nada muda.
    pub fn cancelar(env: Env, id: u64, quem: Address) -> Result<i128, Erro> {
        quem.require_auth();
        let mut c = ler(&env, id)?;
        if !matches!(c.estado, Estado::Aberta | Estado::Parcial | Estado::Quitada) {
            return Err(Erro::EstadoInvalido);
        }
        if quem == c.comprador {
            let agora = env.ledger().timestamp();
            if c.estado == Estado::Quitada {
                if agora <= c.quitada_em + PRAZO_LIQUIDACAO {
                    return Err(Erro::LiquidacaoNoPrazo);
                }
            } else if agora <= c.vencimento {
                return Err(Erro::AntesDoVencimento);
            }
        } else if quem != c.fornecedor {
            return Err(Erro::NaoAutorizado);
        }
        let devolvido = c.pago;
        c.pago = 0;
        c.estado = Estado::Cancelada;
        guardar(&env, id, &c);
        let ativo = token::Client::new(&env, &endereco(&env, &Chave::Ativo));
        enviar(&env, &ativo, &c.comprador, devolvido)?;
        Cancelada { id, devolvido }.publish(&env);
        Ok(devolvido)
    }

    /// Renova o prazo de vida do roteador: a instância e, com ela, o código (o WASM, que é o que
    /// pesa). Qualquer um pode chamar; o PSP roda isso num job periódico (scripts/renovar.sh),
    /// para que nenhuma operação de cliente pague a renovação.
    pub fn renovar(env: Env) {
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    pub fn cobranca(env: Env, id: u64) -> Option<Cobranca> {
        env.storage().persistent().get(&Chave::Cobranca(id))
    }

    /// Número da última cobrança emitida (0 antes da primeira): o painel do PSP lê as mais recentes.
    pub fn ultima(env: Env) -> u64 {
        env.storage().instance().get(&Chave::Contador).unwrap_or(0)
    }

    /// O roteador está ligado exatamente a este ativo, a estas regras, a esta apuração e a
    /// estes destinos do imposto? (Leitura do `ctg smoke`.)
    pub fn ligado(env: Env, ativo: Address, regras: Address, apuracao: Address, rfb: Address, cgibs: Address) -> bool {
        endereco(&env, &Chave::Ativo) == ativo
            && endereco(&env, &Chave::Regras) == regras
            && endereco(&env, &Chave::Apuracao) == apuracao
            && endereco(&env, &Chave::Rfb) == rfb
            && endereco(&env, &Chave::Cgibs) == cgibs
    }
}

mod test;
