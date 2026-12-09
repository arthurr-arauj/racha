# Custos do Racha

Quanto custa implantar o Racha e liquidar uma nota com o split payment, medido na testnet da Stellar em 9/12/2026. Os números saem de [`scripts/custos.sh`](../scripts/custos.sh), que grava [`evidencias/custos/custos.txt`](evidencias/custos/custos.txt): o `ctg estimate deploy` de cada contrato e a taxa cobrada de verdade (`fee_charged`, lida do Horizon) em cada transação da implantação e da [demonstração](evidencias/demo/demo.log).

Conversão: 1 XLM = 10.000.000 stroops; R$ 0,7005 por XLM (CoinGecko, 8/12/2026 20:32 UTC). Trate os valores em reais como ordem de grandeza.

**Testnet e rede principal.** Quase todo o custo é aluguel de armazenamento, e o aluguel não é igual nas duas redes. O protocolo calcula a tarifa por KB pelo tamanho médio do estado vivo de cada rede, interpolando entre dois limites da configuração, com piso de 1.000 stroops por KB. Hoje ([`custos.txt`](evidencias/custos/custos.txt), seção 4, lido com `stellar network settings --internal`): 2.273 stroops por KB na testnet (estado vivo de 5,0 GB, para um alvo de 7 GB) e 1.000 na rede principal (1,6 GB de 3 GB, abaixo do piso). O prazo mínimo de uma entrada nova também muda: 120.960 ledgers (cerca de 7 dias) na testnet e 2.073.600 (cerca de 120 dias) na rede principal ([`ttl-redes.txt`](evidencias/custos/ttl-redes.txt)). Aqui o contrato leva cada entrada nova a 60 dias; lá ela já nasceria com 120. As duas diferenças quase se anulam. Com o aluguel de cada transação lido do meta dela, o `custos.sh` estima cada operação na rede principal: tarifa da principal sobre a da testnet, vezes 2 no prazo das entradas novas, e o resto da taxa igual. A `emitir` sairia por cerca de 0,88 vez o valor da testnet, e a nota inteira, por 0,14 a 0,17 XLM. As tarifas mudam com o estado das redes: refaça a conta com o `custos.sh` antes de usar os números. Os prazos dos contratos (renovar quando faltam menos de 30 dias, até 60) continuam valendo na rede principal; só passam a agir depois dos primeiros 90 dias.

## Por nota fiscal

| Operação | Quem paga a taxa | Taxa cobrada na testnet | Em XLM | Em R$ | Estimativa na rede principal |
|---|---|---|---|---|---|
| `emitir` (cobrança da nota) | fornecedor | 1.547.080 a 1.548.433 stroops (8 emissões) | 0,1548 | 0,108 | 1.362.288 a 1.363.478 (0,136 XLM) |
| `pagar` (cada parte) | comprador | 9.828 a 9.829 stroops (6) | 0,0010 | 0,0007 | igual (não paga aluguel) |
| `liquidar`, comprador ainda sem entrada de crédito | quem pede (o PSP) | 413.029 e 414.864 stroops | 0,0413 a 0,0415 | 0,029 | 365.618 e 367.453 |
| `liquidar`, comprador que já tem entrada de crédito | quem pede | 25.872 stroops (2) | 0,0026 | 0,0018 | 21.630 |
| `cancelar` | fornecedor ou comprador | 13.288 sem devolução (3), 17.959 com devolução | 0,0013 a 0,0018 | 0,001 | 9.046 e 13.717 |
| `pagar` que falhou na rede (demonstração, 3a) | comprador | 8.784 stroops | 0,0009 | 0,0006 | igual |

Uma nota paga em duas partes e liquidada custa, somando todos, de 0,16 a 0,20 XLM na testnet, ou R$ 0,11 a R$ 0,14, dividido entre fornecedor, comprador e PSP; na rede principal, pela estimativa, de 0,14 a 0,17 XLM (R$ 0,10 a R$ 0,12). Uma transação que falha na rede também paga taxa (pouca: a execução para no primeiro erro).

**Onde está o custo.** Quase tudo é aluguel de armazenamento, não processamento. A `emitir` cria duas entradas novas (a cobrança e o índice da nota do fornecedor) e paga o aluguel delas por 60 dias. A `liquidar` cria a entrada de crédito do comprador na primeira compra dele (cerca de 0,04 XLM); depois, só a atualiza, mesmo que o crédito tenha se esgotado numa venda: a entrada zerada continua gravada, porque apagá-la não devolve aluguel e a próxima compra pagaria a criação de novo (na demonstração, a confecção gastou todo o crédito no passo 2 e a liquidação da nota cobrada de novo, no 3b, custou 25.872 stroops). Nota sem imposto (alíquota zero) e fornecedor sem crédito a compensar não criam entrada nenhuma. Para baratear a emissão, o prazo de vida das cobranças pode cair para perto do vencimento típico e ser renovado por quem paga.

