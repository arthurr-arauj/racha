#![no_std]
//! Sistema de apuração da CBS e do IBS: o papel da Receita Federal e do Comitê Gestor.
//!
//! Guarda o crédito de cada empresa e é consultado pelo PSP na liquidação de cada pagamento
//! (procedimento padrão do split payment, LC 214/2025, art. 32). Na consulta, o crédito que o
//! fornecedor já tem extingue parte do imposto da nota, e o PSP retém só a diferença entre o
//! imposto destacado e o que foi extinto (art. 32, §3º). Usar na hora todo o crédito disponível
//! é uma premissa deste protótipo, não uma regra da lei (docs/CONFORMIDADE.md). O comprador ganha
//! como crédito o imposto inteiro da nota, porque o débito foi extinto (art. 47). O crédito de CBS só
//! abate CBS e o de IBS só abate IBS. Só PSPs autorizados pelo fisco lançam operações aqui.

use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, Address, Env};

const DIA: u32 = 17_280;
const RENOVAR_ATE: u32 = 60 * DIA;
const RENOVAR_ABAIXO_DE: u32 = RENOVAR_ATE - 30 * DIA;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Erro {
    /// Quem lançou a operação não é um PSP autorizado pelo fisco.
    PspNaoAutorizado = 1,
    /// Imposto negativo.
    ValorInvalido = 2,
    /// Fornecedor e comprador são a mesma empresa.
    MesmaEmpresa = 3,
}

/// Valores de CBS e de IBS, no stroop do ativo de pagamento.
#[contracttype]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Tributos {
    pub cbs: i128,
    pub ibs: i128,
}

#[contracttype]
pub(crate) enum Chave {
    Admin,
    Psp(Address),
    Creditos(Address),
}

#[contractevent]
pub struct PspAutorizado {
    #[topic]
    pub psp: Address,
}

#[contractevent]
pub struct PspRevogado {
    #[topic]
    pub psp: Address,
}

/// Parte do imposto de uma nota extinta com o crédito do fornecedor.
#[contractevent]
pub struct Compensado {
    #[topic]
    pub fornecedor: Address,
    pub cbs: i128,
    pub ibs: i128,
}

/// Crédito do comprador, nascido da extinção do imposto da nota.
#[contractevent]
pub struct CreditoApropriado {
    #[topic]
    pub empresa: Address,
    pub cbs: i128,
    pub ibs: i128,
}

#[contract]
pub struct Apuracao;

/// Grava o crédito de uma empresa. Um crédito que se esgota continua gravado, zerado: apagar a
/// entrada não devolve aluguel, e a próxima compra da empresa pagaria a criação de novo.
fn guardar_creditos(env: &Env, empresa: &Address, valor: &Tributos) {
    let chave = Chave::Creditos(empresa.clone());
    env.storage().persistent().set(&chave, valor);
    env.storage().persistent().extend_ttl(&chave, RENOVAR_ABAIXO_DE, RENOVAR_ATE);
}

#[contractimpl]
impl Apuracao {
    /// `admin`: o fisco, que autoriza os PSPs.
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&Chave::Admin, &admin);
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&Chave::Admin).expect("sem admin")
    }

    /// Autoriza um PSP a lançar operações. Só o fisco; repetir não muda nada.
    pub fn autorizar_psp(env: Env, psp: Address) {
        Self::admin(env.clone()).require_auth();
        let chave = Chave::Psp(psp.clone());
        env.storage().persistent().set(&chave, &true);
        env.storage().persistent().extend_ttl(&chave, RENOVAR_ABAIXO_DE, RENOVAR_ATE);
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
        PspAutorizado { psp }.publish(&env);
    }

    /// Tira a autorização de um PSP: ele não lança mais nada. Só o fisco.
    pub fn revogar_psp(env: Env, psp: Address) {
        Self::admin(env.clone()).require_auth();
        env.storage().persistent().remove(&Chave::Psp(psp.clone()));
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
        PspRevogado { psp }.publish(&env);
    }

    /// Passa a administração a `novo`. Assinam o fisco atual e o novo.
    pub fn trocar_admin(env: Env, novo: Address) {
        Self::admin(env.clone()).require_auth();
        novo.require_auth();
        env.storage().instance().set(&Chave::Admin, &novo);
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    /// Renova o prazo de vida da apuração (a instância e o código). Qualquer um pode chamar; o
    /// fisco roda isso num job periódico (scripts/renovar.sh), para que nenhuma liquidação pague a
    /// renovação.
    pub fn renovar(env: Env) {
        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);
    }

    pub fn e_psp(env: Env, psp: Address) -> bool {
        env.storage().persistent().get(&Chave::Psp(psp)).unwrap_or(false)
    }

    pub fn creditos(env: Env, empresa: Address) -> Tributos {
        env.storage().persistent().get(&Chave::Creditos(empresa)).unwrap_or_default()
    }

    /// Lança a liquidação de uma nota com `cbs` e `ibs` de imposto: usa o crédito do
    /// fornecedor para extinguir o que der e devolve quanto foi compensado; o comprador fica
    /// com o imposto inteiro da nota como crédito. Só o próprio PSP, se autorizado.
    pub fn extinguir(
        env: Env,
        psp: Address,
        fornecedor: Address,
        comprador: Address,
        cbs: i128,
        ibs: i128,
    ) -> Result<Tributos, Erro> {
        psp.require_auth();
        if !Self::e_psp(env.clone(), psp.clone()) {
            return Err(Erro::PspNaoAutorizado);
        }
        if cbs < 0 || ibs < 0 {
            return Err(Erro::ValorInvalido);
        }
        if fornecedor == comprador {
            return Err(Erro::MesmaEmpresa);
        }
        // A autorização do PSP vive enquanto ele opera.
        env.storage().persistent().extend_ttl(&Chave::Psp(psp), RENOVAR_ABAIXO_DE, RENOVAR_ATE);
        let mut do_fornecedor = Self::creditos(env.clone(), fornecedor.clone());
        let compensado = Tributos { cbs: do_fornecedor.cbs.min(cbs), ibs: do_fornecedor.ibs.min(ibs) };
        // Só mexe no fornecedor se algo foi compensado, e só credita o comprador se a nota tem
        // imposto: nenhuma entrada zerada nasce aqui (cada entrada nova paga aluguel).
        if compensado != Tributos::default() {
            do_fornecedor.cbs -= compensado.cbs;
            do_fornecedor.ibs -= compensado.ibs;
            guardar_creditos(&env, &fornecedor, &do_fornecedor);
            Compensado { fornecedor, cbs: compensado.cbs, ibs: compensado.ibs }.publish(&env);
        }
        if cbs > 0 || ibs > 0 {
            let mut do_comprador = Self::creditos(env.clone(), comprador.clone());
            do_comprador.cbs += cbs;
            do_comprador.ibs += ibs;
            guardar_creditos(&env, &comprador, &do_comprador);
            CreditoApropriado { empresa: comprador, cbs, ibs }.publish(&env);
        }
        Ok(compensado)
    }
}

mod test;
