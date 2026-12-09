import {Categoria, Aliquotas} from './types.js';
import {Spec, AssembledTransaction, Client as ContractClient, ClientOptions as ContractClientOptions, MethodOptions, ExternalExecutableRef} from '@stellar/stellar-sdk/contract';
import {Address} from '@stellar/stellar-sdk';

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export interface Client {
  admin(options?: MethodOptions): Promise<AssembledTransaction<string>>;
  /**
   * Renova o prazo de vida das regras (a instância e o código). Qualquer um pode chamar; o
   * fisco roda isso num job periódico (scripts/renovar.sh).
   */
  renovar(options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Troca o código deste contrato pelo WASM de hash `new_wasm_hash`, já enviado à rede. Só o
   * fisco. (O nome do parâmetro é o que o `ctg upgrade` passa, sem opção para mudar.)
   */
  upgrade(args: { new_wasm_hash: Uint8Array }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
  /**
   * Ano das alíquotas desta versão.
   */
  vigencia(options?: MethodOptions): Promise<AssembledTransaction<number>>;
  aliquotas(args: { categoria: Categoria }, options?: MethodOptions): Promise<AssembledTransaction<Aliquotas>>;
  /**
   * Passa a administração a `novo`. Assinam o fisco atual e o novo (o novo prova que
   * controla a conta, para a administração não ir parar num endereço errado).
   */
  trocar_admin(args: { novo: string | Address }, options?: MethodOptions): Promise<AssembledTransaction<void>>;
}

// eslint-disable-next-line @typescript-eslint/no-unsafe-declaration-merging -- intentional: Client is both the typed interface and the ContractClient subclass that dispatches its methods via Proxy.
export class Client extends ContractClient {
  constructor(public readonly options: ContractClientOptions) {
    super(
      new Spec(["AAAAAQAAAAAAAAAAAAAACUFsaXF1b3RhcwAAAAAAAAIAAAAAAAAAB2Nic19wcG0AAAAABAAAAAAAAAAHaWJzX3BwbQAAAAAE", "AAAAAgAAAAAAAAAAAAAACUNhdGVnb3JpYQAAAAAAAAMAAAAAAAAAAAAAAAZQYWRyYW8AAAAAAAAAAAAAAAAAClJlZHV6aWRhNjAAAAAAAAAAAAAAAAAABFplcm8=", "AAAAAAAAAAAAAAAFYWRtaW4AAAAAAAAAAAAAAQAAABM=", "AAAAAAAAAJFSZW5vdmEgbyBwcmF6byBkZSB2aWRhIGRhcyByZWdyYXMgKGEgaW5zdMOibmNpYSBlIG8gY8OzZGlnbykuIFF1YWxxdWVyIHVtIHBvZGUgY2hhbWFyOyBvCmZpc2NvIHJvZGEgaXNzbyBudW0gam9iIHBlcmnDs2RpY28gKHNjcmlwdHMvcmVub3Zhci5zaCkuAAAAAAAAB3Jlbm92YXIAAAAAAAAAAAA=", "AAAAAAAAALJUcm9jYSBvIGPDs2RpZ28gZGVzdGUgY29udHJhdG8gcGVsbyBXQVNNIGRlIGhhc2ggYG5ld193YXNtX2hhc2hgLCBqw6EgZW52aWFkbyDDoCByZWRlLiBTw7MgbwpmaXNjby4gKE8gbm9tZSBkbyBwYXLDom1ldHJvIMOpIG8gcXVlIG8gYGN0ZyB1cGdyYWRlYCBwYXNzYSwgc2VtIG9ww6fDo28gcGFyYSBtdWRhci4pAAAAAAAHdXBncmFkZQAAAAABAAAAAAAAAA1uZXdfd2FzbV9oYXNoAAAAAAAD7gAAACAAAAAA", "AAAAAAAAACFBbm8gZGFzIGFsw61xdW90YXMgZGVzdGEgdmVyc8Ojby4AAAAAAAAIdmlnZW5jaWEAAAAAAAAAAQAAAAQ=", "AAAAAAAAAAAAAAAJYWxpcXVvdGFzAAAAAAAAAQAAAAAAAAAJY2F0ZWdvcmlhAAAAAAAH0AAAAAlDYXRlZ29yaWEAAAAAAAABAAAH0AAAAAlBbGlxdW90YXMAAAA=", "AAAAAAAAAKBQYXNzYSBhIGFkbWluaXN0cmHDp8OjbyBhIGBub3ZvYC4gQXNzaW5hbSBvIGZpc2NvIGF0dWFsIGUgbyBub3ZvIChvIG5vdm8gcHJvdmEgcXVlCmNvbnRyb2xhIGEgY29udGEsIHBhcmEgYSBhZG1pbmlzdHJhw6fDo28gbsOjbyBpciBwYXJhciBudW0gZW5kZXJlw6dvIGVycmFkbykuAAAADHRyb2Nhcl9hZG1pbgAAAAEAAAAAAAAABG5vdm8AAAATAAAAAA==", "AAAAAAAAADVgYWRtaW5gOiBxdWVtIHBvZGUgYXR1YWxpemFyIGFzIGFsw61xdW90YXMgKG8gZmlzY28pLgAAAAAAAA1fX2NvbnN0cnVjdG9yAAAAAAAAAQAAAAAAAAAFYWRtaW4AAAAAAAATAAAAAA=="]),
      options
    );
  }

   static deploy<T = Client>(args: { admin: string | Address }, options: MethodOptions & Omit<ContractClientOptions, 'contractId'> & { salt?: Uint8Array; address?: string; } & ({ wasmHash: Uint8Array | string; format?: "hex" | "base64"; externalRef?: never; } | { externalRef: ExternalExecutableRef; wasmHash?: never; format?: never; })): Promise<AssembledTransaction<T>> {
    return ContractClient.deploy(args, options);
  }
  public readonly fromJson = {
    admin : this.txFromJson<string>,  renovar : this.txFromJson<void>,  upgrade : this.txFromJson<void>,  vigencia : this.txFromJson<number>,  aliquotas : this.txFromJson<Aliquotas>,  trocar_admin : this.txFromJson<void>
  };

  /** @deprecated Use fromJson instead. */
  public readonly fromJSON = this.fromJson;

}