## Implantação

Cada versão do código paga, na primeira implantação, o envio do WASM e a renovação dele por 60 dias; as seguintes, com o código já na rede, pagam só a criação do contrato.

| Contrato | Primeira implantação do código (envio + criação) | Com o código já na rede (só a criação) | `ctg estimate deploy` agora |
|---|---|---|---|
| `regras` (2026) | 4.713.960 + 35.967.622 = 40.681.582 (4,07 XLM, R$ 2,85), em 8/12 | 345.450 (0,03 XLM), no grafo atual | 402.258 (0,04 XLM) |
| `apuracao` | 9.372.861 + 71.166.681 = 80.539.542 (8,05 XLM, R$ 5,64), no grafo anterior de 9/12 (`CBZLQIZW…`, no histórico do [`caatinga.artifacts.json`](../caatinga.artifacts.json)), com o mesmo código | 345.458 (0,03 XLM), no grafo atual | 402.266 (0,04 XLM) |
| `racha` | 23.907.364 + 181.582.594 = 205.489.958 (20,55 XLM, R$ 14,39), no grafo atual | 939.038 (0,09 XLM), na [implantação do zero](evidencias/implantacao-do-zero/implantacao.log) | 1.083.112 (0,11 XLM) |

**Por que a primeira implantação custa tanto, e a estimativa tão pouco.** O construtor de cada contrato renova o prazo de vida da instância para 60 dias, e essa renovação estende também o código (WASM). Quando o código acabou de ser enviado, ele tem o prazo mínimo da testnet (cerca de 7 dias), e levá-lo a 1.036.800 ledgers (60 dias) é o que pesa: um WASM de 15 KB (o `racha`) custa cerca de 18 XLM de renovação. O `ctg estimate deploy` simula com o estado atual da rede, em que o código já está lá e renovado, e por isso fica perto da coluna do meio (uns 15% acima; na implantação do zero, com o mesmo código, a criação custou 346.350, 346.358 e 939.038). Conclusão prática: rode o `ctg estimate deploy` antes de enviar o código pela primeira vez, ou some a renovação do código. Versões diferentes do mesmo contrato custam diferente na primeira vez, pelo tamanho do WASM (a `apuracao`, de 5 KB, custou 7,86, 8,33, 8,14 e 8,05 XLM em quatro versões; ver o histórico em [`custos.txt`](evidencias/custos/custos.txt)).

## Ligação, ativo e atualização

| Operação | Conta | Taxa cobrada | Em XLM |
|---|---|---|---|
| `ctg wire`: `apuracao.autorizar_psp` | fisco | 247.189 | 0,0247 |
| `ctg wire` de novo, com o PSP já autorizado (`implantar.sh` depois da demonstração) | fisco | 3.786 | 0,0004 |
| Criar o SAC do TREAL (`stellar contract asset deploy`) | emissor | 115.821 | 0,0116 |
| Autorizar o roteador no SAC (`set_authorized`) | emissor | 217.907 | 0,0218 |
| Operações clássicas (trustline, autorização, emissão, suspensão) | cada conta | 100 cada | 0,00001 |
| `ctg upgrade regras` para 2027, a primeira vez: envio do código | fisco | 4.713.960 | 0,4714 |
| `ctg upgrade regras` para 2027, a primeira vez: `upgrade`, que já renova o código novo por 60 dias | fisco | 35.616.252 | 3,5616 |
| `ctg upgrade regras` com o código já na rede e renovado (as viradas da demonstração registrada, e a volta a 2026 quando ela roda de novo) | fisco | 3.828 | 0,0004 |

A virada de ano custa ao fisco cerca de 4 XLM na primeira vez, e não a quem emite depois dela: o `upgrade` já renova o código novo. Antes disso, a renovação ficava para a primeira `emitir` depois da virada, que custou 36.160.503 stroops (3,6 XLM) a um fornecedor ([transação](https://stellar.expert/explorer/testnet/tx/add528318ef776fe18f959d25a43c648d51a514c599fca4c2804167d3abb6e13), num grafo anterior).

## O que não entra aqui

- Taxas de PSP, de rede de pagamento ou de câmbio para o real digital: o TREAL é um ativo de teste.
- Quem paga as taxas em produção: na demonstração, cada participante paga a sua; um PSP pode patrocinar as transações dos clientes (fee bump) e cobrar de outro jeito.
