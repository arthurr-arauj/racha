# Racha

**O split payment da reforma tributária num pagamento entre empresas, na Stellar.** O fornecedor emite a cobrança de uma nota fiscal; o comprador paga em reais de teste (TREAL, um ativo da Stellar); na liquidação, o próprio pagamento se divide entre o fornecedor, a Receita Federal (CBS) e o Comitê Gestor do IBS, já descontando o crédito que o fornecedor acumulou nas compras dele. É o mecanismo da LC 214/2025 (arts. 31 a 35), que os PSPs começaram a testar em outubro de 2026.

Projeto do Arthur Araújo para a trilha **Payments & Real-World Assets** do Latam Caatinga Bounties. Feito com ajuda do Claude Code (Anthropic).

> **English summary.** Racha implements Brazil's tax-reform *split payment* (CBS and IBS, Complementary Law 214/2025) for B2B payments on Stellar. A supplier issues a charge for an invoice: its issue date and, per tax category, the value, the item count and the CBS and IBS stated on the NF-e, checked against the rates of the invoice's year (within the NF-e rounding: half a cent per item, capped at 10% of the line's tax, so declaring extra items cannot zero the tax); the buyer pays it in one or more parts with TREAL, a test Stellar asset that requires issuer authorization (AUTH_REQUIRED), used from Soroban through its Stellar Asset Contract; on settlement, a single transaction splits the money between the supplier, the federal revenue (CBS) and the IBS committee, after offsetting the supplier's accumulated tax credits, and books the buyer's new credit. Three Soroban contracts, deployed, wired, read, estimated and upgraded with Caatinga: `regras` (tax rates per year and category; `ctg upgrade` adds 2027 to the table, and a December invoice billed in January keeps the December rates), `apuracao` (the credits ledger, written only by authorized payment providers) and `racha` (the payment router holding each charge's money until settlement). Failed payments and partial states are handled on testnet: a signed payment whose payer the issuer suspends before it lands fails on-chain (recorded, fee charged) and the charge does not change; partial payments stay escrowed; a cancelled invoice refunds the buyer (or fails as a whole if the issuer suspended the buyer) and can be billed again; a settlement to a supplier the issuer has not authorized yet fails as a whole and can be retried after authorization; a fully paid charge is final for 7 days, so the buyer cannot undo a settleable payment, and after those 7 days without settlement the buyer gets the money back whatever the due date (capped at 180 days). Contract lifetime (TTL) is renewed by the payment provider and the tax authority through a `renovar` function in each contract, called periodically, so no customer operation pays the code rent. 74 contract tests plus 6 for the 2027 rates, including a randomized invariant test over three seeds (the router always holds exactly what open charges paid) and the events, and 78 mutations, all caught. The demo checks its results with `ctg read --expect`. Costs per operation (testnet and an estimate for mainnet), compliance assumptions and the Caatinga friction log are in `docs/`.

## Como funciona

```mermaid
flowchart LR
    F([fornecedor]) -- "emitir: nota, valor,<br/>categoria" --> R[racha<br/>roteador do PSP]
    C([comprador]) -- "pagar, em uma<br/>ou mais partes" --> R
    R -- "alíquotas do ano da nota<br/>(na emissão)" --> G[regras<br/>do fisco]
    R -- "extinguir: compensa o crédito<br/>do fornecedor e credita o comprador<br/>(na liquidação)" --> A[apuracao<br/>do fisco]
    R -- "transfer (SAC do TREAL)" --> T[(TREAL)]
    T -- "valor + compensado" --> F
    T -- "CBS que sobra" --> RFB([Receita Federal])
    T -- "IBS que sobra" --> CG([Comitê Gestor])
```

