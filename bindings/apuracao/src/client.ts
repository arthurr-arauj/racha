import {Tributos, Erro, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  admin(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  e_psp(args: { psp: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Renova o prazo de vida da apuração (a instância e o código). Qualquer um pode chamar; o
   * fisco roda isso num job periódico (scripts/renovar.sh), para que nenhuma liquidação pague a
   * renovação.
   */
  renovar(options?: MethodOptions): Promise<AssembledTransaction<void>>;
  creditos(args: { empresa: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Tributos>>;
  /**
   * Lança a liquidação de uma nota com `cbs` e `ibs` de imposto: usa o crédito do
   * fornecedor para extinguir o que der e devolve quanto foi compensado; o comprador fica
   * com o imposto inteiro da nota como crédito. Só o próprio PSP, se autorizado.
   */
  extinguir(args: { psp: string | Address; fornecedor: string | Address; comprador: string | Address; cbs: bigint; ibs: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<Tributos, Erro>>>;
  /**
   * Tira a autorização de um PSP: ele não lança mais nada. Só o fisco.
   */
  revogar_psp(args: { psp: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Passa a administração a `novo`. Assinam o fisco atual e o novo.
   */
  trocar_admin(args: { novo: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Autoriza um PSP a lançar operações. Só o fisco; repetir não muda nada.
   */
  autorizar_psp(args: { psp: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABAAAAAAAAAAAAAAABEVycm8AAAADAAAAP1F1ZW0gbGFuw6dvdSBhIG9wZXJhw6fDo28gbsOjbyDDqSB1bSBQU1AgYXV0b3JpemFkbyBwZWxvIGZpc2NvLgAAAAAQUHNwTmFvQXV0b3JpemFkbwAAAAEAAAARSW1wb3N0byBuZWdhdGl2by4AAAAAAAANVmFsb3JJbnZhbGlkbwAAAAAAAAIAAAAsRm9ybmVjZWRvciBlIGNvbXByYWRvciBzw6NvIGEgbWVzbWEgZW1wcmVzYS4AAAAMTWVzbWFFbXByZXNhAAAAAw==", "AAAAAQAAADlWYWxvcmVzIGRlIENCUyBlIGRlIElCUywgbm8gc3Ryb29wIGRvIGF0aXZvIGRlIHBhZ2FtZW50by4AAAAAAAAAAAAACFRyaWJ1dG9zAAAAAgAAAAAAAAADY2JzAAAAAAsAAAAAAAAAA2licwAAAAAL", "AAAABQAAAEJQYXJ0ZSBkbyBpbXBvc3RvIGRlIHVtYSBub3RhIGV4dGludGEgY29tIG8gY3LDqWRpdG8gZG8gZm9ybmVjZWRvci4AAAAAAAAAAAAKQ29tcGVuc2FkbwAAAAAAAQAAAApjb21wZW5zYWRvAAAAAAADAAAAAAAAAApmb3JuZWNlZG9yAAAAAAATAAAAAQAAAAAAAAADY2JzAAAAAAsAAAAAAAAAAAAAAANpYnMAAAAACwAAAAAAAAAC", "AAAABQAAAAAAAAAAAAAAC1BzcFJldm9nYWRvAAAAAAEAAAAMcHNwX3Jldm9nYWRvAAAAAQAAAAAAAAADcHNwAAAAABMAAAABAAAAAg==", "AAAABQAAAAAAAAAAAAAADVBzcEF1dG9yaXphZG8AAAAAAAABAAAADnBzcF9hdXRvcml6YWRvAAAAAAABAAAAAAAAAANwc3AAAAAAEwAAAAEAAAAC", "AAAABQAAAEBDcsOpZGl0byBkbyBjb21wcmFkb3IsIG5hc2NpZG8gZGEgZXh0aW7Dp8OjbyBkbyBpbXBvc3RvIGRhIG5vdGEuAAAAAAAAABFDcmVkaXRvQXByb3ByaWFkbwAAAAAAAAEAAAASY3JlZGl0b19hcHJvcHJpYWRvAAAAAAADAAAAAAAAAAdlbXByZXNhAAAAABMAAAABAAAAAAAAAANjYnMAAAAACwAAAAAAAAAAAAAAA2licwAAAAALAAAAAAAAAAI=", "AAAAAAAAAAAAAAAFYWRtaW4AAAAAAAAAAAAAAQAAABM=", "AAAAAAAAAAAAAAAFZV9wc3AAAAAAAAABAAAAAAAAAANwc3AAAAAAEwAAAAEAAAAB", "AAAAAAAAAMdSZW5vdmEgbyBwcmF6byBkZSB2aWRhIGRhIGFwdXJhw6fDo28gKGEgaW5zdMOibmNpYSBlIG8gY8OzZGlnbykuIFF1YWxxdWVyIHVtIHBvZGUgY2hhbWFyOyBvCmZpc2NvIHJvZGEgaXNzbyBudW0gam9iIHBlcmnDs2RpY28gKHNjcmlwdHMvcmVub3Zhci5zaCksIHBhcmEgcXVlIG5lbmh1bWEgbGlxdWlkYcOnw6NvIHBhZ3VlIGEKcmVub3Zhw6fDo28uAAAAAAdyZW5vdmFyAAAAAAAAAAAA", "AAAAAAAAAAAAAAAIY3JlZGl0b3MAAAABAAAAAAAAAAdlbXByZXNhAAAAABMAAAABAAAH0AAAAAhUcmlidXRvcw==", "AAAAAAAAAPdMYW7Dp2EgYSBsaXF1aWRhw6fDo28gZGUgdW1hIG5vdGEgY29tIGBjYnNgIGUgYGlic2AgZGUgaW1wb3N0bzogdXNhIG8gY3LDqWRpdG8gZG8KZm9ybmVjZWRvciBwYXJhIGV4dGluZ3VpciBvIHF1ZSBkZXIgZSBkZXZvbHZlIHF1YW50byBmb2kgY29tcGVuc2FkbzsgbyBjb21wcmFkb3IgZmljYQpjb20gbyBpbXBvc3RvIGludGVpcm8gZGEgbm90YSBjb21vIGNyw6lkaXRvLiBTw7MgbyBwcsOzcHJpbyBQU1AsIHNlIGF1dG9yaXphZG8uAAAAAAlleHRpbmd1aXIAAAAAAAAFAAAAAAAAAANwc3AAAAAAEwAAAAAAAAAKZm9ybmVjZWRvcgAAAAAAEwAAAAAAAAAJY29tcHJhZG9yAAAAAAAAEwAAAAAAAAADY2JzAAAAAAsAAAAAAAAAA2licwAAAAALAAAAAQAAA+kAAAfQAAAACFRyaWJ1dG9zAAAH0AAAAARFcnJv", "AAAAAAAAAEdUaXJhIGEgYXV0b3JpemHDp8OjbyBkZSB1bSBQU1A6IGVsZSBuw6NvIGxhbsOnYSBtYWlzIG5hZGEuIFPDsyBvIGZpc2NvLgAAAAALcmV2b2dhcl9wc3AAAAAAAQAAAAAAAAADcHNwAAAAABMAAAAA", "AAAAAAAAAEFQYXNzYSBhIGFkbWluaXN0cmHDp8OjbyBhIGBub3ZvYC4gQXNzaW5hbSBvIGZpc2NvIGF0dWFsIGUgbyBub3ZvLgAAAAAAAAx0cm9jYXJfYWRtaW4AAAABAAAAAAAAAARub3ZvAAAAEwAAAAA=", "AAAAAAAAACdgYWRtaW5gOiBvIGZpc2NvLCBxdWUgYXV0b3JpemEgb3MgUFNQcy4AAAAADV9fY29uc3RydWN0b3IAAAAAAAABAAAAAAAAAAVhZG1pbgAAAAAAABMAAAAA", "AAAAAAAAAEtBdXRvcml6YSB1bSBQU1AgYSBsYW7Dp2FyIG9wZXJhw6fDtWVzLiBTw7MgbyBmaXNjbzsgcmVwZXRpciBuw6NvIG11ZGEgbmFkYS4AAAAADWF1dG9yaXphcl9wc3AAAAAAAAABAAAAAAAAAANwc3AAAAAAEwAAAAA="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    admin : this.txFromJson<string>,  e_psp : this.txFromJson<boolean>,  renovar : this.txFromJson<void>,  creditos : this.txFromJson<Tributos>,  extinguir : this.txFromJson<Result<Tributos, Erro>>,  revogar_psp : this.txFromJson<void>,  trocar_admin : this.txFromJson<void>,  autorizar_psp : this.txFromJson<void>
  };

  /** @deprecated Use fromJson instead. */
  public readonly fromJSON = this.fromJson;

  /**
   * Parse a raw contract event (topics + data) into a typed {@link ContractEvent}.
   */
  parseEvent(topics: xdr.ScVal[] | string[], data: xdr.ScVal | string): ContractEvent | undefined {
    return this.spec.parseEvent(topics, data) as ContractEvent | undefined;
  }
  /**
   * Build a topics filter row for the "Compensado" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  compensadoEventFilter(topicValues?: { fornecedor?: string | Address }): string[] {
    return this.spec.eventTopicFilter("Compensado", topicValues);
  }
  /**
   * Build a topics filter row for the "PspRevogado" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  pspRevogadoEventFilter(topicValues?: { psp?: string | Address }): string[] {
    return this.spec.eventTopicFilter("PspRevogado", topicValues);
  }
  /**
   * Build a topics filter row for the "PspAutorizado" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  pspAutorizadoEventFilter(topicValues?: { psp?: string | Address }): string[] {
    return this.spec.eventTopicFilter("PspAutorizado", topicValues);
  }
  /**
   * Build a topics filter row for the "CreditoApropriado" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  creditoApropriadoEventFilter(topicValues?: { empresa?: string | Address }): string[] {
    return this.spec.eventTopicFilter("CreditoApropriado", topicValues);
  }
}