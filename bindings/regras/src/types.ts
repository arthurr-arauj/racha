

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
    
    