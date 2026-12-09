# Custos do Racha

Quanto custa implantar o Racha e liquidar uma nota com o split payment, medido na testnet da Stellar em 9/12/2026. Os números saem de [`scripts/custos.sh`](../scripts/custos.sh), que grava [`evidencias/custos/custos.txt`](evidencias/custos/custos.txt): o `ctg estimate deploy` de cada contrato e a taxa cobrada de verdade (`fee_charged`, lida do Horizon) em cada transação da implantação e da [demonstração](evidencias/demo/demo.log).

Conversão: 1 XLM = 10.000.000 stroops; R$ 0,7005 por XLM (CoinGecko, 8/12/2026 20:32 UTC). Trate os valores em reais como ordem de grandeza.

**Testnet e rede principal.** As tarifas de recursos das duas redes são as mesmas hoje, mas o prazo mínimo de vida de uma entrada nova não é: 120.960 ledgers (cerca de 7 dias) na testnet e 2.073.600 (cerca de 120 dias) na rede principal ([`ttl-redes.txt`](evidencias/custos/ttl-redes.txt), lido com `stellar network settings`). Toda entrada nova paga aluguel pelo menos por esse mínimo. Aqui os contratos já levam cada entrada a 60 dias; na rede principal ela nasceria com 120, e o aluguel das entradas novas (quase todo o custo da `emitir` e da primeira `liquidar` de cada comprador) seria perto do dobro do medido abaixo. Os prazos dos contratos (renovar quando faltam menos de 30 dias, até 60) continuam valendo lá: só passam a agir depois dos primeiros 90 dias.

## Por nota fiscal

| Operação | Quem paga a taxa | Taxa cobrada | Em XLM | Em R$ |
|---|---|---|---|---|
| `emitir` (cobrança da nota) | fornecedor | 1.540.990 stroops (igual nas 8 emissões) | 0,1541 | 0,108 |
| `pagar` (cada parte) | comprador | 9.458 a 9.459 stroops (6) | 0,0009 | 0,0007 |
| `liquidar`, comprador ainda sem entrada de crédito | quem pede (o PSP) | 411.469 e 413.304 stroops | 0,0411 a 0,0413 | 0,029 |
| `liquidar`, comprador que já tem entrada de crédito | quem pede | 25.834 stroops (2) | 0,0026 | 0,0018 |
| `cancelar` | fornecedor ou comprador | 13.251 sem devolução (3), 17.922 com devolução | 0,0013 a 0,0018 | 0,001 |
| `pagar` que falhou na rede (demonstração, 3a) | comprador | 8.414 stroops | 0,0008 | 0,0006 |

Uma nota paga em duas partes e liquidada custa, somando todos, de 0,16 a 0,20 XLM, ou R$ 0,11 a R$ 0,14, dividido entre fornecedor, comprador e PSP. Uma transação que falha na rede também paga taxa (pouca: a execução para no primeiro erro).

**Onde está o custo.** Quase tudo é aluguel de armazenamento, não processamento. A `emitir` cria duas entradas novas (a cobrança e o índice da nota do fornecedor) e paga o aluguel delas por 60 dias. A `liquidar` cria a entrada de crédito do comprador na primeira compra dele (cerca de 0,04 XLM); depois, só a atualiza, mesmo que o crédito tenha se esgotado numa venda: a entrada zerada continua gravada, porque apagá-la não devolve aluguel e a próxima compra pagaria a criação de novo (na demonstração, a confecção gastou todo o crédito no passo 2 e a liquidação da nota cobrada de novo, no 3b, custou 25.834 stroops). Nota sem imposto (alíquota zero) e fornecedor sem crédito a compensar não criam entrada nenhuma. Para baratear a emissão, o prazo de vida das cobranças pode cair para perto do vencimento típico e ser renovado por quem paga.

## Implantação

Cada versão do código paga, na primeira implantação, o envio do WASM e a renovação dele por 60 dias; as seguintes, com o código já na rede, pagam só a criação do contrato.