1. **Emissão.** O fornecedor emite a cobrança de uma NF-e: o hash da chave de acesso (uma cobrança por nota), a data de emissão (até 90 dias antes) e o vencimento (até 180 dias), e as linhas da nota, uma por categoria, com o valor, o número de itens e a CBS e o IBS destacados (quem origina a transação informa ao PSP os valores dos tributos: art. 32, §1º, II). O roteador confere cada linha com as alíquotas do ano da nota no contrato `regras`: a diferença tem de caber no arredondamento da NF-e, meio centavo por item, e nunca passa de 10% do imposto da linha (declarar itens a mais não zera o imposto). Uma nota pode misturar categorias (por exemplo, itens da cesta básica e itens na alíquota padrão). A cobrança guarda os totais, cobrados "por fora", e o ano da nota.
2. **Pagamento.** O comprador paga o total de uma vez ou em partes, até o vencimento, informando a cobrança, o fornecedor e a nota: a assinatura dele diz a quem e o que está pagando, e o número de outra cobrança não passa no lugar desta; o TREAL fica guardado no roteador, e a cobrança vai de Aberta a Parcial e a Quitada.
3. **Liquidação.** Qualquer um pede (na demonstração, o PSP). O roteador consulta a apuração: o crédito de CBS do fornecedor extingue parte da CBS da nota, e o de IBS, parte do IBS, e o roteador retém só a diferença (art. 32, §3º; usar na hora todo o crédito disponível é uma premissa do protótipo, ver [`CONFORMIDADE.md`](docs/CONFORMIDADE.md)); o comprador ganha como crédito o imposto inteiro da nota, porque o débito foi extinto (art. 47). Na mesma transação, o fornecedor recebe o valor mais o que foi compensado, e a Receita e o Comitê Gestor recebem o resto. Se qualquer transferência falhar, ou se a apuração devolver uma compensação fora de zero ao imposto da nota, nada acontece.
4. **Cancelamento.** O fornecedor cancela antes da liquidação. O comprador cancela uma cobrança aberta ou parcial depois do vencimento, e uma quitada que ninguém liquidou em 7 dias, seja qual for o vencimento. O que foi pago volta ao comprador, e a nota fica livre para uma cobrança nova, com a mesma data de emissão, mesmo depois da janela de 90 dias (por exemplo, quando o vencimento passou com a cobrança pela metade). Cada fornecedor tem uma cobrança viva por nota: quem conhece a chave da nota de outro não a bloqueia.
5. **Virada de ano.** As alíquotas mudam todo ano até 2033. O fisco acrescenta o ano novo à tabela das `regras` com uma atualização no lugar (`ctg upgrade`), antes de 1º de janeiro; os anos anteriores continuam nela. Cada nota é conferida com as alíquotas do ano em que foi emitida, no horário de Brasília: uma nota de dezembro cobrada em janeiro usa as de dezembro.

| Contrato | Papel | Quem administra |
|---|---|---|
| [`regras`](contracts/regras/src/lib.rs) | Alíquotas de CBS e IBS por ano e por categoria (padrão, reduzida em 60%, zero), numa tabela que cada versão aumenta. 2026: CBS 0,9% e IBS 0,1% (fixadas em lei; em 2026 o recolhimento é dispensado, art. 348, e aqui servem para simular o regime definitivo). 2027 (a partir da feature `v2`, que mantém 2026): IBS 0,1% e CBS 11,2%, ilustrativa até a resolução do Senado. | fisco (`upgrade`, `trocar_admin`) |
| [`apuracao`](contracts/apuracao/src/lib.rs) | Créditos de cada empresa; compensação e crédito na liquidação; só PSPs autorizados escrevem. | fisco (`autorizar_psp`, `revogar_psp`, `trocar_admin`) |
| [`racha`](contracts/racha/src/lib.rs) | Cobranças, pagamentos guardados, liquidação em três partes, cancelamento. | ninguém: só regras fixas |

O TREAL é um ativo clássico da Stellar cujo emissor exige autorização para cada conta (AUTH_REQUIRED e AUTH_REVOCABLE): é o cadastro do participante no PSP. O roteador o movimenta pelo contrato do ativo (SAC).

## Falhas e estados parciais

