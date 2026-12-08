import {Estado, Erro, Categoria, Cobranca, Liquidacao, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * O comprador paga `quantia` da cobrança; o dinheiro fica guardado no roteador.
   */
  pagar(args: { id: bigint; quantia: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<Estado, Erro>>>;
  /**
   * O fornecedor emite a cobrança de uma nota. O imposto sai das alíquotas vigentes, não de
   * quem paga. Devolve o número da cobrança.
   */
  emitir(args: { fornecedor: string | Address; comprador: string | Address; valor: bigint; categoria: Categoria; nfe: Uint8Array; vencimento: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, Erro>>>;
  /**
   * O roteador está ligado exatamente a este ativo, a estas regras, a esta apuração e a
   * estes destinos do imposto? (Leitura do `ctg smoke`.)
   */
  ligado(args: { ativo: string | Address; regras: string | Address; apuracao: string | Address; rfb: string | Address; cgibs: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Cancela a cobrança e devolve ao comprador o que ele pagou. `quem` é o fornecedor (a
   * qualquer momento antes da liquidação) ou o comprador (depois do vencimento).
   */
  cancelar(args: { id: bigint; quem: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, Erro>>>;
  cobranca(args: { id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Cobranca | null>>;
  /**
   * Liquida uma cobrança quitada: compensa o crédito do fornecedor na apuração e divide o
   * dinheiro entre o fornecedor, a Receita e o Comitê Gestor. Qualquer um pode pedir.
   */
  liquidar(args: { id: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<Liquidacao, Erro>>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAABAAAAAAAAAAAAAAABEVycm8AAAANAAAAWFZhbG9yIHplcm8sIG5lZ2F0aXZvIG91IGFjaW1hIGRvIHF1ZSB1bWEgY29udGEgU3RlbGxhciBndWFyZGEgKGk2NCksIGNvbnRhbmRvIG8gaW1wb3N0by4AAAANVmFsb3JJbnZhbGlkbwAAAAAAAAEAAAArSsOhIGV4aXN0ZSBjb2JyYW7Dp2EgcGFyYSBlc3RhIG5vdGEgZmlzY2FsLgAAAAALTmZlUmVwZXRpZGEAAAAAAgAAAAAAAAATQ29icmFuY2FJbmV4aXN0ZW50ZQAAAAADAAAANEEgb3BlcmHDp8OjbyBuw6NvIHZhbGUgbm8gZXN0YWRvIGF0dWFsIGRhIGNvYnJhbsOnYS4AAAAORXN0YWRvSW52YWxpZG8AAAAAAAQAAAArTyBwYWdhbWVudG8gcGFzc2FyaWEgZG8gdG90YWwgZGEgY29icmFuw6dhLgAAAAAMQWNpbWFEb1RvdGFsAAAABQAAAD9RdWVtIHBlZGl1IG8gY2FuY2VsYW1lbnRvIG7Do28gw6kgbyBmb3JuZWNlZG9yIG5lbSBvIGNvbXByYWRvci4AAAAADU5hb0F1dG9yaXphZG8AAAAAAAAGAAAALU8gY29tcHJhZG9yIHPDsyBjYW5jZWxhIGRlcG9pcyBkbyB2ZW5jaW1lbnRvLgAAAAAAABFBbnRlc0RvVmVuY2ltZW50bwAAAAAAAAcAAAAAAAAADE1lc21hRW1wcmVzYQAAAAgAAAAAAAAAEVZlbmNpbWVudG9QYXNzYWRvAAAAAAAACQAAAFNPIGF0aXZvIHJlY3Vzb3UgbyBwYWdhbWVudG8gKHNlbSBzYWxkbywgb3UgY29tcHJhZG9yIHNlbSBhdXRvcml6YcOnw6NvIGRvIGVtaXNzb3IpLgAAAAARUGFnYW1lbnRvUmVjdXNhZG8AAAAAAAAKAAAAn08gYXRpdm8gcmVjdXNvdSB1bWEgdHJhbnNmZXLDqm5jaWEgZGEgbGlxdWlkYcOnw6NvIG91IGRvIGNhbmNlbGFtZW50byAoZGVzdGlubyBzZW0KYXV0b3JpemHDp8OjbyBkbyBlbWlzc29yKTogbmFkYSBmb2kgZmVpdG8sIGUgZMOhIHBhcmEgdGVudGFyIGRlIG5vdm8gZGVwb2lzLgAAAAAVVHJhbnNmZXJlbmNpYVJlY3VzYWRhAAAAAAAACwAAAFBPIHNpc3RlbWEgZGUgYXB1cmHDp8OjbyByZWN1c291IGEgb3BlcmHDp8OjbyAocG9yIGV4ZW1wbG8sIFBTUCBuw6NvIGF1dG9yaXphZG8pLgAAAA9BcHVyYWNhb1JlY3Vzb3UAAAAADAAAAFdBIGNvYnJhbsOnYSBxdWl0YWRhIGFpbmRhIGVzdMOhIG5vIHByYXpvIGRlIGxpcXVpZGHDp8OjbyAoNyBkaWFzIGRlcG9pcyBkYSBxdWl0YcOnw6NvKS4AAAAAEUxpcXVpZGFjYW9Ob1ByYXpvAAAAAAAADQ==", "AAAABQAAAAAAAAAAAAAABFBhZ2EAAAABAAAABHBhZ2EAAAADAAAAAAAAAAJpZAAAAAAABgAAAAEAAAAAAAAAB3F1YW50aWEAAAAACwAAAAAAAAAAAAAABHBhZ28AAAALAAAAAAAAAAI=", "AAAAAgAAAAAAAAAAAAAABkVzdGFkbwAAAAAABQAAAAAAAAAAAAAABkFiZXJ0YQAAAAAAAAAAAAAAAAAHUGFyY2lhbAAAAAAAAAAAAAAAAAdRdWl0YWRhAAAAAAAAAAAAAAAACUxpcXVpZGFkYQAAAAAAAAAAAAAAAAAACUNhbmNlbGFkYQAAAA==", "AAAABQAAAAAAAAAAAAAAB0VtaXRpZGEAAAAAAQAAAAdlbWl0aWRhAAAAAAQAAAAAAAAAAmlkAAAAAAAGAAAAAQAAAAAAAAAKZm9ybmVjZWRvcgAAAAAAEwAAAAAAAAAAAAAACWNvbXByYWRvcgAAAAAAABMAAAAAAAAAAAAAAAV0b3RhbAAAAAAAAAsAAAAAAAAAAg==", "AAAAAQAAAAAAAAAAAAAACENvYnJhbmNhAAAADQAAAAAAAAAJY2F0ZWdvcmlhAAAAAAAH0AAAAAlDYXRlZ29yaWEAAAAAAAAAAAAAA2NicwAAAAALAAAAAAAAAAljb21wcmFkb3IAAAAAAAATAAAAAAAAAAZlc3RhZG8AAAAAB9AAAAAGRXN0YWRvAAAAAAAAAAAACmZvcm5lY2Vkb3IAAAAAABMAAAAAAAAAA2licwAAAAALAAAAIEhhc2ggZGEgY2hhdmUgZGUgYWNlc3NvIGRhIE5GLWUuAAAAA25mZQAAAAPuAAAAIAAAAAAAAAAEcGFnbwAAAAsAAABFUXVhbmRvIGEgY29icmFuw6dhIGZpY291IHF1aXRhZGEgKHNlZ3VuZG9zIGRvIGxlZGdlcjsgMCBhbnRlcyBkaXNzbykuAAAAAAAACnF1aXRhZGFfZW0AAAAAAAYAAAAAAAAABXRvdGFsAAAAAAAACwAAAEZWYWxvciBkYSBvcGVyYcOnw6NvLCBzZW0gbyBJQlMgZSBhIENCUyAocXVlIHPDo28gY29icmFkb3MgInBvciBmb3JhIikuAAAAAAAFdmFsb3IAAAAAAAALAAAAE1NlZ3VuZG9zIGRvIGxlZGdlci4AAAAACnZlbmNpbWVudG8AAAAAAAYAAAAmQW5vIGRhcyBhbMOtcXVvdGFzIHVzYWRhcyBuYSBlbWlzc8Ojby4AAAAAAAh2aWdlbmNpYQAAAAQ=", "AAAAAQAAAAAAAAAAAAAACFRyaWJ1dG9zAAAAAgAAAAAAAAADY2JzAAAAAAsAAAAAAAAAA2licwAAAAAL", "AAAAAQAAAAAAAAAAAAAACUFsaXF1b3RhcwAAAAAAAAIAAAAAAAAAB2Nic19wcG0AAAAABAAAAAAAAAAHaWJzX3BwbQAAAAAE", "AAAAAgAAAAAAAAAAAAAACUNhdGVnb3JpYQAAAAAAAAMAAAAAAAAAAAAAAAZQYWRyYW8AAAAAAAAAAAAAAAAAClJlZHV6aWRhNjAAAAAAAAAAAAAAAAAABFplcm8=", "AAAABQAAAAAAAAAAAAAACUNhbmNlbGFkYQAAAAAAAAEAAAAJY2FuY2VsYWRhAAAAAAAAAgAAAAAAAAACaWQAAAAAAAYAAAABAAAAAAAAAAlkZXZvbHZpZG8AAAAAAAALAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACUxpcXVpZGFkYQAAAAAAAAEAAAAJbGlxdWlkYWRhAAAAAAAABAAAAAAAAAACaWQAAAAAAAYAAAABAAAAAAAAAApmb3JuZWNlZG9yAAAAAAALAAAAAAAAAAAAAAADcmZiAAAAAAsAAAAAAAAAAAAAAAVjZ2licwAAAAAAAAsAAAAAAAAAAg==", "AAAAAQAAAC1QYXJhIG9uZGUgZm9pIG8gZGluaGVpcm8gZGUgdW1hIGxpcXVpZGHDp8Ojby4AAAAAAAAAAAAACkxpcXVpZGFjYW8AAAAAAAQAAAAAAAAABWNnaWJzAAAAAAAACwAAAAAAAAAKY29tcGVuc2FkbwAAAAAH0AAAAAhUcmlidXRvcwAAAAAAAAAKZm9ybmVjZWRvcgAAAAAACwAAAAAAAAADcmZiAAAAAAs=", "AAAAAAAAAE5PIGNvbXByYWRvciBwYWdhIGBxdWFudGlhYCBkYSBjb2JyYW7Dp2E7IG8gZGluaGVpcm8gZmljYSBndWFyZGFkbyBubyByb3RlYWRvci4AAAAAAAVwYWdhcgAAAAAAAAIAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAAdxdWFudGlhAAAAAAsAAAABAAAD6QAAB9AAAAAGRXN0YWRvAAAAAAfQAAAABEVycm8=", "AAAAAAAAAIVPIGZvcm5lY2Vkb3IgZW1pdGUgYSBjb2JyYW7Dp2EgZGUgdW1hIG5vdGEuIE8gaW1wb3N0byBzYWkgZGFzIGFsw61xdW90YXMgdmlnZW50ZXMsIG7Do28gZGUKcXVlbSBwYWdhLiBEZXZvbHZlIG8gbsO6bWVybyBkYSBjb2JyYW7Dp2EuAAAAAAAABmVtaXRpcgAAAAAABgAAAAAAAAAKZm9ybmVjZWRvcgAAAAAAEwAAAAAAAAAJY29tcHJhZG9yAAAAAAAAEwAAAAAAAAAFdmFsb3IAAAAAAAALAAAAAAAAAAljYXRlZ29yaWEAAAAAAAfQAAAACUNhdGVnb3JpYQAAAAAAAAAAAAADbmZlAAAAA+4AAAAgAAAAAAAAAAp2ZW5jaW1lbnRvAAAAAAAGAAAAAQAAA+kAAAAGAAAH0AAAAARFcnJv", "AAAAAAAAAItPIHJvdGVhZG9yIGVzdMOhIGxpZ2FkbyBleGF0YW1lbnRlIGEgZXN0ZSBhdGl2bywgYSBlc3RhcyByZWdyYXMsIGEgZXN0YSBhcHVyYcOnw6NvIGUgYQplc3RlcyBkZXN0aW5vcyBkbyBpbXBvc3RvPyAoTGVpdHVyYSBkbyBgY3RnIHNtb2tlYC4pAAAAAAZsaWdhZG8AAAAAAAUAAAAAAAAABWF0aXZvAAAAAAAAEwAAAAAAAAAGcmVncmFzAAAAAAATAAAAAAAAAAhhcHVyYWNhbwAAABMAAAAAAAAAA3JmYgAAAAATAAAAAAAAAAVjZ2licwAAAAAAABMAAAABAAAAAQ==", "AAAAAAAAAKRDYW5jZWxhIGEgY29icmFuw6dhIGUgZGV2b2x2ZSBhbyBjb21wcmFkb3IgbyBxdWUgZWxlIHBhZ291LiBgcXVlbWAgw6kgbyBmb3JuZWNlZG9yIChhCnF1YWxxdWVyIG1vbWVudG8gYW50ZXMgZGEgbGlxdWlkYcOnw6NvKSBvdSBvIGNvbXByYWRvciAoZGVwb2lzIGRvIHZlbmNpbWVudG8pLgAAAAhjYW5jZWxhcgAAAAIAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAARxdWVtAAAAEwAAAAEAAAPpAAAACwAAB9AAAAAERXJybw==", "AAAAAAAAAAAAAAAIY29icmFuY2EAAAABAAAAAAAAAAJpZAAAAAAABgAAAAEAAAPoAAAH0AAAAAhDb2JyYW5jYQ==", "AAAAAAAAAKxMaXF1aWRhIHVtYSBjb2JyYW7Dp2EgcXVpdGFkYTogY29tcGVuc2EgbyBjcsOpZGl0byBkbyBmb3JuZWNlZG9yIG5hIGFwdXJhw6fDo28gZSBkaXZpZGUgbwpkaW5oZWlybyBlbnRyZSBvIGZvcm5lY2Vkb3IsIGEgUmVjZWl0YSBlIG8gQ29taXTDqiBHZXN0b3IuIFF1YWxxdWVyIHVtIHBvZGUgcGVkaXIuAAAACGxpcXVpZGFyAAAAAQAAAAAAAAACaWQAAAAAAAYAAAABAAAD6QAAB9AAAAAKTGlxdWlkYWNhbwAAAAAH0AAAAARFcnJv", "AAAAAAAAAHVgYXRpdm9gOiBvIFNBQyBkbyBUUkVBTC4gYHJlZ3Jhc2AgZSBgYXB1cmFjYW9gOiBvcyBvdXRyb3MgZG9pcyBjb250cmF0b3MuCmByZmJgIGUgYGNnaWJzYDogcXVlbSByZWNlYmUgYSBDQlMgZSBvIElCUy4AAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAUAAAAAAAAABWF0aXZvAAAAAAAAEwAAAAAAAAAGcmVncmFzAAAAAAATAAAAAAAAAAhhcHVyYWNhbwAAABMAAAAAAAAAA3JmYgAAAAATAAAAAAAAAAVjZ2licwAAAAAAABMAAAAA"]),
      options
    );
  }

   static deploy<T = Client>(args: { ativo: string | Address; regras: string | Address; apuracao: string | Address; rfb: string | Address; cgibs: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    pagar : this.txFromJson<Result<Estado, Erro>>,  emitir : this.txFromJson<Result<bigint, Erro>>,  ligado : this.txFromJson<boolean>,  cancelar : this.txFromJson<Result<bigint, Erro>>,  cobranca : this.txFromJson<Cobranca | null>,  liquidar : this.txFromJson<Result<Liquidacao, Erro>>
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
   * Build a topics filter row for the "Paga" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  pagaEventFilter(topicValues?: { id?: bigint }): string[] {
    return this.spec.eventTopicFilter("Paga", topicValues);
  }
  /**
   * Build a topics filter row for the "Emitida" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  emitidaEventFilter(topicValues?: { id?: bigint }): string[] {
    return this.spec.eventTopicFilter("Emitida", topicValues);
  }
  /**
   * Build a topics filter row for the "Cancelada" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  canceladaEventFilter(topicValues?: { id?: bigint }): string[] {
    return this.spec.eventTopicFilter("Cancelada", topicValues);
  }
  /**
   * Build a topics filter row for the "Liquidada" event, for use in `Api.EventFilter.topics` when calling `server.getEvents`. Omitted fields match any value.
   */
  liquidadaEventFilter(topicValues?: { id?: bigint }): string[] {
    return this.spec.eventTopicFilter("Liquidada", topicValues);
  }
}