| Contrato | Primeira implantação do código (envio + criação) | Com o código já na rede (só a criação) | `ctg estimate deploy` agora |
|---|---|---|---|
| `regras` (2026) | 4.713.960 + 35.967.622 = 40.681.582 (4,07 XLM, R$ 2,85), em 8/12 | 344.100 (0,03 XLM), no grafo atual | 400.015 (0,04 XLM) |
| `apuracao` | 9.372.861 + 71.166.681 = 80.539.542 (8,05 XLM, R$ 5,64), no grafo anterior de 9/12 (`CBZLQIZW…`, no histórico do [`caatinga.artifacts.json`](../caatinga.artifacts.json)), com o mesmo código | 344.108 (0,03 XLM), no grafo atual | 400.023 (0,04 XLM) |
| `racha` | 23.569.921 + 179.032.460 = 202.602.381 (20,26 XLM, R$ 14,19), no grafo atual | 933.298 (0,09 XLM), na [implantação do zero](evidencias/implantacao-do-zero/implantacao.log) | 1.076.983 (0,11 XLM) |

**Por que a primeira implantação custa tanto, e a estimativa tão pouco.** O construtor de cada contrato renova o prazo de vida da instância para 60 dias, e essa renovação estende também o código (WASM). Quando o código acabou de ser enviado, ele tem o prazo mínimo da testnet (cerca de 7 dias), e levá-lo a 1.036.800 ledgers (60 dias) é o que pesa: um WASM de 15 KB (o `racha`) custa cerca de 18 XLM de renovação. O `ctg estimate deploy` simula com o estado atual da rede, em que o código já está lá e renovado, e por isso fica perto da coluna do meio (uns 15% acima; na implantação do zero, com o mesmo código, a criação custou 344.250, 344.258 e 933.298). Conclusão prática: rode o `ctg estimate deploy` antes de enviar o código pela primeira vez, ou some a renovação do código. Versões diferentes do mesmo contrato custam diferente na primeira vez, pelo tamanho do WASM (a `apuracao`, de 5 KB, custou 7,86, 8,33, 8,14 e 8,05 XLM em quatro versões; ver o histórico em [`custos.txt`](evidencias/custos/custos.txt)).

## Ligação, ativo e atualização

| Operação | Conta | Taxa cobrada | Em XLM |
|---|---|---|---|
| `ctg wire`: `apuracao.autorizar_psp` | fisco | 246.229 | 0,0246 |
| `ctg wire` de novo, com o PSP já autorizado (`implantar.sh` depois da demonstração) | fisco | 3.786 | 0,0004 |
| Criar o SAC do TREAL (`stellar contract asset deploy`) | emissor | 115.821 | 0,0116 |
| Autorizar o roteador no SAC (`set_authorized`) | emissor | 217.067 | 0,0217 |
| Operações clássicas (trustline, autorização, emissão, suspensão) | cada conta | 100 cada | 0,00001 |
| `ctg upgrade regras` para 2027, a primeira vez: envio do código | fisco | 4.713.960 | 0,4714 |
| `ctg upgrade regras` para 2027, a primeira vez: `upgrade`, que já renova o código novo por 60 dias | fisco | 35.616.252 | 3,5616 |
| `ctg upgrade regras` com o código de 2027 já na rede e renovado (o da demonstração registrada) | fisco | 3.828 | 0,0004 |

A virada de ano custa ao fisco cerca de 4 XLM na primeira vez, e não a quem emite depois dela: o `upgrade` já renova o código novo. Antes disso, a renovação ficava para a primeira `emitir` depois da virada, que custou 36.160.503 stroops (3,6 XLM) a um fornecedor ([transação](https://stellar.expert/explorer/testnet/tx/add528318ef776fe18f959d25a43c648d51a514c599fca4c2804167d3abb6e13), num grafo anterior).

## O que não entra aqui

- Taxas de PSP, de rede de pagamento ou de câmbio para o real digital: o TREAL é um ativo de teste.
- Quem paga as taxas em produção: na demonstração, cada participante paga a sua; um PSP pode patrocinar as transações dos clientes (fee bump) e cobrar de outro jeito.
