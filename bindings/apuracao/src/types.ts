

    /**
 * Error Enum: Erro
 */
export const Erro = {
  /**
   * Quem lançou a operação não é um PSP autorizado pelo fisco.
   */
  1 : { message: "PspNaoAutorizado" },
  /**
   * Imposto negativo.
   */
  2 : { message: "ValorInvalido" },
  /**
   * Fornecedor e comprador são a mesma empresa.
   */
  3 : { message: "MesmaEmpresa" }
}

export interface Erro {
  message: string;
}

/**
 * Valores de CBS e de IBS, no stroop do ativo de pagamento.
 */
export interface Tributos {
  cbs: bigint;
  ibs: bigint;
}

/**
 * Parte do imposto de uma nota extinta com o crédito do fornecedor.
 */
export interface CompensadoEvent {
  name: "Compensado";
  data: {
    fornecedor: string;
    cbs?: bigint;
    ibs?: bigint;
  };
}

/**
 * Event: PspRevogado
 */
export interface PspRevogadoEvent {
  name: "PspRevogado";
  data: {
    psp: string;
  };
}

/**
 * Event: PspAutorizado
 */
export interface PspAutorizadoEvent {
  name: "PspAutorizado";
  data: {
    psp: string;
  };
}

/**
 * Crédito do comprador, nascido da extinção do imposto da nota.
 */
export interface CreditoApropriadoEvent {
  name: "CreditoApropriado";
  data: {
    empresa: string;
    cbs?: bigint;
    ibs?: bigint;
  };
}
    export type ContractEvent = CompensadoEvent | PspRevogadoEvent | PspAutorizadoEvent | CreditoApropriadoEvent;
    