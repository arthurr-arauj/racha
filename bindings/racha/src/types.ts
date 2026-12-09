

    /**
 * Error Enum: Erro
 */
export const Erro = {
  /**
   * Valor zero, negativo ou acima do que uma conta Stellar guarda (i64), contando o imposto.
   */
  1 : { message: "ValorInvalido" },
  /**
   * Já existe cobrança em aberto, quitada ou liquidada para esta nota fiscal.
   */
  2 : { message: "NfeRepetida" },
  3 : { message: "CobrancaInexistente" },
  /**
   * A operação não vale no estado atual da cobrança.
   */
  4 : { message: "EstadoInvalido" },
  /**
   * O pagamento passaria do total da cobrança.
   */
  5 : { message: "AcimaDoTotal" },
  /**
   * Quem pediu o cancelamento não é o fornecedor nem o comprador.
   */
  6 : { message: "NaoAutorizado" },
  /**
   * O comprador só cancela uma cobrança aberta ou parcial depois do vencimento.
   */
  7 : { message: "AntesDoVencimento" },
  8 : { message: "MesmaEmpresa" },
  9 : { message: "VencimentoPassado" },
  /**
   * O ativo recusou o pagamento (sem saldo, ou comprador sem autorização do emissor).
   */
  10 : { message: "PagamentoRecusado" },
  /**
   * O ativo recusou uma transferência da liquidação ou do cancelamento (destino sem
   * autorização do emissor): nada foi feito, e dá para tentar de novo depois.
   */
  11 : { message: "TransferenciaRecusada" },
  /**
   * O sistema de apuração recusou a operação (por exemplo, PSP não autorizado).
   */
  12 : { message: "ApuracaoRecusou" },
  /**
   * A cobrança quitada ainda está no prazo de liquidação (7 dias depois da quitação).
   */
  13 : { message: "LiquidacaoNoPrazo" },
  /**
   * Vencimento a mais de 180 dias da emissão.
   */
  14 : { message: "VencimentoDistante" },
  /**
   * O fornecedor ou a nota informados no pagamento não são os da cobrança.
   */
  15 : { message: "CobrancaDiferente" },
  /**
   * O imposto destacado numa linha difere do calculado pela alíquota mais que o arredondamento
   * da NF-e permite (meio centavo por item, e nunca mais que 10% do imposto da linha).
   */
  16 : { message: "ImpostoDivergente" },
  /**
   * A nota é do futuro (mais de 10 minutos à frente do ledger) ou de mais de 90 dias atrás.
   */
  17 : { message: "EmissaoForaDoPrazo" },
  /**
   * O contrato de regras não tem alíquotas para o ano da nota.
   */
  18 : { message: "AnoSemAliquota" },
  /**
   * O contrato de regras recusou a consulta por outro motivo.
   */
  19 : { message: "RegrasRecusaram" },
  /**
   * A nota, já cobrada antes (e cancelada), volta com outra data de emissão.
   */
  20 : { message: "EmissaoDiferente" }
}

export interface Erro {
  message: string;
}

/**
 * Event: Paga
 */
export interface PagaEvent {
  name: "Paga";
  data: {
    id: bigint;
    quantia?: bigint;
    pago?: bigint;
  };
}

/**
 * Uma linha da nota: os itens de uma categoria.
 */
export interface Linha {
  categoria: Categoria;
  /**
   * CBS e IBS destacados na nota para esses itens.
   */
  cbs: bigint;
  ibs: bigint;
  /**
   * Quantos itens a nota tem nesta categoria (cada um arredonda o imposto ao centavo).
   */
  itens: number;
  /**
   * Valor dos itens, sem o IBS e a CBS.
   */
  valor: bigint;
}

/**
 * Union: Estado
 */
 export type Estado =
  { tag: "Aberta"; values: void } |
  { tag: "Parcial"; values: void } |
  { tag: "Quitada"; values: void } |
  { tag: "Liquidada"; values: void } |
  { tag: "Cancelada"; values: void };

/**
 * Event: Emitida
 */
export interface EmitidaEvent {
  name: "Emitida";
  data: {
    id: bigint;
    fornecedor?: string;
    comprador?: string;
    nfe?: Uint8Array;
    vigencia?: number;
    valor?: bigint;
    cbs?: bigint;
    ibs?: bigint;
    total?: bigint;
    /**
     * As linhas da nota, como o fornecedor as informou (para a auditoria do fisco).
     */
    linhas?: Array<Linha>;
  };
}

/**
 * Struct: Cobranca
 */
export interface Cobranca {
  cbs: bigint;
  comprador: string;
  /**
   * Emissão da NF-e (segundos Unix).
   */
  emissao: bigint;
  estado: Estado;
  fornecedor: string;
  ibs: bigint;
  /**
   * Hash da chave de acesso da NF-e.
   */
  nfe: Uint8Array;
  pago: bigint;
  /**
   * Quando a cobrança ficou quitada (segundos do ledger; 0 antes disso).
   */
  quitada_em: bigint;
  total: bigint;
  /**
   * Valor da operação (soma das linhas), sem o IBS e a CBS (que são cobrados "por fora").
   */
  valor: bigint;
  /**
   * Segundos do ledger.
   */
  vencimento: bigint;
  /**
   * Ano da nota, o das alíquotas usadas na conferência.
   */
  vigencia: number;
}

/**
 * Struct: Tributos
 */
export interface Tributos {
  cbs: bigint;
  ibs: bigint;
}

/**
 * Struct: Aliquotas
 */
export interface Aliquotas {
  cbs_ppm: number;
  ibs_ppm: number;
}

/**
 * Union: Categoria
 */
 export type Categoria =
  { tag: "Padrao"; values: void } |
  { tag: "Reduzida60"; values: void } |
  { tag: "Zero"; values: void };

/**
 * Event: Cancelada
 */
export interface CanceladaEvent {
  name: "Cancelada";
  data: {
    id: bigint;
    devolvido?: bigint;
  };
}

/**
 * Event: Liquidada
 */
export interface LiquidadaEvent {
  name: "Liquidada";
  data: {
    id: bigint;
    fornecedor?: bigint;
    rfb?: bigint;
    cgibs?: bigint;
    compensado_cbs?: bigint;
    compensado_ibs?: bigint;
  };
}

/**
 * O que o roteador guarda sobre cada nota de cada fornecedor: a última cobrança dela, a data de
 * emissão com que foi cobrada e se ela está livre (a cobrança foi cancelada).
 */
export interface IndiceNota {
  cobranca: bigint;
  emissao: bigint;
  livre: boolean;
}

/**
 * Para onde foi o dinheiro de uma liquidação.
 */
export interface Liquidacao {
  cgibs: bigint;
  compensado: Tributos;
  fornecedor: bigint;
  rfb: bigint;
}
    export type ContractEvent = PagaEvent | EmitidaEvent | CanceladaEvent | LiquidadaEvent;
    