import {Estado, Erro, Linha, Cobranca, Liquidacao, ContractEvent} from './types.js';
import {Result, Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address, xdr} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  /**
   * O comprador paga `quantia` da cobrança `id`; o dinheiro fica guardado no roteador. Ele
   * informa também o fornecedor e a nota: a assinatura dele diz a quem e o que está pagando, e
   * o número de outra cobrança não passa no lugar desta.
   */
  pagar(args: { id: bigint; fornecedor: string | Address; nfe: Uint8Array; quantia: bigint }, options?: MethodOptions): Promise<AssembledTransaction<Result<Estado, Erro>>>;
  /**
   * O fornecedor emite a cobrança de uma nota: o hash da chave de acesso, a data de emissão e
   * as linhas (por categoria: valor, número de itens e a CBS e o IBS destacados). Quem origina a
   * transação informa ao PSP os valores dos tributos (LC 214/2025, art. 32, §1º, II). O roteador
   * confere cada linha com as alíquotas do ano da nota (horário de Brasília): a diferença tem de
   * ficar abaixo de 1 centavo por item, o arredondamento da NF-e. A nota tem de ser de até 90
   * dias atrás (com 10 minutos de folga de relógio para a frente). Quem paga não escolhe a categoria nem o imposto. Devolve o número da cobrança.
   */
  emitir(args: { fornecedor: string | Address; comprador: string | Address; nfe: Uint8Array; emissao: bigint; vencimento: bigint; linhas: Array<Linha> }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, Erro>>>;
  /**
   * O roteador está ligado exatamente a este ativo, a estas regras, a esta apuração e a
   * estes destinos do imposto? (Leitura do `ctg smoke`.)
   */
  ligado(args: { ativo: string | Address; regras: string | Address; apuracao: string | Address; rfb: string | Address; cgibs: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Renova o prazo de vida do roteador: a instância e, com ela, o código (o WASM, que é o que
   * pesa). Qualquer um pode chamar; o PSP roda isso num job periódico (scripts/renovar.sh),
   * para que nenhuma operação de cliente pague a renovação.
   */
  renovar(options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Cancela a cobrança e devolve ao comprador o que ele pagou. `quem` é o fornecedor (a
   * qualquer momento antes da liquidação) ou o comprador (aberta ou parcial: depois do
   * vencimento; quitada: 7 dias depois da quitação). A nota fica livre para uma cobrança nova.
   * Se a devolução falhar (comprador suspenso pelo emissor), nada muda.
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
      new Spec(["AAAABAAAAAAAAAAAAAAABEVycm8AAAAUAAAAWFZhbG9yIHplcm8sIG5lZ2F0aXZvIG91IGFjaW1hIGRvIHF1ZSB1bWEgY29udGEgU3RlbGxhciBndWFyZGEgKGk2NCksIGNvbnRhbmRvIG8gaW1wb3N0by4AAAANVmFsb3JJbnZhbGlkbwAAAAAAAAEAAABLSsOhIGV4aXN0ZSBjb2JyYW7Dp2EgZW0gYWJlcnRvLCBxdWl0YWRhIG91IGxpcXVpZGFkYSBwYXJhIGVzdGEgbm90YSBmaXNjYWwuAAAAAAtOZmVSZXBldGlkYQAAAAACAAAAAAAAABNDb2JyYW5jYUluZXhpc3RlbnRlAAAAAAMAAAA0QSBvcGVyYcOnw6NvIG7Do28gdmFsZSBubyBlc3RhZG8gYXR1YWwgZGEgY29icmFuw6dhLgAAAA5Fc3RhZG9JbnZhbGlkbwAAAAAABAAAACtPIHBhZ2FtZW50byBwYXNzYXJpYSBkbyB0b3RhbCBkYSBjb2JyYW7Dp2EuAAAAAAxBY2ltYURvVG90YWwAAAAFAAAAP1F1ZW0gcGVkaXUgbyBjYW5jZWxhbWVudG8gbsOjbyDDqSBvIGZvcm5lY2Vkb3IgbmVtIG8gY29tcHJhZG9yLgAAAAANTmFvQXV0b3JpemFkbwAAAAAAAAYAAABNTyBjb21wcmFkb3Igc8OzIGNhbmNlbGEgdW1hIGNvYnJhbsOnYSBhYmVydGEgb3UgcGFyY2lhbCBkZXBvaXMgZG8gdmVuY2ltZW50by4AAAAAAAARQW50ZXNEb1ZlbmNpbWVudG8AAAAAAAAHAAAAAAAAAAxNZXNtYUVtcHJlc2EAAAAIAAAAAAAAABFWZW5jaW1lbnRvUGFzc2FkbwAAAAAAAAkAAABTTyBhdGl2byByZWN1c291IG8gcGFnYW1lbnRvIChzZW0gc2FsZG8sIG91IGNvbXByYWRvciBzZW0gYXV0b3JpemHDp8OjbyBkbyBlbWlzc29yKS4AAAAAEVBhZ2FtZW50b1JlY3VzYWRvAAAAAAAACgAAAJ9PIGF0aXZvIHJlY3Vzb3UgdW1hIHRyYW5zZmVyw6puY2lhIGRhIGxpcXVpZGHDp8OjbyBvdSBkbyBjYW5jZWxhbWVudG8gKGRlc3Rpbm8gc2VtCmF1dG9yaXphw6fDo28gZG8gZW1pc3Nvcik6IG5hZGEgZm9pIGZlaXRvLCBlIGTDoSBwYXJhIHRlbnRhciBkZSBub3ZvIGRlcG9pcy4AAAAAFVRyYW5zZmVyZW5jaWFSZWN1c2FkYQAAAAAAAAsAAABQTyBzaXN0ZW1hIGRlIGFwdXJhw6fDo28gcmVjdXNvdSBhIG9wZXJhw6fDo28gKHBvciBleGVtcGxvLCBQU1AgbsOjbyBhdXRvcml6YWRvKS4AAAAPQXB1cmFjYW9SZWN1c291AAAAAAwAAABXQSBjb2JyYW7Dp2EgcXVpdGFkYSBhaW5kYSBlc3TDoSBubyBwcmF6byBkZSBsaXF1aWRhw6fDo28gKDcgZGlhcyBkZXBvaXMgZGEgcXVpdGHDp8OjbykuAAAAABFMaXF1aWRhY2FvTm9QcmF6bwAAAAAAAA0AAAAqVmVuY2ltZW50byBhIG1haXMgZGUgMTgwIGRpYXMgZGEgZW1pc3PDo28uAAAAAAASVmVuY2ltZW50b0Rpc3RhbnRlAAAAAAAOAAAASU8gZm9ybmVjZWRvciBvdSBhIG5vdGEgaW5mb3JtYWRvcyBubyBwYWdhbWVudG8gbsOjbyBzw6NvIG9zIGRhIGNvYnJhbsOnYS4AAAAAAAARQ29icmFuY2FEaWZlcmVudGUAAAAAAAAPAAAArk8gaW1wb3N0byBkZXN0YWNhZG8gbnVtYSBsaW5oYSBkaWZlcmUgZG8gY2FsY3VsYWRvIHBlbGEgYWzDrXF1b3RhIG1haXMgcXVlIG8gYXJyZWRvbmRhbWVudG8KZGEgTkYtZSBwZXJtaXRlIChtZWlvIGNlbnRhdm8gcG9yIGl0ZW0sIGUgbnVuY2EgbWFpcyBxdWUgMTAlIGRvIGltcG9zdG8gZGEgbGluaGEpLgAAAAAAEUltcG9zdG9EaXZlcmdlbnRlAAAAAAAAEAAAAFpBIG5vdGEgw6kgZG8gZnV0dXJvIChtYWlzIGRlIDEwIG1pbnV0b3Mgw6AgZnJlbnRlIGRvIGxlZGdlcikgb3UgZGUgbWFpcyBkZSA5MCBkaWFzIGF0csOhcy4AAAAAABJFbWlzc2FvRm9yYURvUHJhem8AAAAAABEAAAA8TyBjb250cmF0byBkZSByZWdyYXMgbsOjbyB0ZW0gYWzDrXF1b3RhcyBwYXJhIG8gYW5vIGRhIG5vdGEuAAAADkFub1NlbUFsaXF1b3RhAAAAAAASAAAAOU8gY29udHJhdG8gZGUgcmVncmFzIHJlY3Vzb3UgYSBjb25zdWx0YSBwb3Igb3V0cm8gbW90aXZvLgAAAAAAAA9SZWdyYXNSZWN1c2FyYW0AAAAAEwAAAEpBIG5vdGEsIGrDoSBjb2JyYWRhIGFudGVzIChlIGNhbmNlbGFkYSksIHZvbHRhIGNvbSBvdXRyYSBkYXRhIGRlIGVtaXNzw6NvLgAAAAAAEEVtaXNzYW9EaWZlcmVudGUAAAAU", "AAAABQAAAAAAAAAAAAAABFBhZ2EAAAABAAAABHBhZ2EAAAADAAAAAAAAAAJpZAAAAAAABgAAAAEAAAAAAAAAB3F1YW50aWEAAAAACwAAAAAAAAAAAAAABHBhZ28AAAALAAAAAAAAAAI=", "AAAAAQAAAC1VbWEgbGluaGEgZGEgbm90YTogb3MgaXRlbnMgZGUgdW1hIGNhdGVnb3JpYS4AAAAAAAAAAAAABUxpbmhhAAAAAAAABQAAAAAAAAAJY2F0ZWdvcmlhAAAAAAAH0AAAAAlDYXRlZ29yaWEAAAAAAAAuQ0JTIGUgSUJTIGRlc3RhY2Fkb3MgbmEgbm90YSBwYXJhIGVzc2VzIGl0ZW5zLgAAAAAAA2NicwAAAAALAAAAAAAAAANpYnMAAAAACwAAAFJRdWFudG9zIGl0ZW5zIGEgbm90YSB0ZW0gbmVzdGEgY2F0ZWdvcmlhIChjYWRhIHVtIGFycmVkb25kYSBvIGltcG9zdG8gYW8gY2VudGF2bykuAAAAAAAFaXRlbnMAAAAAAAAEAAAAI1ZhbG9yIGRvcyBpdGVucywgc2VtIG8gSUJTIGUgYSBDQlMuAAAAAAV2YWxvcgAAAAAAAAs=", "AAAAAgAAAAAAAAAAAAAABkVzdGFkbwAAAAAABQAAAAAAAAAAAAAABkFiZXJ0YQAAAAAAAAAAAAAAAAAHUGFyY2lhbAAAAAAAAAAAAAAAAAdRdWl0YWRhAAAAAAAAAAAAAAAACUxpcXVpZGFkYQAAAAAAAAAAAAAAAAAACUNhbmNlbGFkYQAAAA==", "AAAABQAAAAAAAAAAAAAAB0VtaXRpZGEAAAAAAQAAAAdlbWl0aWRhAAAAAAoAAAAAAAAAAmlkAAAAAAAGAAAAAQAAAAAAAAAKZm9ybmVjZWRvcgAAAAAAEwAAAAAAAAAAAAAACWNvbXByYWRvcgAAAAAAABMAAAAAAAAAAAAAAANuZmUAAAAD7gAAACAAAAAAAAAAAAAAAAh2aWdlbmNpYQAAAAQAAAAAAAAAAAAAAAV2YWxvcgAAAAAAAAsAAAAAAAAAAAAAAANjYnMAAAAACwAAAAAAAAAAAAAAA2licwAAAAALAAAAAAAAAAAAAAAFdG90YWwAAAAAAAALAAAAAAAAAE1BcyBsaW5oYXMgZGEgbm90YSwgY29tbyBvIGZvcm5lY2Vkb3IgYXMgaW5mb3Jtb3UgKHBhcmEgYSBhdWRpdG9yaWEgZG8gZmlzY28pLgAAAAAAAAZsaW5oYXMAAAAAA+oAAAfQAAAABUxpbmhhAAAAAAAAAAAAAAI=", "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", "AAAAAAAAAPFSZW5vdmEgbyBwcmF6byBkZSB2aWRhIGRvIHJvdGVhZG9yOiBhIGluc3TDom5jaWEgZSwgY29tIGVsYSwgbyBjw7NkaWdvIChvIFdBU00sIHF1ZSDDqSBvIHF1ZQpwZXNhKS4gUXVhbHF1ZXIgdW0gcG9kZSBjaGFtYXI7IG8gUFNQIHJvZGEgaXNzbyBudW0gam9iIHBlcmnDs2RpY28gKHNjcmlwdHMvcmVub3Zhci5zaCksCnBhcmEgcXVlIG5lbmh1bWEgb3BlcmHDp8OjbyBkZSBjbGllbnRlIHBhZ3VlIGEgcmVub3Zhw6fDo28uAAAAAAAAB3Jlbm92YXIAAAAAAAAAAAA=", "AAAAAAAAAU5DYW5jZWxhIGEgY29icmFuw6dhIGUgZGV2b2x2ZSBhbyBjb21wcmFkb3IgbyBxdWUgZWxlIHBhZ291LiBgcXVlbWAgw6kgbyBmb3JuZWNlZG9yIChhCnF1YWxxdWVyIG1vbWVudG8gYW50ZXMgZGEgbGlxdWlkYcOnw6NvKSBvdSBvIGNvbXByYWRvciAoYWJlcnRhIG91IHBhcmNpYWw6IGRlcG9pcyBkbwp2ZW5jaW1lbnRvOyBxdWl0YWRhOiA3IGRpYXMgZGVwb2lzIGRhIHF1aXRhw6fDo28pLiBBIG5vdGEgZmljYSBsaXZyZSBwYXJhIHVtYSBjb2JyYW7Dp2Egbm92YS4KU2UgYSBkZXZvbHXDp8OjbyBmYWxoYXIgKGNvbXByYWRvciBzdXNwZW5zbyBwZWxvIGVtaXNzb3IpLCBuYWRhIG11ZGEuAAAAAAAIY2FuY2VsYXIAAAACAAAAAAAAAAJpZAAAAAAABgAAAAAAAAAEcXVlbQAAABMAAAABAAAD6QAAAAsAAAfQAAAABEVycm8=", "AAAAAAAAAAAAAAAIY29icmFuY2EAAAABAAAAAAAAAAJpZAAAAAAABgAAAAEAAAPoAAAH0AAAAAhDb2JyYW5jYQ==", "AAAAAAAAAKxMaXF1aWRhIHVtYSBjb2JyYW7Dp2EgcXVpdGFkYTogY29tcGVuc2EgbyBjcsOpZGl0byBkbyBmb3JuZWNlZG9yIG5hIGFwdXJhw6fDo28gZSBkaXZpZGUgbwpkaW5oZWlybyBlbnRyZSBvIGZvcm5lY2Vkb3IsIGEgUmVjZWl0YSBlIG8gQ29taXTDqiBHZXN0b3IuIFF1YWxxdWVyIHVtIHBvZGUgcGVkaXIuAAAACGxpcXVpZGFyAAAAAQAAAAAAAAACaWQAAAAAAAYAAAABAAAD6QAAB9AAAAAKTGlxdWlkYWNhbwAAAAAH0AAAAARFcnJv", "AAAAAAAAAHVgYXRpdm9gOiBvIFNBQyBkbyBUUkVBTC4gYHJlZ3Jhc2AgZSBgYXB1cmFjYW9gOiBvcyBvdXRyb3MgZG9pcyBjb250cmF0b3MuCmByZmJgIGUgYGNnaWJzYDogcXVlbSByZWNlYmUgYSBDQlMgZSBvIElCUy4AAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAUAAAAAAAAABWF0aXZvAAAAAAAAEwAAAAAAAAAGcmVncmFzAAAAAAATAAAAAAAAAAhhcHVyYWNhbwAAABMAAAAAAAAAA3JmYgAAAAATAAAAAAAAAAVjZ2licwAAAAAAABMAAAAA"]),
      options
    );
  }

   static deploy<T = Client>(args: { ativo: string | Address; regras: string | Address; apuracao: string | Address; rfb: string | Address; cgibs: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    pagar : this.txFromJson<Result<Estado, Erro>>,  emitir : this.txFromJson<Result<bigint, Erro>>,  ligado : this.txFromJson<boolean>,  renovar : this.txFromJson<void>,  cancelar : this.txFromJson<Result<bigint, Erro>>,  cobranca : this.txFromJson<Cobranca | null>,  liquidar : this.txFromJson<Result<Liquidacao, Erro>>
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