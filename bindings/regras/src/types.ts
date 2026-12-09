

    /**
 * Error Enum: Erro
 */
export const Erro = {
  /**
   * A tabela desta versão não tem alíquotas para o ano pedido.
   */
  1 : { message: "AnoSemAliquota" }
}

export interface Erro {
  message: string;
}

/**
 * Struct: Aliquotas
 */
export interface Aliquotas {
  cbs_ppm: number;
  ibs_mun_ppm: number;
  /**
   * IBS dos estados e o dos municípios, separados como na NF-e.
   */
  ibs_uf_ppm: number;
}

/**
 * Union: Categoria
 */
 export type Categoria =
  { tag: "Padrao"; values: void } |
  { tag: "Reduzida60"; values: void } |
  { tag: "Zero"; values: void };
    
    