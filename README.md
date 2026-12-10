# Racha

**O split payment da reforma tributária num pagamento entre empresas, na Stellar.** O fornecedor emite a cobrança de uma nota fiscal; o comprador paga em reais de teste (TREAL, um ativo da Stellar com autorização do emissor); na liquidação, o próprio pagamento se divide entre o fornecedor, a Receita Federal (CBS) e o Comitê Gestor do IBS, já descontando o crédito que o fornecedor acumulou nas compras dele, e o comprador ganha o crédito da nota. É o mecanismo dos arts. 31 a 35 da LC 214/2025; a Receita anunciou os testes com os PSPs a partir de 15/10/2026.

Projeto do Arthur Araújo para a trilha **Payments & Real-World Assets** do Latam Caatinga Bounties. Feito com ajuda do Claude Code (Anthropic).

**Vídeo da demonstração (2:25):** https://youtu.be/e3vvPAL5UlQ

> **English summary**
>
> - **Video (2:25, narrated in Portuguese):** https://youtu.be/e3vvPAL5UlQ
> - **What it is.** Brazil's tax-reform *split payment* (CBS and IBS, Complementary Law 214/2025) for B2B payments on Stellar testnet. A supplier bills an invoice; the buyer pays it, at once or in parts, in TREAL, a test asset that requires issuer authorization, used through its Stellar Asset Contract; settlement splits the money between the supplier, the federal revenue and the IBS committee in one transaction, after offsetting the supplier's tax credits, and books the buyer's credit.
> - **Contracts.** `regras` (tax rates per year and category, upgraded in place with `ctg upgrade` to add 2027), `apuracao` (the credits ledger, written only by authorized payment providers) and `racha` (the router: charges, escrowed payments, settlement and cancellation, with no admin and no upgrade). The tax stated on each invoice item is checked against the rates of the invoice's year, as the NF-e rounds it.
> - **Failures and partial states.** A payment the asset rejects fails on-chain and changes nothing; partial payments stay escrowed; cancelling refunds the buyer; a settlement that cannot pay any party reverts as a whole and can be retried; if nobody settles a paid charge within 7 days, the buyer can cancel it and take the money back. All cases: [`docs/FALHAS.md`](docs/FALHAS.md).
> - **Caatinga.** A deploy graph with dependencies and constructor arguments, separate deployer and tax-authority roles (`ctg wire`), `ctg upgrade` with the expected hash, `ctg read --expect` checks across the demo, `ctg smoke`, `status --strict`, `inspect` and `doctor`, generated TypeScript bindings used by a payment-provider dashboard, and `ctg regression` and `ctg ci run` in GitHub Actions.
> - **Evidence.** 87 contract tests plus 7 for the 2027 rates, with a randomized invariant over 750 operations that checks the money and the credits ledger; 111 hand-written mutations, all caught, and `cargo mutants` over the three contracts, with only 4 surviving mutants, all equivalent to the original ([`docs/TESTES.md`](docs/TESTES.md)); a clean deployment from a fresh clone; per-operation costs on testnet and estimated for mainnet, including a simulated first deployment that `ctg estimate deploy` cannot price ([`docs/CUSTOS.md`](docs/CUSTOS.md)); a one-page legal mapping with declared deviations and risks ([`docs/CONFORMIDADE.md`](docs/CONFORMIDADE.md)), with the article-by-article reading in [`docs/LEI.md`](docs/LEI.md); the Caatinga friction log, 17 items with the time each cost and suggestions for the tool ([`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md)).

## Para avaliar em dez minutos

1. O [vídeo da demonstração](https://youtu.be/e3vvPAL5UlQ) (2:25) e este README até [Na testnet](#na-testnet).
2. [`docs/CONFORMIDADE.md`](docs/CONFORMIDADE.md): uma página com o que o Racha faz da lei, os sete desvios declarados, as premissas e os riscos.
3. [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md): as 21 transações da demonstração na testnet, com o resultado e a taxa de cada uma, inclusive a que falha de propósito.
4. O roteador, [`contracts/racha/src/lib.rs`](contracts/racha/src/lib.rs): `emitir` confere o imposto item a item, `liquidar` divide o pagamento em três partes.
5. [`docs/TESTES.md`](docs/TESTES.md) e [`docs/FALHAS.md`](docs/FALHAS.md): o que cada teste prova, e cada falha com o seu teste.
6. O Caatinga: a [tabela abaixo](#como-o-caatinga-foi-usado) e o [friction log](docs/FRICTION_LOG.md).
7. Sem conta nenhuma, depois de `npm ci`: `npx tsx scripts/painel.ts` lê o grafo da testnet e confere as ligações, o saldo do roteador e o prazo de vida de cada contrato.

## Onde está cada entrega

| A trilha pede | Onde |
|---|---|
| Um ativo da Stellar num contrato Soroban | O TREAL (AUTH_REQUIRED e AUTH_REVOCABLE), criado por [`scripts/ativo.sh`](scripts/ativo.sh) e movido pelo roteador pelo contrato do ativo (SAC) |
| Uma transação de ponta a ponta na testnet | [`scripts/demo.sh`](scripts/demo.sh), com o [registro](docs/evidencias/demo/demo.log) e as [transações](docs/DEMO_TXS.md) |
| Pagamentos que falham e estados parciais | [Abaixo](#falhas-e-estados-parciais) e em [`docs/FALHAS.md`](docs/FALHAS.md) |
| Custos com `ctg estimate` | [`docs/CUSTOS.md`](docs/CUSTOS.md) |
| O Caatinga na implantação e nas operações | [Abaixo](#como-o-caatinga-foi-usado) e em [`docs/METRICS.md`](docs/METRICS.md) |
| Scripts reproduzíveis, IDs e artefatos | [Do zero](#do-zero), [Na testnet](#na-testnet) e [`caatinga.artifacts.json`](caatinga.artifacts.json) |
| Conformidade e premissas de risco | [`docs/CONFORMIDADE.md`](docs/CONFORMIDADE.md) |
| Friction log | [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md) |

## Como funciona

```mermaid
flowchart LR
    F([fornecedor]) -- "emitir: nota, itens e<br/>imposto de cada item" --> R[racha<br/>roteador do PSP]
    C([comprador]) -- "pagar, em uma<br/>ou mais partes" --> R
    R -- "alíquotas do ano da nota<br/>(na emissão)" --> G[regras<br/>do fisco]
    R -- "extinguir: compensa o crédito<br/>do fornecedor e credita o comprador<br/>(na liquidação)" --> A[apuracao<br/>do fisco]
    R -- "transfer (SAC do TREAL)" --> T[(TREAL)]
    T -- "valor + compensado" --> F
    T -- "CBS que sobra" --> RFB([Receita Federal])
    T -- "IBS que sobra" --> CG([Comitê Gestor])
```

1. **Emissão.** O fornecedor emite a cobrança de uma NF-e: o hash da chave de acesso, a data e o fuso da emissão (a nota pode ter até 90 dias), o vencimento (até 180 dias) e os itens, em linhas de itens com o mesmo valor e a mesma categoria, com a CBS, o IBS estadual e o IBS municipal destacados em cada item. O roteador confere cada item com as alíquotas do ano da nota, lidas nas `regras`, como a NF-e calcula: o imposto do item arredondado ao centavo.
2. **Pagamento.** O comprador paga de uma vez ou em partes, até o vencimento, informando a cobrança, o fornecedor e a nota. O TREAL fica em custódia no roteador, e a cobrança vai de Aberta a Parcial e a Quitada.
3. **Liquidação.** Qualquer um pede (na demonstração, o PSP). A apuração compensa o crédito de CBS e de IBS do fornecedor com o imposto da nota e lança o imposto inteiro como crédito do comprador; na mesma transação, o fornecedor recebe o valor mais o compensado, e a Receita e o Comitê Gestor recebem o resto. Se qualquer parte falha, nada acontece.
4. **Cancelamento.** O fornecedor cancela antes da liquidação; o comprador, depois do vencimento, ou 7 dias depois da quitação se ninguém liquidou. O que foi pago volta ao comprador, e a nota pode ser cobrada de novo, só igual.
5. **Virada de ano.** O fisco acrescenta o ano novo à tabela das `regras` com um `ctg upgrade`, e cada nota usa as alíquotas do ano em que foi emitida, no fuso dela: uma nota de dezembro cobrada em janeiro usa as de dezembro.

| Contrato | Papel | Quem administra |
|---|---|---|
| [`regras`](contracts/regras/src/lib.rs) | Alíquotas de CBS e de IBS (estadual e municipal) por ano e por categoria (padrão, reduzida em 60%, zero). 2026: CBS 0,9% e IBS 0,1%. 2027, na feature `v2`, que mantém 2026: IBS 0,05% e 0,05% e CBS 10,4% (referência de 10,5% aprovada pelo plenário do Senado em 9/12/2026, menos 0,1 ponto). | fisco (`upgrade`, `trocar_admin`) |
| [`apuracao`](contracts/apuracao/src/lib.rs) | Créditos de cada empresa; compensação e crédito na liquidação; só PSPs autorizados escrevem. | fisco (`autorizar_psp`, `revogar_psp`, `trocar_admin`) |
| [`racha`](contracts/racha/src/lib.rs) | Cobranças, pagamentos em custódia, liquidação em três partes, cancelamento. | ninguém: só regras fixas |

O que o Racha modela da lei, onde se afasta dela e por quê está em [`docs/CONFORMIDADE.md`](docs/CONFORMIDADE.md), numa página, e em [`docs/LEI.md`](docs/LEI.md), artigo por artigo.

## Falhas e estados parciais

Em toda falha a transação inteira é desfeita: nenhuma cobrança fica pela metade e nenhum TREAL some. Os principais casos:

| Caso | O que acontece | Na testnet |
|---|---|---|
| Pagamento que o ativo recusa (sem saldo, comprador suspenso pelo emissor) | A transação falha e a cobrança não muda (`PagamentoRecusado`). | A loja assina o pagamento e o emissor a suspende antes do envio: a transação [falha na rede](docs/DEMO_TXS.md), com taxa cobrada (demonstração, 3a) |
| Pagamento em partes | Cobrança Parcial, com o dinheiro em custódia; quantia acima do total recusada. | Demonstração, 1 e 3b |
| Nota cancelada | O pago volta ao comprador e nada vai ao fisco; a nota volta numa cobrança nova, só com a mesma data, fuso, comprador e linhas (`NotaDiferente`). | Demonstração, 3b |
| Fornecedor ainda não autorizado pelo emissor | A liquidação falha inteira e a cobrança continua Quitada; depois da autorização, qualquer um liquida. | Demonstração, 3c |
| Transferência que falha no meio da liquidação | Ninguém recebe, nenhum crédito é lançado, e a cobrança continua Quitada. | Teste |
| Liquidação que nunca acontece | 7 dias depois da quitação, o comprador pode cancelar e receber tudo de volta, seja qual for o vencimento. | Teste |
| Apuração que devolve uma compensação impossível | O roteador recusa (`ApuracaoRecusou`) em vez de pagar o fornecedor errado. | Teste |

Os 19 casos, cada um com o seu teste: [`docs/FALHAS.md`](docs/FALHAS.md).

## Na testnet

| | Endereço |
|---|---|
| `regras` (vigência 2027, depois do `ctg upgrade`) | [`CDWWKLZHRDV452X44GNHVOSIEGTMZXLUWUTFVUDYOWDLNHCYMLSTJBFA`](https://stellar.expert/explorer/testnet/contract/CDWWKLZHRDV452X44GNHVOSIEGTMZXLUWUTFVUDYOWDLNHCYMLSTJBFA) |
| `apuracao` | [`CB2XOHMY4WSVVKADUQ6T4LYZEMWLOKVIR5PQZUO2DND3BTDUO5COGPEZ`](https://stellar.expert/explorer/testnet/contract/CB2XOHMY4WSVVKADUQ6T4LYZEMWLOKVIR5PQZUO2DND3BTDUO5COGPEZ) |
| `racha` | [`CC7X2Z7NTDZ2BS7JUTUQPTA2Z64QUY2ALRGIFN6NEYJI5I4Y4M7PZA4G`](https://stellar.expert/explorer/testnet/contract/CC7X2Z7NTDZ2BS7JUTUQPTA2Z64QUY2ALRGIFN6NEYJI5I4Y4M7PZA4G) |
| TREAL (SAC) | [`CBCDGYWF2PPEQNH2ZY4Z564O4ONHBU34QW2TXCJRDYYFJMXK4ZPYBCTW`](https://stellar.expert/explorer/testnet/contract/CBCDGYWF2PPEQNH2ZY4Z564O4ONHBU34QW2TXCJRDYYFJMXK4ZPYBCTW) |

Estado completo em [`caatinga.artifacts.json`](caatinga.artifacts.json) (com o histórico das `regras`, de 2026 para 2027), contas públicas em [`racha.testnet.json`](racha.testnet.json) e transações da demonstração em [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md); o vídeo mostra essa demonstração. Depois dela, as `regras` passaram à CBS de 2027 aprovada pelo Senado (10,4%; [registro](docs/evidencias/grafo/upgrade-senado.log)), e a cobrança 15 ficou parcial de propósito, com 40 TREAL no roteador, para o job de renovação ter o que renovar ([registro](docs/evidencias/grafo/renovacao-de-cobranca-viva.log)). A primeira versão do vídeo foi gravada num grafo anterior, que continua na testnet: [`docs/evidencias/grafo-anterior`](docs/evidencias/grafo-anterior/DEMO_TXS.md).

## Como o Caatinga foi usado

| O quê | Como | Evidência |
|---|---|---|
| Grafo e ordem de implantação | `dependsOn` e `deployArgs` com `${contracts.<nome>.contractId}`, o SAC e as contas do fisco | [`caatinga.config.ts`](caatinga.config.ts), [`implantar.log`](docs/evidencias/grafo/implantar.log) |
| Papéis separados | `ctg deploy --source implantador --no-wire`, depois `ctg wire --source fisco`: quem implanta não autoriza o PSP | [`scripts/implantar.sh`](scripts/implantar.sh) |
| Implantação que roda de novo | `ctg deploy --if-changed`, com o código conferido antes contra o `wasmHash` do artefato; com código novo o script para, porque o `--if-changed` criaria um contrato sem religar os dependentes ([friction log](docs/FRICTION_LOG.md), item 12) | [`implantar-depois-da-demo.log`](docs/evidencias/grafo/implantar-depois-da-demo.log), [`implantar-codigo-mudou.log`](docs/evidencias/grafo/implantar-codigo-mudou.log) |
| Conferência das ligações | `postDeployRead` e `smoke` com uma leitura por ligação e o endereço esperado, e, no `smoke`, as alíquotas da tabela (as de 2026 e, no grafo do README, as de 2027); `ctg status --strict`; `ctg smoke` também no fim da demonstração | [`implantar.log`](docs/evidencias/grafo/implantar.log), [`demo.log`](docs/evidencias/demo/demo.log) |
| Operações e conferências | `ctg invoke` e `ctg read` em toda a demonstração; o estado das cobranças, o ano e o imposto delas e os créditos finais conferidos com `ctg read --expect` | [`scripts/demo.sh`](scripts/demo.sh), [`demo.log`](docs/evidencias/demo/demo.log) |
| Custos | `ctg estimate deploy` de cada contrato, ao lado da taxa cobrada; a primeira implantação de um código novo, que ele não estima, simulada à parte | [`docs/CUSTOS.md`](docs/CUSTOS.md) |
| Atualização no lugar | `ctg upgrade regras --source fisco --expected-hash`, que acrescenta 2027 à tabela e mantém 2026; ao rodar de novo, a demonstração volta a 2026 e vira outra vez | [`demo.log`](docs/evidencias/demo/demo.log), seção 4; [`demo-de-novo.log`](docs/evidencias/demo/demo-de-novo.log); a CBS de 2027 aprovada pelo Senado, no grafo do README: [`upgrade-senado.log`](docs/evidencias/grafo/upgrade-senado.log) |
| Bindings | `ctg generate` a cada implantação, conferido pelo `status --strict` e usado pelo painel do PSP ([`scripts/painel.ts`](scripts/painel.ts)), que lê todas as cobranças e os créditos, confere as ligações e o saldo do roteador contra o que as cobranças com dinheiro dentro guardam, acusa cobrança quitada há mais de 7 dias sem liquidação e mostra o prazo de vida de cada contrato, do SAC e das cobranças com dinheiro dentro, que o Caatinga não mostra; roda também no CI | [`bindings/`](bindings/), [`painel.log`](docs/evidencias/demo/painel.log) |
| Diagnóstico | `ctg doctor` no começo e no fim; `ctg inspect racha` a cada implantação; o código de cada contrato baixado da rede comparado com o `wasmHash` do artefato | [`doctor-ultimo.txt`](docs/evidencias/doctor-ultimo.txt), [`implantar.log`](docs/evidencias/grafo/implantar.log) |
| CI | `ctg regression --skip-deploy` (os testes, o build e o smoke; [item 17](docs/FRICTION_LOG.md) do friction log), `ctg ci run` e `ctg status --strict` contra o grafo implantado, com uma conta descartável do friendbot | [`ci.yml`](.github/workflows/ci.yml), [registro](docs/evidencias/ci/github-actions.log) |
| Renovação (fora do Caatinga) | [`scripts/renovar.sh`](scripts/renovar.sh), toda segunda-feira pelo workflow [`renovar.yml`](.github/workflows/renovar.yml), pelo Stellar CLI: a função `renovar` de cada contrato e a extensão da autorização do roteador na apuração, da instância do SAC, do saldo do roteador nele e das cobranças com dinheiro dentro (parciais e quitadas), lidas direto do livro-razão, 100 por consulta. O Caatinga não tem comando de prazo de vida ([friction log](docs/FRICTION_LOG.md), item 14) | [`renovar.log`](docs/evidencias/grafo/renovar.log), [renovação de uma cobrança parcial](docs/evidencias/grafo/renovacao-de-cobranca-viva.log), [execução do workflow, disparada à mão](docs/evidencias/ci/renovar-agendado.log) |

## Do zero

Pré-requisitos: Linux ou macOS com bash 3.2 ou mais novo, Node 22, Rust 1.100.1 com o alvo `wasm32v1-none` (fixados em [`rust-toolchain.toml`](rust-toolchain.toml)), Stellar CLI 28, `jq` e `curl`.

```bash
git clone https://github.com/arthurr-arauj/racha && cd racha
npm ci
bash scripts/identidades.sh     # contas de teste na testnet, numa configuração do Stellar CLI só do Racha
bash scripts/ativo.sh           # TREAL com autorização do emissor, trustlines e SAC; grava racha.testnet.json
bash scripts/implantar.sh       # build, ctg deploy, ctg wire (fisco), autorização do roteador no TREAL, smoke e status
bash scripts/demo.sh            # a demonstração de ponta a ponta, conferindo saldos e créditos
bash scripts/renovar.sh         # prazo de vida: contratos, SAC, saldo do roteador e cobranças com dinheiro dentro (o workflow renovar.yml, toda segunda-feira)
npx tsx scripts/painel.ts       # painel do PSP: cobranças, créditos, saldo e prazo de vida, pelos bindings do Caatinga
npm test                        # testes dos contratos
```

Com as suas contas, o `implantar.sh` percebe que elas não são as do grafo deste README e implanta um grafo novo. A demonstração confere os valores pelas alíquotas lidas na rede e é feita para notas de 2026 e de 2027; a execução registrada é de 2026, e o ramo de 2027 só roda a partir de 1º/1/2027, porque o roteador recusa nota do futuro. A [implantação do zero](docs/evidencias/implantacao-do-zero/implantacao.log) roda esses passos, na ordem, num clone novo, com contas e TREAL novos, e depois os custos e o `ctg doctor` ([`scripts/implantacao-do-zero.sh`](scripts/implantacao-do-zero.sh)), no commit e2ccb80, com o código e os scripts de agora (os commits seguintes só trazem documentos e registros). A SDF reinicia a testnet de tempos em tempos: depois de um reinício, o grafo deste README e as transações do `DEMO_TXS.md` somem, e a implantação do zero é o caminho para refazer tudo.

## Testes

87 testes dos contratos (`npm test`), mais 7 da versão de 2027 das `regras`, com um invariante sobre 750 operações sorteadas (notas de várias linhas, nos quatro fusos, e notas canceladas cobradas de novo): o saldo do roteador é sempre o que as cobranças abertas, parciais e quitadas receberam, e o crédito de cada empresa na apuração é o que um livro calculado à parte diz. Um teste confere a árvore de autorização de `emitir`, `pagar` e `cancelar`: cada assinatura cobre todos os argumentos, e a de um pagamento não serve para outro. Testes de mutação: os 111 da lista feita à mão são todos pegos, e dos 292 mutantes do `cargo mutants` (os 24 das `regras` rodam também com a versão de 2027) sobrevivem só 4, equivalentes ao original. O que cada conjunto prova está em [`docs/TESTES.md`](docs/TESTES.md).

## Documentos

- [`docs/CONFORMIDADE.md`](docs/CONFORMIDADE.md): numa página, o que o Racha faz da LC 214/2025, os desvios, as premissas e os riscos.
- [`docs/LEI.md`](docs/LEI.md): a leitura artigo por artigo, o cronograma do split e as fontes.
- [`docs/FALHAS.md`](docs/FALHAS.md): cada falha e estado parcial, com o seu teste.
- [`docs/CUSTOS.md`](docs/CUSTOS.md): custo de implantar e de cada operação, em XLM e em reais, na testnet e estimado na rede principal.
- [`docs/TESTES.md`](docs/TESTES.md): testes, invariante e mutações.
- [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md): o que travou no Caatinga e como resolvi.
- [`docs/METRICS.md`](docs/METRICS.md): tempo até o primeiro deploy, comandos usados e versões.

## Limites

Protótipo na testnet, sem dinheiro de verdade e sem integração com o sistema da Receita: a apuração é um contrato que faz o papel dela. O crédito é guardado por endereço Stellar, não por CNPJ. Uma cobrança aceita até 50 linhas, um teto do projeto, com folga, para o evento da emissão caber no limite de eventos da rede (16.384 bytes por transação; o teste `o_maximo_de_linhas_cabe_no_limite_de_eventos_da_rede` confere). Fora do escopo: devolução de mercadoria depois da liquidação, o procedimento simplificado (art. 33), a retenção cheia quando a consulta falha (art. 32, §4º), a partilha do IBS entre os entes, cartões e vendas ao consumidor final. Os dados da cobrança ficam públicos no ledger: ver os riscos em [`CONFORMIDADE.md`](docs/CONFORMIDADE.md).

## Licença

Apache-2.0.