| Caso | O que acontece | Teste | Na testnet |
|---|---|---|---|
| Pagamento que o ativo recusa (sem saldo, ou comprador suspenso pelo emissor) | A transação falha inteira e a cobrança não muda (`PagamentoRecusado`, #10). Na demonstração, a loja assina o pagamento e o emissor a suspende antes do envio: a transação [falha na rede](docs/DEMO_TXS.md), com taxa cobrada. | `pagamento_sem_saldo_nao_muda_nada` | [demonstração, 3a](docs/evidencias/demo/demo.log) |
| Pagamento em partes | Cobrança Parcial, com o dinheiro guardado; quantia zero, negativa ou acima do total recusada (`ValorInvalido`, `AcimaDoTotal`), mesmo uma que estouraria o limite do i128. | `paga_em_partes_e_recusa_acima_do_total`, `quantia_enorme_da_acima_do_total` | demonstração, 1 e 3b |
| Nota cancelada | O pago volta ao comprador e nada vai ao Fisco; a nota fica livre para uma cobrança nova, que segue o caminho normal. | `cancelamento_devolve_o_pago`, `nota_cancelada_pode_ser_cobrada_de_novo`, `nota_cancelada_depois_de_90_dias_volta_com_a_mesma_data`, `fornecedor_cancela_quitada_antes_da_liquidacao` | demonstração, 3b |
| Devolução que o ativo recusa (comprador suspenso pelo emissor) | O cancelamento falha inteiro (`TransferenciaRecusada`, #11): cobrança, dinheiro guardado e nota ficam como estavam; com o comprador autorizado de novo, o cancelamento devolve tudo. | `devolucao_recusada_nao_muda_nada` | |
| Pagamento com o número de outra cobrança (por exemplo, uma emitida por um golpista contra o comprador) | Recusado (`CobrancaDiferente`, #15): o fornecedor e a nota informados não são os da cobrança. | `pagar_confere_o_fornecedor_e_a_nota` | |
| Transferência que falha no meio da liquidação (Comitê Gestor suspenso, depois de o fornecedor e a Receita já terem recebido na mesma transação) | A liquidação inteira é desfeita: ninguém recebe, nenhum crédito é lançado e a cobrança continua Quitada. | `liquidacao_que_falha_no_meio_desfaz_tudo` | |
| Roteador suspenso pelo emissor | Nada entra nem sai: pagamento, liquidação e cancelamento falham sem mudar nenhuma cobrança; liberado o roteador, tudo segue. | `roteador_suspenso_congela_sem_mudar_nada` | |
| Fornecedor ainda não autorizado pelo emissor | A liquidação falha inteira (`TransferenciaRecusada`, #11): cobrança continua Quitada, dinheiro guardado, nenhum crédito lançado. Depois da autorização, qualquer um liquida de novo. | `fornecedor_nao_autorizado_faz_a_liquidacao_esperar` | demonstração, 3c |
| Liquidação que nunca acontece | O fornecedor cancela, ou o comprador, 7 dias depois da quitação, seja qual for o vencimento: o dinheiro não fica preso. Numa cobrança parcial, o comprador espera o vencimento, que fica a no máximo 180 dias da emissão. | `quitada_que_nao_liquida_pode_ser_cancelada`, `quitada_parada_volta_em_7_dias_mesmo_com_vencimento_longe` | |
| Comprador tentando desfazer um pagamento que já pode ser liquidado | Pagamento depois do vencimento recusado; cobrança quitada há menos de 7 dias não é cancelada pelo comprador (`LiquidacaoNoPrazo`). | `pagar_depois_do_vencimento_recusado`, `comprador_nao_desfaz_quitada_liquidavel`, `prazos_nas_fronteiras` | |
| Nota de outro fornecedor | Quem conhece a chave de acesso não bloqueia a nota: a cobrança é única por fornecedor e nota. | `outro_fornecedor_nao_bloqueia_a_nota` | |
| PSP não autorizado, ou revogado pelo fisco | A liquidação é recusada (`ApuracaoRecusou`) e nada muda. | `psp_nao_autorizado_bloqueia_a_liquidacao`, `fisco_revoga_psp` | |
| Apuração que devolve uma compensação impossível (negativa ou acima do imposto) | O roteador recusa (`ApuracaoRecusou`) em vez de pagar o fornecedor errado. | `apuracao_que_devolve_compensacao_impossivel_e_recusada` | |
| Cancelamento ou liquidação por quem não pode | Cancelar exige a assinatura do fornecedor ou do comprador; liquidar não exige assinatura de ninguém (o roteador move o próprio saldo). | `cancelar_exige_a_assinatura_de_quem_cancela`, `estranho_nao_paga_nem_cancela`, `liquidar_dispensa_assinatura` | |
| Imposto destacado numa linha fora do arredondamento da NF-e (mais de meio centavo por item, ou mais de 10% do imposto da linha), ou negativo | Recusado na emissão (`ImpostoDivergente`, #16, ou `ValorInvalido`); o arredondamento passa, inclusive numa nota de 200 itens, e declarar 990 itens não zera o imposto. | `imposto_destacado_na_nota_conferido_com_a_aliquota`, `nota_de_centavos_aceita_o_arredondamento_da_nfe`, `nota_com_varios_itens_aceita_o_arredondamento_por_item`, `itens_declarados_a_mais_nao_zeram_o_imposto` | |
| Nota com itens de categorias diferentes | Uma cobrança só, com uma linha por categoria; o split usa os totais. | `nota_mista_numa_cobranca_so` | demonstração, 4 |
| Nota de um ano que as regras ainda não têm, nota do futuro ou de mais de 90 dias | Recusada na emissão (`AnoSemAliquota`, #18, ou `EmissaoForaDoPrazo`, #17); outra recusa das regras aparece como tal (`RegrasRecusaram`, #19). Uma nota de dezembro cobrada em janeiro, depois da virada, usa as alíquotas de dezembro. | `o_ano_da_nota_define_as_aliquotas`, `nota_do_futuro_ou_de_mais_de_90_dias_recusada`, `ano_da_nota_no_horario_de_brasilia`, `regras_que_recusam_por_outro_motivo` | demonstração, 4 |
| Linhas vazias, mais de 10 linhas, linha sem itens ou mais de 990 itens (o limite da NF-e) | Recusadas na emissão (`ValorInvalido`). | `linhas_invalidas_recusadas` | |
| NF-e repetida, valor inválido, vencimento passado ou a mais de 180 dias, fornecedor igual ao comprador | Recusados na emissão. | `nfe_repetida_recusada`, `emissao_invalida_recusada`, `vencimento_no_teto_aceito`, `valor_acima_do_limite_do_ativo_recusado` | |

## Na testnet

| | Endereço |
|---|---|
| `regras` (vigência 2027, depois do `ctg upgrade`) | [`CDFMFS6B2XP67GU3WS3E57VLVYNGLXI67H2WONEOYTOX7TSFTPVOYPNE`](https://stellar.expert/explorer/testnet/contract/CDFMFS6B2XP67GU3WS3E57VLVYNGLXI67H2WONEOYTOX7TSFTPVOYPNE) |
| `apuracao` | [`CB647FNVNNEYKUMX2GSZXPRXV5BWP55TTU6LRH3HAGV4SYENWBSF55ZR`](https://stellar.expert/explorer/testnet/contract/CB647FNVNNEYKUMX2GSZXPRXV5BWP55TTU6LRH3HAGV4SYENWBSF55ZR) |
| `racha` | [`CDAFUGURKILATFJXQ3DEEJHBNUHXBCP7ZILQP2YQ32JUP7Y6PUXGTWGR`](https://stellar.expert/explorer/testnet/contract/CDAFUGURKILATFJXQ3DEEJHBNUHXBCP7ZILQP2YQ32JUP7Y6PUXGTWGR) |
| TREAL (SAC) | [`CBCDGYWF2PPEQNH2ZY4Z564O4ONHBU34QW2TXCJRDYYFJMXK4ZPYBCTW`](https://stellar.expert/explorer/testnet/contract/CBCDGYWF2PPEQNH2ZY4Z564O4ONHBU34QW2TXCJRDYYFJMXK4ZPYBCTW) |

Estado completo em [`caatinga.artifacts.json`](caatinga.artifacts.json) (com o histórico das `regras`, de 2026 para 2027) e as contas públicas em [`racha.testnet.json`](racha.testnet.json). Transações da demonstração em [`docs/DEMO_TXS.md`](docs/DEMO_TXS.md). O vídeo mostra a demonstração registrada deste grafo, com as mesmas transações do `DEMO_TXS.md`. A primeira versão do vídeo foi gravada num grafo anterior (commit ef54331), que continua na testnet; os endereços, as transações e os registros dele ficam em [`docs/evidencias/grafo-anterior`](docs/evidencias/grafo-anterior/DEMO_TXS.md).

## Como o Caatinga foi usado

| O quê | Como | Evidência |
|---|---|---|
| Grafo e ordem de implantação | `dependsOn` (o `racha` depende de `regras` e `apuracao`) e `deployArgs` com `${contracts.<nome>.contractId}`, o SAC e as contas do fisco | [`caatinga.config.ts`](caatinga.config.ts), [`implantar.log`](docs/evidencias/grafo/implantar.log) |
| Papéis separados | `ctg deploy --source implantador --no-wire`, depois `ctg wire --source fisco`: quem implanta não é quem autoriza o PSP | [`scripts/implantar.sh`](scripts/implantar.sh) |
| Implantação que pode rodar de novo | `ctg deploy --if-changed`, com o código conferido antes contra o `wasmHash` do artefato (as regras compiladas na vigência lida na rede): com o mesmo código nada é reimplantado; com código novo o script para, porque o `--if-changed` criaria um contrato novo sem religar os dependentes ([friction log](docs/FRICTION_LOG.md), item 12) | [`implantar-depois-da-demo.log`](docs/evidencias/grafo/implantar-depois-da-demo.log), [`implantar-codigo-mudou.log`](docs/evidencias/grafo/implantar-codigo-mudou.log) |
| Conferência das ligações | `postDeployRead` e `smoke` com uma leitura por ligação, recebendo o endereço esperado (`apuracao.e_psp(racha)`, `racha.ligado(ativo, regras, apuracao, rfb, cgibs)`, o admin de `regras` e `apuracao`, a vigência: a pedida pelo script, ou 2026 ou 2027 com o matcher `matches`); `ctg status --strict`; `ctg smoke` também no fim da demonstração | [`implantar.log`](docs/evidencias/grafo/implantar.log), [`demo.log`](docs/evidencias/demo/demo.log) |
| Operações e conferências | `ctg invoke` e `ctg read` em toda a demonstração (emitir, pagar, liquidar, cancelar; cobranças, créditos, alíquotas por ano); as conferências do estado das cobranças, do ano e do imposto delas e dos créditos finais são `ctg read --expect` (o matcher `contains` sobre a resposta do contrato) | [`scripts/demo.sh`](scripts/demo.sh), [`demo.log`](docs/evidencias/demo/demo.log) |
| Custos | `ctg estimate deploy` de cada contrato, comparado com a taxa cobrada de verdade | [`docs/CUSTOS.md`](docs/CUSTOS.md) |
| Atualização no lugar | `ctg upgrade regras --source fisco --expected-hash`, que acrescenta 2027 à tabela das alíquotas (feature `v2` do mesmo crate, escolhida pela configuração) e mantém 2026; ao rodar de novo no mesmo grafo, a demonstração volta as regras a 2026 com o hash da v1 conferido e vira outra vez | [`demo.log`](docs/evidencias/demo/demo.log), seção 4; [`demo-de-novo.log`](docs/evidencias/demo/demo-de-novo.log) |
| Bindings | `ctg generate` a cada deploy e upgrade, conferidos pelo `ctg status --strict`, e usados pelo painel do PSP ([`scripts/painel.ts`](scripts/painel.ts), TypeScript): ele lê as cobranças do roteador e os créditos da apuração pelos clientes gerados, confere as ligações e se alguma cobrança quitada espera liquidação; roda também no CI | [`bindings/`](bindings/), [`painel.log`](docs/evidencias/demo/painel.log) |
| Renovação dos contratos (fora do Caatinga) | A função `renovar` de cada contrato, chamada toda segunda-feira pelo workflow agendado [`renovar.yml`](.github/workflows/renovar.yml) (com uma conta descartável: a função não exige assinatura), ou pelo PSP e pelo fisco: nenhuma operação de cliente paga a renovação do código. Vai pelo Stellar CLI com `--send=yes`: o Caatinga não tem comando de prazo de vida, e o `ctg invoke` não envia uma transação que a simulação considera só leitura ([friction log](docs/FRICTION_LOG.md), item 14) | [`scripts/renovar.sh`](scripts/renovar.sh), [`renovar.log`](docs/evidencias/grafo/renovar.log), [execução do workflow](docs/evidencias/ci/renovar-agendado.log) |
| Diagnóstico | `ctg doctor` no começo e no fim; `ctg inspect racha` a cada implantação (o WASM local contra o artefato, e se o contrato responde na rede), e o código de cada contrato baixado da rede (`stellar contract fetch`) comparado com o `wasmHash` do artefato | [`doctor-primeiro.txt`](docs/evidencias/doctor-primeiro.txt), [`doctor-ultimo.txt`](docs/evidencias/doctor-ultimo.txt), [`implantar.log`](docs/evidencias/grafo/implantar.log) |
| CI | `ctg regression --skip-deploy`, `ctg ci run` e `ctg status --strict` contra o grafo implantado, com uma conta descartável do friendbot | [`.github/workflows/ci.yml`](.github/workflows/ci.yml), [registro de uma execução](docs/evidencias/ci/github-actions.log) |

## Do zero

Pré-requisitos: Linux ou macOS com bash 3.2 ou mais novo (a [demonstração registrada](docs/evidencias/demo/demo.log) rodou no bash 3.2.57, o do macOS), Node 22, Rust 1.100.1 com o alvo `wasm32v1-none` (fixados em [`rust-toolchain.toml`](rust-toolchain.toml)), Stellar CLI 28, `jq` e `curl`.

```bash
git clone https://github.com/arthurr-arauj/racha && cd racha
npm ci
bash scripts/identidades.sh     # contas de teste na testnet, numa configuração do Stellar CLI só do Racha
bash scripts/ativo.sh           # TREAL com autorização do emissor, trustlines e SAC; grava racha.testnet.json
bash scripts/implantar.sh       # build, ctg deploy, ctg wire (fisco), autorização do roteador no TREAL, smoke e status
bash scripts/demo.sh            # a demonstração de ponta a ponta, conferindo saldos e créditos
bash scripts/renovar.sh         # renovação dos contratos (o workflow renovar.yml a faz toda segunda-feira)
npx tsx scripts/painel.ts       # painel do PSP: cobranças e créditos lidos pelos bindings do Caatinga
npm test                        # testes dos contratos
```

O clone traz o `caatinga.artifacts.json` do grafo deste README; com as suas contas, o `implantar.sh` percebe que elas não são as do grafo e implanta um grafo novo, com endereços novos. A demonstração confere os valores pelas alíquotas lidas na rede e roda com notas de 2026 e de 2027 (em 2027, ela já começa com a tabela que tem 2027; a tabela não tem anos depois disso). A [implantação do zero](docs/evidencias/implantacao-do-zero/implantacao.log) roda exatamente esses passos num clone novo, com contas e TREAL novos ([`scripts/implantacao-do-zero.sh`](scripts/implantacao-do-zero.sh)). Rodar `bash scripts/implantar.sh` de novo sobre um grafo já implantado não reimplanta nada; para um grafo novo, com endereços novos: `RACHA_GRAFO_NOVO=1 bash scripts/implantar.sh`.

## Testes

`npm test` compila os contratos (e as duas versões das `regras`) e roda 74 testes; mais 6 com `cargo test -p regras --features v2`. Os testes do roteador usam as `regras` e a `apuracao` compiladas em WASM, como na rede, e um TREAL de teste com autorização obrigatória.

| Onde | O que prova |
|---|---|
| [`contracts/regras`](contracts/regras/src/test.rs) (6, e 6 com a v2) | A tabela por ano: 2026 na v1, 2026 e 2027 na v2, ano desconhecido recusado; só o fisco atualiza; a atualização no lugar acrescenta 2027, mantém 2026 e o admin e já renova o código novo; troca de admin só com o atual e o novo (cada um sozinho falha); o `renovar` estende a instância e o código, e a consulta de alíquota não. |
| [`contracts/apuracao`](contracts/apuracao/src/test.rs) (16) | Só o fisco autoriza e revoga PSP; PSP não autorizado, ou alguém assinando por ele, não lança nada; compensação pelo menor valor, por tributo; o comprador ganha o imposto inteiro como crédito; nenhuma entrada zerada nasce (fornecedor sem crédito a compensar, nota com alíquota zero), e o crédito esgotado continua gravado; cada tributo compensado só até o valor dele na nota; a autorização do PSP renovada no uso; o `renovar` estende a apuração, e a liquidação não; os eventos da compensação e do crédito; troca de admin só com o atual e o novo; valores negativos e mesma empresa recusados. |
| [`contracts/racha`](contracts/racha/src/test.rs) (52) | Todos os casos da tabela de falhas, com os prazos no segundo exato e o teto do vencimento; o imposto destacado conferido por linha, com a tolerância por item e o teto de 10%; a nota cancelada que volta depois dos 90 dias; os eventos da emissão (com as linhas) e da liquidação (com o compensado); nota mista; o ano da nota (em Brasília) escolhe as alíquotas, e a nota de dezembro cobrada em janeiro usa as de dezembro; emissão com as alíquotas vigentes e arredondamento; categorias, inclusive a liquidação de nota com alíquota zero sem crédito gravado; só o fornecedor emite e só o comprador paga; liquidação em três partes e com compensação numa cadeia; liquidar fora de hora; alíquota nova não muda cobrança emitida; o prazo de vida da cobrança e do índice da nota renovados juntos; uma apuração defeituosa (contrato falso) não faz o roteador pagar errado; cobrança liquidada não é cancelada nem toca no dinheiro das outras; o `renovar` estende o roteador, e o pagamento de um cliente não; cada endereço das ligações conferido. |
| Invariante, com 250 operações sorteadas para cada uma de três sementes (`saldo_do_roteador_e_sempre_o_que_ele_guarda`) | Emitir, pagar (tudo ou parte), liquidar, cancelar pelo fornecedor ou pelo comprador e o tempo passando (passando da virada do ano), em ordem sorteada: depois de cada passo, o saldo do roteador é a soma do que as cobranças abertas, parciais e quitadas receberam; no fim, nenhum TREAL sumiu ou apareceu. |

**Testes de mutação.** [`scripts/mutacoes.sh`](scripts/mutacoes.sh) estraga o código de 78 jeitos (tira uma assinatura, troca um `<` por `<=`, ignora uma falha do ativo, deixa de conferir o imposto, usa o ano da cobrança em vez do da nota, ignora os itens da linha, volta a renovar o contrato numa operação de cliente...) numa cópia isolada, e os testes têm de falhar em cada um: [78 de 78 pegas](docs/evidencias/mutacoes.log) (uma mutação que nem compila não conta como pega). A lista é feita à mão: mede os casos escolhidos, não todo o código (não usamos o `cargo mutants`).

## Documentos

- [`docs/CONFORMIDADE.md`](docs/CONFORMIDADE.md): o que o Racha modela de cada artigo da LC 214/2025, o que simplifica, premissas e riscos.
- [`docs/CUSTOS.md`](docs/CUSTOS.md): custo de implantar e de cada operação, em XLM e em reais.
- [`docs/FRICTION_LOG.md`](docs/FRICTION_LOG.md): o que travou no Caatinga e como resolvi.
- [`docs/METRICS.md`](docs/METRICS.md): tempo até o primeiro deploy, comandos usados e versões.

## Limites

Protótipo na testnet, sem dinheiro de verdade e sem integração com o sistema da Receita: a apuração aqui é um contrato que faz o papel dela. O crédito é guardado por endereço Stellar, não por CNPJ: duas carteiras da mesma empresa têm créditos separados. Fora do escopo: devolução de mercadoria ou cancelamento da NF-e depois da liquidação (a cobrança liquidada é final; o ajuste seria na apuração), o procedimento simplificado (art. 33), a retenção cheia com devolução quando a consulta falha (art. 32, §4º), a divisão do IBS entre estados e municípios, cartões e vendas ao consumidor final. Dados da cobrança (valores, partes e hash da NF-e) ficam públicos no ledger: ver os riscos em [`CONFORMIDADE.md`](docs/CONFORMIDADE.md).

## Licença

Apache-2.0.
