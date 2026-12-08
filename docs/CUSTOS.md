# Custos do Racha

Quanto custa implantar o Racha e liquidar uma nota com o split payment, medido na testnet da Stellar em 8/12/2026. Os números saem de [`scripts/custos.sh`](../scripts/custos.sh), que grava [`evidencias/custos/custos.txt`](evidencias/custos/custos.txt): o `ctg estimate deploy` de cada contrato e a taxa cobrada de verdade (`fee_charged`, lida do Horizon) em cada transação da implantação e da [demonstração](evidencias/demo/demo.log).

Conversão: 1 XLM = 10.000.000 stroops; R$ 0,7005 por XLM (CoinGecko, 8/12/2026 20:32 UTC). As tarifas de recursos da testnet seguem as da rede principal, mas a rede pode mudá-las; trate os valores em reais como ordem de grandeza.

## Por nota fiscal

| Operação | Quem paga a taxa | Taxa cobrada | Em XLM | Em R$ |
|---|---|---|---|---|
| `emitir` (cobrança da nota) | fornecedor | 1.577.527 stroops (igual nas 7 emissões) | 0,1578 | 0,111 |
| `pagar` (cada parte) | comprador | 9.111 stroops (5) | 0,0009 | 0,0006 |
| `liquidar`, primeira compra do comprador | quem pede (o PSP) | 422.309 e 420.473 stroops | 0,0422 | 0,030 |
| `liquidar`, comprador que já tem crédito | quem pede | 25.659 stroops | 0,0026 | 0,0018 |
| `cancelar` | fornecedor ou comprador | 13.002 stroops (média de 4) | 0,0013 | 0,0009 |
| `pagar` que falhou na rede (demonstração, 3a) | comprador | 8.067 stroops | 0,0008 | 0,0006 |

Uma nota paga em duas partes e liquidada custa, somando todos, de 0,16 a 0,20 XLM, ou R$ 0,11 a R$ 0,14, dividido entre fornecedor, comprador e PSP. Uma transação que falha na rede também paga taxa (pouca: a execução para no primeiro erro).

**Onde está o custo.** Quase tudo é aluguel de armazenamento, não processamento. A `emitir` cria duas entradas novas (a cobrança e o índice da nota do fornecedor) e paga o aluguel delas por 60 dias. A `liquidar` cria a entrada de crédito do comprador na primeira compra dele (cerca de 0,04 XLM); depois, só a atualiza. O fornecedor sem crédito a compensar não ganha entrada nova (correção da revisão: uma entrada zerada só custaria aluguel). Para baratear a emissão, o prazo de vida das cobranças pode cair para perto do vencimento típico e ser renovado por quem paga.

## Implantação

| Contrato | Primeira implantação do código (envio + criação) | Com o código já na rede (só a criação) | `ctg estimate deploy` agora |
|---|---|---|---|
| `regras` | 4.713.960 + 35.967.622 = 40.681.582 (4,07 XLM, R$ 2,85) | 352.500 (0,04 XLM) | 412.263 (0,04 XLM) |
| `apuracao` | 9.697.223 + 73.635.409 = 83.332.632 (8,33 XLM, R$ 5,84) | 352.508 (0,04 XLM) | 412.271 (0,04 XLM) |
| `racha` | 23.667.825 + 179.819.278 = 203.487.103 (20,35 XLM, R$ 14,25) | 955.844 (0,10 XLM) | 1.110.455 (0,11 XLM) |

**Por que a primeira implantação custa tanto, e a estimativa tão pouco.** O construtor de cada contrato renova o prazo de vida da instância para 60 dias, e essa renovação estende também o código (WASM). Quando o código acabou de ser enviado, ele tem o prazo mínimo da testnet (120.960 ledgers, cerca de 7 dias), e levá-lo a 1.036.800 ledgers (60 dias) é o que pesa: conferido na rede, o código da `apuracao` foi criado no ledger 6.147.020 e vale até o 7.183.820. Um WASM de 14 KB (o `racha`) custa 18 XLM de renovação. No grafo atual, os três contratos foram criados com o código já na rede e renovado, e custaram 0,04, 0,04 e 0,10 XLM, o que bate com o `ctg estimate deploy`: ele simula com o estado atual da rede. Conclusão prática: rode o `ctg estimate deploy` antes de enviar o código pela primeira vez, ou some a renovação do código.

## Ligação, ativo e atualização

| Operação | Conta | Taxa cobrada | Em XLM |
|---|---|---|---|
| `ctg wire`: `apuracao.autorizar_psp` | fisco | 252.202 | 0,0252 |
| Criar o SAC do TREAL (`stellar contract asset deploy`) | emissor | 115.821 | 0,0116 |
| Autorizar o roteador no SAC (`set_authorized`) | emissor | 222.293 | 0,0222 |
| Operações clássicas (trustline, autorização, emissão, suspensão) | cada conta | 100 cada | 0,00001 |
| `ctg upgrade regras` para 2027: envio do código | fisco | 4.713.960 | 0,4714 |
| `ctg upgrade regras` para 2027: `upgrade`, que já renova o código novo por 60 dias | fisco | 35.616.252 | 3,5616 |
| `ctg upgrade regras` com o código de 2027 já na rede e renovado (o da demonstração registrada) | fisco | 3.828 | 0,0004 |

A virada de ano custa ao fisco cerca de 4 XLM, e não a quem emite depois dela. Antes da correção, a renovação do código novo ficava para a primeira `emitir` depois da virada, que custou 36.160.503 stroops (3,6 XLM) a um fornecedor.

## O que não entra aqui

- Taxas de PSP, de rede de pagamento ou de câmbio para o real digital: o TREAL é um ativo de teste.
- Quem paga as taxas em produção: na demonstração, cada participante paga a sua; um PSP pode patrocinar as transações dos clientes (fee bump) e cobrar de outro jeito.
