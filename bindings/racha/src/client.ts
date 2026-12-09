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
   * O fornecedor emite a cobrança de uma nota: o hash da chave de acesso, a data de emissão, o
   * fuso dela (horas atrás do UTC, como no dhEmi da NF-e) e as linhas (os itens com o mesmo
   * valor e a mesma categoria, com a CBS, o IBS estadual e o IBS municipal destacados em cada
   * item). Quem origina a transação informa ao PSP os valores dos tributos (LC 214/2025, art.
   * 32, §1º, II). O roteador confere cada item com as alíquotas do ano da nota, no fuso dela: no
   * máximo meio centavo de diferença, o arredondamento da NF-e. A nota tem de ser de até 90 dias
   * atrás (com 10 minutos de folga de relógio para a frente); uma nota cancelada volta só igual.
   * Quem paga não escolhe a categoria nem o imposto. Devolve o número da cobrança.
   */
  emitir(args: { fornecedor: string | Address; comprador: string | Address; nfe: Uint8Array; emissao: bigint; fuso: number; vencimento: bigint; linhas: Array<Linha> }, options?: MethodOptions): Promise<AssembledTransaction<Result<bigint, Erro>>>;
  /**
   * O roteador está ligado exatamente a este ativo, a estas regras, a esta apuração e a
   * estes destinos do imposto? (Leitura do `ctg smoke`.)
   */
  ligado(args: { ativo: string | Address; regras: string | Address; apuracao: string | Address; rfb: string | Address; cgibs: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<boolean>>;
  /**
   * Número da última cobrança emitida (0 antes da primeira): o painel do PSP lê as mais recentes.
   */
  ultima(options?: MethodOptions): Promise<AssembledTransaction<bigint>>;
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
      new Spec(["AAAABAAAAAAAAAAAAAAABEVycm8AAAAVAAAArlZhbG9yIG91IGltcG9zdG8gbmVnYXRpdm8sIHplcm8gKG8gdmFsb3IpLCBmb3JhIGRvcyBjZW50YXZvcyBpbnRlaXJvcyBvdSBhY2ltYSBkbyBxdWUgdW1hCmNvbnRhIFN0ZWxsYXIgZ3VhcmRhIChpNjQpLCBjb250YW5kbyBvIGltcG9zdG87IG91IGxpbmhhcyBlIGl0ZW5zIGFsw6ltIGRvcyBsaW1pdGVzLgAAAAAADVZhbG9ySW52YWxpZG8AAAAAAAABAAAAS0rDoSBleGlzdGUgY29icmFuw6dhIGVtIGFiZXJ0bywgcXVpdGFkYSBvdSBsaXF1aWRhZGEgcGFyYSBlc3RhIG5vdGEgZmlzY2FsLgAAAAALTmZlUmVwZXRpZGEAAAAAAgAAAAAAAAATQ29icmFuY2FJbmV4aXN0ZW50ZQAAAAADAAAANEEgb3BlcmHDp8OjbyBuw6NvIHZhbGUgbm8gZXN0YWRvIGF0dWFsIGRhIGNvYnJhbsOnYS4AAAAORXN0YWRvSW52YWxpZG8AAAAAAAQAAAArTyBwYWdhbWVudG8gcGFzc2FyaWEgZG8gdG90YWwgZGEgY29icmFuw6dhLgAAAAAMQWNpbWFEb1RvdGFsAAAABQAAAD9RdWVtIHBlZGl1IG8gY2FuY2VsYW1lbnRvIG7Do28gw6kgbyBmb3JuZWNlZG9yIG5lbSBvIGNvbXByYWRvci4AAAAADU5hb0F1dG9yaXphZG8AAAAAAAAGAAAATU8gY29tcHJhZG9yIHPDsyBjYW5jZWxhIHVtYSBjb2JyYW7Dp2EgYWJlcnRhIG91IHBhcmNpYWwgZGVwb2lzIGRvIHZlbmNpbWVudG8uAAAAAAAAEUFudGVzRG9WZW5jaW1lbnRvAAAAAAAABwAAAAAAAAAMTWVzbWFFbXByZXNhAAAACAAAAAAAAAARVmVuY2ltZW50b1Bhc3NhZG8AAAAAAAAJAAAAU08gYXRpdm8gcmVjdXNvdSBvIHBhZ2FtZW50byAoc2VtIHNhbGRvLCBvdSBjb21wcmFkb3Igc2VtIGF1dG9yaXphw6fDo28gZG8gZW1pc3NvcikuAAAAABFQYWdhbWVudG9SZWN1c2FkbwAAAAAAAAoAAACfTyBhdGl2byByZWN1c291IHVtYSB0cmFuc2ZlcsOqbmNpYSBkYSBsaXF1aWRhw6fDo28gb3UgZG8gY2FuY2VsYW1lbnRvIChkZXN0aW5vIHNlbQphdXRvcml6YcOnw6NvIGRvIGVtaXNzb3IpOiBuYWRhIGZvaSBmZWl0bywgZSBkw6EgcGFyYSB0ZW50YXIgZGUgbm92byBkZXBvaXMuAAAAABVUcmFuc2ZlcmVuY2lhUmVjdXNhZGEAAAAAAAALAAAAUE8gc2lzdGVtYSBkZSBhcHVyYcOnw6NvIHJlY3Vzb3UgYSBvcGVyYcOnw6NvIChwb3IgZXhlbXBsbywgUFNQIG7Do28gYXV0b3JpemFkbykuAAAAD0FwdXJhY2FvUmVjdXNvdQAAAAAMAAAAV0EgY29icmFuw6dhIHF1aXRhZGEgYWluZGEgZXN0w6Egbm8gcHJhem8gZGUgbGlxdWlkYcOnw6NvICg3IGRpYXMgZGVwb2lzIGRhIHF1aXRhw6fDo28pLgAAAAARTGlxdWlkYWNhb05vUHJhem8AAAAAAAANAAAAN1ZlbmNpbWVudG8gYSBtYWlzIGRlIDE4MCBkaWFzIGRhIGVtaXNzw6NvIGRhIGNvYnJhbsOnYS4AAAAAElZlbmNpbWVudG9EaXN0YW50ZQAAAAAADgAAAElPIGZvcm5lY2Vkb3Igb3UgYSBub3RhIGluZm9ybWFkb3Mgbm8gcGFnYW1lbnRvIG7Do28gc8OjbyBvcyBkYSBjb2JyYW7Dp2EuAAAAAAAAEUNvYnJhbmNhRGlmZXJlbnRlAAAAAAAADwAAAHNPIGltcG9zdG8gZGVzdGFjYWRvIG51bSBpdGVtIGRpZmVyZSBkbyBjYWxjdWxhZG8gcGVsYSBhbMOtcXVvdGEgZW0gbWFpcyBkZSBtZWlvIGNlbnRhdm8KKG8gYXJyZWRvbmRhbWVudG8gZGEgTkYtZSkuAAAAABFJbXBvc3RvRGl2ZXJnZW50ZQAAAAAAABAAAABaQSBub3RhIMOpIGRvIGZ1dHVybyAobWFpcyBkZSAxMCBtaW51dG9zIMOgIGZyZW50ZSBkbyBsZWRnZXIpIG91IGRlIG1haXMgZGUgOTAgZGlhcyBhdHLDoXMuAAAAAAASRW1pc3Nhb0ZvcmFEb1ByYXpvAAAAAAARAAAAPE8gY29udHJhdG8gZGUgcmVncmFzIG7Do28gdGVtIGFsw61xdW90YXMgcGFyYSBvIGFubyBkYSBub3RhLgAAAA5Bbm9TZW1BbGlxdW90YQAAAAAAEgAAADlPIGNvbnRyYXRvIGRlIHJlZ3JhcyByZWN1c291IGEgY29uc3VsdGEgcG9yIG91dHJvIG1vdGl2by4AAAAAAAAPUmVncmFzUmVjdXNhcmFtAAAAABMAAAB/QSBub3RhLCBqw6EgY29icmFkYSBhbnRlcyAoZSBjYW5jZWxhZGEpLCB2b2x0YSBkaWZlcmVudGU6IG91dHJhIGRhdGEgZGUgZW1pc3PDo28sIG91dHJvCmZ1c28sIG91dHJvIGNvbXByYWRvciBvdSBvdXRyYXMgbGluaGFzLgAAAAANTm90YURpZmVyZW50ZQAAAAAAABQAAABETyBmdXNvIGRhIG5vdGEgbsOjbyDDqSB1bSBkb3MgZG8gQnJhc2lsICgyIGEgNSBob3JhcyBhdHLDoXMgZG8gVVRDKS4AAAAMRnVzb0ludmFsaWRvAAAAFQ==", "AAAABQAAAAAAAAAAAAAABFBhZ2EAAAABAAAABHBhZ2EAAAADAAAAAAAAAAJpZAAAAAAABgAAAAEAAAAAAAAAB3F1YW50aWEAAAAACwAAAAAAAAAAAAAABHBhZ28AAAALAAAAAAAAAAI=", "AAAAAQAAAKBVbWEgbGluaGEgZGEgY29icmFuw6dhOiBvcyBpdGVucyBkYSBub3RhIGNvbSBvIG1lc21vIHZhbG9yIGUgYSBtZXNtYSBjYXRlZ29yaWEuIEEgTkYtZSBjYWxjdWxhCmUgYXJyZWRvbmRhIG8gaW1wb3N0byBkZSBjYWRhIGl0ZW0sIGUgbyByb3RlYWRvciBjb25mZXJlIGNhZGEgdW0uAAAAAAAAAAVMaW5oYQAAAAAAAAYAAAAAAAAACWNhdGVnb3JpYQAAAAAAB9AAAAAJQ2F0ZWdvcmlhAAAAAAAAUUNCUywgSUJTIGVzdGFkdWFsIGUgSUJTIG11bmljaXBhbCBkZXN0YWNhZG9zIGVtIGNhZGEgaXRlbSAoZW0gY2VudGF2b3MgaW50ZWlyb3MpLgAAAAAAAAhjYnNfaXRlbQAAAAsAAAAAAAAADGlic19tdW5faXRlbQAAAAsAAAAAAAAAC2lic191Zl9pdGVtAAAAAAsAAAA3UXVhbnRvcyBpdGVucyBkYSBub3RhIHTDqm0gZXNzZSB2YWxvciBlIGVzc2EgY2F0ZWdvcmlhLgAAAAAFaXRlbnMAAAAAAAAEAAAAXlZhbG9yIGRlIGNhZGEgaXRlbSAoYSBiYXNlIGRlIGPDoWxjdWxvIGRlbGUgbmEgTkYtZSwgZW0gY2VudGF2b3MgaW50ZWlyb3MpLCBzZW0gbyBJQlMgZSBhIENCUy4AAAAAAAp2YWxvcl9pdGVtAAAAAAAL", "AAAAAgAAAAAAAAAAAAAABkVzdGFkbwAAAAAABQAAAAAAAAAAAAAABkFiZXJ0YQAAAAAAAAAAAAAAAAAHUGFyY2lhbAAAAAAAAAAAAAAAAAdRdWl0YWRhAAAAAAAAAAAAAAAACUxpcXVpZGFkYQAAAAAAAAAAAAAAAAAACUNhbmNlbGFkYQAAAA==", "AAAABQAAAAAAAAAAAAAAB0VtaXRpZGEAAAAAAQAAAAdlbWl0aWRhAAAAAA0AAAAAAAAAAmlkAAAAAAAGAAAAAQAAAAAAAAAKZm9ybmVjZWRvcgAAAAAAEwAAAAAAAAAAAAAACWNvbXByYWRvcgAAAAAAABMAAAAAAAAAAAAAAANuZmUAAAAD7gAAACAAAAAAAAAApEEgZGF0YSBlIG8gZnVzbyBkYSBlbWlzc8OjbyBkYSBORi1lLCBjb21vIG8gZm9ybmVjZWRvciBvcyBpbmZvcm1vdTogZXNjb2xoZW0gbyBhbm8gZGFzCmFsw61xdW90YXMgKGB2aWdlbmNpYWApLCBlIG8gZmlzY28gb3MgY29uZmVyZSBjb20gbyBkaEVtaSBkYSBub3RhIGF1dG9yaXphZGEuAAAAB2VtaXNzYW8AAAAABgAAAAAAAAAAAAAABGZ1c28AAAAEAAAAAAAAAAAAAAAKdmVuY2ltZW50bwAAAAAABgAAAAAAAAAAAAAACHZpZ2VuY2lhAAAABAAAAAAAAAAAAAAABXZhbG9yAAAAAAAACwAAAAAAAAAAAAAAA2NicwAAAAALAAAAAAAAAAAAAAADaWJzAAAAAAsAAAAAAAAAAAAAAAV0b3RhbAAAAAAAAAsAAAAAAAAATUFzIGxpbmhhcyBkYSBub3RhLCBjb21vIG8gZm9ybmVjZWRvciBhcyBpbmZvcm1vdSAocGFyYSBhIGF1ZGl0b3JpYSBkbyBmaXNjbykuAAAAAAAABmxpbmhhcwAAAAAD6gAAB9AAAAAFTGluaGEAAAAAAAAAAAAAAg==", "AAAAAQAAAAAAAAAAAAAACENvYnJhbmNhAAAADgAAAAAAAAADY2JzAAAAAAsAAAAAAAAACWNvbXByYWRvcgAAAAAAABMAAAAhRW1pc3PDo28gZGEgTkYtZSAoc2VndW5kb3MgVW5peCkuAAAAAAAAB2VtaXNzYW8AAAAABgAAAAAAAAAGZXN0YWRvAAAAAAfQAAAABkVzdGFkbwAAAAAAAAAAAApmb3JuZWNlZG9yAAAAAAATAAAAREZ1c28gZGEgZW1pc3PDo28sIGVtIGhvcmFzIGF0csOhcyBkbyBVVEMgKG8gZG8gY2FtcG8gZGhFbWkgZGEgTkYtZSkuAAAABGZ1c28AAAAEAAAAAAAAAANpYnMAAAAACwAAACBIYXNoIGRhIGNoYXZlIGRlIGFjZXNzbyBkYSBORi1lLgAAAANuZmUAAAAD7gAAACAAAAAAAAAABHBhZ28AAAALAAAARVF1YW5kbyBhIGNvYnJhbsOnYSBmaWNvdSBxdWl0YWRhIChzZWd1bmRvcyBkbyBsZWRnZXI7IDAgYW50ZXMgZGlzc28pLgAAAAAAAApxdWl0YWRhX2VtAAAAAAAGAAAAAAAAAAV0b3RhbAAAAAAAAAsAAABYVmFsb3IgZGEgb3BlcmHDp8OjbyAoc29tYSBkYXMgbGluaGFzKSwgc2VtIG8gSUJTIGUgYSBDQlMgKHF1ZSBzw6NvIGNvYnJhZG9zICJwb3IgZm9yYSIpLgAAAAV2YWxvcgAAAAAAAAsAAAATU2VndW5kb3MgZG8gbGVkZ2VyLgAAAAAKdmVuY2ltZW50bwAAAAAABgAAADVBbm8gZGEgbm90YSwgbyBkYXMgYWzDrXF1b3RhcyB1c2FkYXMgbmEgY29uZmVyw6puY2lhLgAAAAAAAAh2aWdlbmNpYQAAAAQ=", "AAAAAQAAAAAAAAAAAAAACFRyaWJ1dG9zAAAAAgAAAAAAAAADY2JzAAAAAAsAAAAAAAAAA2licwAAAAAL", "AAAAAQAAAAAAAAAAAAAACUFsaXF1b3RhcwAAAAAAAAMAAAAAAAAAB2Nic19wcG0AAAAABAAAAAAAAAALaWJzX211bl9wcG0AAAAABAAAAAAAAAAKaWJzX3VmX3BwbQAAAAAABA==", "AAAAAgAAAAAAAAAAAAAACUNhdGVnb3JpYQAAAAAAAAMAAAAAAAAAAAAAAAZQYWRyYW8AAAAAAAAAAAAAAAAAClJlZHV6aWRhNjAAAAAAAAAAAAAAAAAABFplcm8=", "AAAABQAAAAAAAAAAAAAACUNhbmNlbGFkYQAAAAAAAAEAAAAJY2FuY2VsYWRhAAAAAAAAAgAAAAAAAAACaWQAAAAAAAYAAAABAAAAAAAAAAlkZXZvbHZpZG8AAAAAAAALAAAAAAAAAAI=", "AAAABQAAAAAAAAAAAAAACUxpcXVpZGFkYQAAAAAAAAEAAAAJbGlxdWlkYWRhAAAAAAAABgAAAAAAAAACaWQAAAAAAAYAAAABAAAAAAAAAApmb3JuZWNlZG9yAAAAAAALAAAAAAAAAAAAAAADcmZiAAAAAAsAAAAAAAAAAAAAAAVjZ2licwAAAAAAAAsAAAAAAAAAAAAAAA5jb21wZW5zYWRvX2NicwAAAAAACwAAAAAAAAAAAAAADmNvbXBlbnNhZG9faWJzAAAAAAALAAAAAAAAAAI=", "AAAAAQAAAN5PIHF1ZSBvIHJvdGVhZG9yIGd1YXJkYSBzb2JyZSBjYWRhIG5vdGEgZGUgY2FkYSBmb3JuZWNlZG9yOiBhIMO6bHRpbWEgY29icmFuw6dhIGRlbGEsIGEgZGF0YSBkZQplbWlzc8OjbywgbyBoYXNoIGRvIGNvbnRlw7pkbyBjb20gcXVlIGZvaSBjb2JyYWRhIChjb21wcmFkb3IsIGZ1c28gZSBsaW5oYXMpIGUgc2UgZWxhIGVzdMOhIGxpdnJlCihhIGNvYnJhbsOnYSBmb2kgY2FuY2VsYWRhKS4AAAAAAAAAAAAKSW5kaWNlTm90YQAAAAAABAAAAAAAAAAIY29icmFuY2EAAAAGAAAAAAAAAAhjb250ZXVkbwAAA+4AAAAgAAAAAAAAAAdlbWlzc2FvAAAAAAYAAAAAAAAABWxpdnJlAAAAAAAAAQ==", "AAAAAQAAAC1QYXJhIG9uZGUgZm9pIG8gZGluaGVpcm8gZGUgdW1hIGxpcXVpZGHDp8Ojby4AAAAAAAAAAAAACkxpcXVpZGFjYW8AAAAAAAQAAAAAAAAABWNnaWJzAAAAAAAACwAAAAAAAAAKY29tcGVuc2FkbwAAAAAH0AAAAAhUcmlidXRvcwAAAAAAAAAKZm9ybmVjZWRvcgAAAAAACwAAAAAAAAADcmZiAAAAAAs=", "AAAAAAAAAOxPIGNvbXByYWRvciBwYWdhIGBxdWFudGlhYCBkYSBjb2JyYW7Dp2EgYGlkYDsgbyBkaW5oZWlybyBmaWNhIGd1YXJkYWRvIG5vIHJvdGVhZG9yLiBFbGUKaW5mb3JtYSB0YW1iw6ltIG8gZm9ybmVjZWRvciBlIGEgbm90YTogYSBhc3NpbmF0dXJhIGRlbGUgZGl6IGEgcXVlbSBlIG8gcXVlIGVzdMOhIHBhZ2FuZG8sIGUKbyBuw7ptZXJvIGRlIG91dHJhIGNvYnJhbsOnYSBuw6NvIHBhc3NhIG5vIGx1Z2FyIGRlc3RhLgAAAAVwYWdhcgAAAAAAAAQAAAAAAAAAAmlkAAAAAAAGAAAAAAAAAApmb3JuZWNlZG9yAAAAAAATAAAAAAAAAANuZmUAAAAD7gAAACAAAAAAAAAAB3F1YW50aWEAAAAACwAAAAEAAAPpAAAH0AAAAAZFc3RhZG8AAAAAB9AAAAAERXJybw==", "AAAAAAAAAt1PIGZvcm5lY2Vkb3IgZW1pdGUgYSBjb2JyYW7Dp2EgZGUgdW1hIG5vdGE6IG8gaGFzaCBkYSBjaGF2ZSBkZSBhY2Vzc28sIGEgZGF0YSBkZSBlbWlzc8OjbywgbwpmdXNvIGRlbGEgKGhvcmFzIGF0csOhcyBkbyBVVEMsIGNvbW8gbm8gZGhFbWkgZGEgTkYtZSkgZSBhcyBsaW5oYXMgKG9zIGl0ZW5zIGNvbSBvIG1lc21vCnZhbG9yIGUgYSBtZXNtYSBjYXRlZ29yaWEsIGNvbSBhIENCUywgbyBJQlMgZXN0YWR1YWwgZSBvIElCUyBtdW5pY2lwYWwgZGVzdGFjYWRvcyBlbSBjYWRhCml0ZW0pLiBRdWVtIG9yaWdpbmEgYSB0cmFuc2HDp8OjbyBpbmZvcm1hIGFvIFBTUCBvcyB2YWxvcmVzIGRvcyB0cmlidXRvcyAoTEMgMjE0LzIwMjUsIGFydC4KMzIsIMKnMcK6LCBJSSkuIE8gcm90ZWFkb3IgY29uZmVyZSBjYWRhIGl0ZW0gY29tIGFzIGFsw61xdW90YXMgZG8gYW5vIGRhIG5vdGEsIG5vIGZ1c28gZGVsYTogbm8KbcOheGltbyBtZWlvIGNlbnRhdm8gZGUgZGlmZXJlbsOnYSwgbyBhcnJlZG9uZGFtZW50byBkYSBORi1lLiBBIG5vdGEgdGVtIGRlIHNlciBkZSBhdMOpIDkwIGRpYXMKYXRyw6FzIChjb20gMTAgbWludXRvcyBkZSBmb2xnYSBkZSByZWzDs2dpbyBwYXJhIGEgZnJlbnRlKTsgdW1hIG5vdGEgY2FuY2VsYWRhIHZvbHRhIHPDsyBpZ3VhbC4KUXVlbSBwYWdhIG7Do28gZXNjb2xoZSBhIGNhdGVnb3JpYSBuZW0gbyBpbXBvc3RvLiBEZXZvbHZlIG8gbsO6bWVybyBkYSBjb2JyYW7Dp2EuAAAAAAAABmVtaXRpcgAAAAAABwAAAAAAAAAKZm9ybmVjZWRvcgAAAAAAEwAAAAAAAAAJY29tcHJhZG9yAAAAAAAAEwAAAAAAAAADbmZlAAAAA+4AAAAgAAAAAAAAAAdlbWlzc2FvAAAAAAYAAAAAAAAABGZ1c28AAAAEAAAAAAAAAAp2ZW5jaW1lbnRvAAAAAAAGAAAAAAAAAAZsaW5oYXMAAAAAA+oAAAfQAAAABUxpbmhhAAAAAAAAAQAAA+kAAAAGAAAH0AAAAARFcnJv", "AAAAAAAAAItPIHJvdGVhZG9yIGVzdMOhIGxpZ2FkbyBleGF0YW1lbnRlIGEgZXN0ZSBhdGl2bywgYSBlc3RhcyByZWdyYXMsIGEgZXN0YSBhcHVyYcOnw6NvIGUgYQplc3RlcyBkZXN0aW5vcyBkbyBpbXBvc3RvPyAoTGVpdHVyYSBkbyBgY3RnIHNtb2tlYC4pAAAAAAZsaWdhZG8AAAAAAAUAAAAAAAAABWF0aXZvAAAAAAAAEwAAAAAAAAAGcmVncmFzAAAAAAATAAAAAAAAAAhhcHVyYWNhbwAAABMAAAAAAAAAA3JmYgAAAAATAAAAAAAAAAVjZ2licwAAAAAAABMAAAABAAAAAQ==", "AAAAAAAAAGFOw7ptZXJvIGRhIMO6bHRpbWEgY29icmFuw6dhIGVtaXRpZGEgKDAgYW50ZXMgZGEgcHJpbWVpcmEpOiBvIHBhaW5lbCBkbyBQU1AgbMOqIGFzIG1haXMgcmVjZW50ZXMuAAAAAAAABnVsdGltYQAAAAAAAAAAAAEAAAAG", "AAAAAAAAAPFSZW5vdmEgbyBwcmF6byBkZSB2aWRhIGRvIHJvdGVhZG9yOiBhIGluc3TDom5jaWEgZSwgY29tIGVsYSwgbyBjw7NkaWdvIChvIFdBU00sIHF1ZSDDqSBvIHF1ZQpwZXNhKS4gUXVhbHF1ZXIgdW0gcG9kZSBjaGFtYXI7IG8gUFNQIHJvZGEgaXNzbyBudW0gam9iIHBlcmnDs2RpY28gKHNjcmlwdHMvcmVub3Zhci5zaCksCnBhcmEgcXVlIG5lbmh1bWEgb3BlcmHDp8OjbyBkZSBjbGllbnRlIHBhZ3VlIGEgcmVub3Zhw6fDo28uAAAAAAAAB3Jlbm92YXIAAAAAAAAAAAA=", "AAAAAAAAAU5DYW5jZWxhIGEgY29icmFuw6dhIGUgZGV2b2x2ZSBhbyBjb21wcmFkb3IgbyBxdWUgZWxlIHBhZ291LiBgcXVlbWAgw6kgbyBmb3JuZWNlZG9yIChhCnF1YWxxdWVyIG1vbWVudG8gYW50ZXMgZGEgbGlxdWlkYcOnw6NvKSBvdSBvIGNvbXByYWRvciAoYWJlcnRhIG91IHBhcmNpYWw6IGRlcG9pcyBkbwp2ZW5jaW1lbnRvOyBxdWl0YWRhOiA3IGRpYXMgZGVwb2lzIGRhIHF1aXRhw6fDo28pLiBBIG5vdGEgZmljYSBsaXZyZSBwYXJhIHVtYSBjb2JyYW7Dp2Egbm92YS4KU2UgYSBkZXZvbHXDp8OjbyBmYWxoYXIgKGNvbXByYWRvciBzdXNwZW5zbyBwZWxvIGVtaXNzb3IpLCBuYWRhIG11ZGEuAAAAAAAIY2FuY2VsYXIAAAACAAAAAAAAAAJpZAAAAAAABgAAAAAAAAAEcXVlbQAAABMAAAABAAAD6QAAAAsAAAfQAAAABEVycm8=", "AAAAAAAAAAAAAAAIY29icmFuY2EAAAABAAAAAAAAAAJpZAAAAAAABgAAAAEAAAPoAAAH0AAAAAhDb2JyYW5jYQ==", "AAAAAAAAAKxMaXF1aWRhIHVtYSBjb2JyYW7Dp2EgcXVpdGFkYTogY29tcGVuc2EgbyBjcsOpZGl0byBkbyBmb3JuZWNlZG9yIG5hIGFwdXJhw6fDo28gZSBkaXZpZGUgbwpkaW5oZWlybyBlbnRyZSBvIGZvcm5lY2Vkb3IsIGEgUmVjZWl0YSBlIG8gQ29taXTDqiBHZXN0b3IuIFF1YWxxdWVyIHVtIHBvZGUgcGVkaXIuAAAACGxpcXVpZGFyAAAAAQAAAAAAAAACaWQAAAAAAAYAAAABAAAD6QAAB9AAAAAKTGlxdWlkYWNhbwAAAAAH0AAAAARFcnJv", "AAAAAAAAAHVgYXRpdm9gOiBvIFNBQyBkbyBUUkVBTC4gYHJlZ3Jhc2AgZSBgYXB1cmFjYW9gOiBvcyBvdXRyb3MgZG9pcyBjb250cmF0b3MuCmByZmJgIGUgYGNnaWJzYDogcXVlbSByZWNlYmUgYSBDQlMgZSBvIElCUy4AAAAAAAANX19jb25zdHJ1Y3RvcgAAAAAAAAUAAAAAAAAABWF0aXZvAAAAAAAAEwAAAAAAAAAGcmVncmFzAAAAAAATAAAAAAAAAAhhcHVyYWNhbwAAABMAAAAAAAAAA3JmYgAAAAATAAAAAAAAAAVjZ2licwAAAAAAABMAAAAA"]),
      options
    );
  }

   static deploy<T = Client>(args: { ativo: string | Address; regras: string | Address; apuracao: string | Address; rfb: string | Address; cgibs: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    pagar : this.txFromJson<Result<Estado, Erro>>,  emitir : this.txFromJson<Result<bigint, Erro>>,  ligado : this.txFromJson<boolean>,  ultima : this.txFromJson<bigint>,  renovar : this.txFromJson<void>,  cancelar : this.txFromJson<Result<bigint, Erro>>,  cobranca : this.txFromJson<Cobranca | null>,  liquidar : this.txFromJson<Result<Liquidacao, Erro>>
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