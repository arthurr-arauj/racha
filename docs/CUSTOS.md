# Custos do Racha

Quanto custa implantar o Racha e liquidar uma nota com o split payment, medido na testnet da Stellar em 8/12/2026. Os números saem de [`scripts/custos.sh`](../scripts/custos.sh), que grava [`evidencias/custos/custos.txt`](evidencias/custos/custos.txt): o `ctg estimate deploy` de cada contrato e a taxa cobrada de verdade (`fee_charged`, lida do Horizon) em cada transação da implantação e da [demonstração](evidencias/demo/demo.log).

Conversão: 1 XLM = 10.000.000 stroops; R$ 0,703 por XLM (CoinGecko, 8/12/2026 19:46 UTC). As tarifas de recursos da testnet seguem as da rede principal, mas a rede pode mudá-las; trate os valores em reais como ordem de grandeza.

## Por nota fiscal

| Operação | Quem paga a taxa | Taxa cobrada (média) | Em XLM | Em R$ |
|---|---|---|---|---|
| `emitir` (cobrança da nota) | fornecedor | 1.453.901 stroops (7 transações) | 0,1454 | 0,102 |
| `pagar` (cada parte) | comprador | 9.097 stroops (5) | 0,0009 | 0,0006 |
| `liquidar` (divisão em três e crédito) | quem pede (o PSP) | 562.203 stroops (3; de 428.402 a 829.331) | 0,0562 | 0,040 |
| `cancelar` | fornecedor ou comprador | 13.114 stroops (4) | 0,0013 | 0,0009 |

Uma nota paga em duas partes e liquidada custa, somando todos, entre 0,19 e 0,23 XLM, ou R$ 0,13 a R$ 0,16, dividido entre fornecedor, comprador e PSP.

**Onde está o custo.** Quase tudo é aluguel de armazenamento, não processamento. A `emitir` cria duas entradas novas (a cobrança e o índice da NF-e) e paga o aluguel delas por 60 dias. A primeira `liquidar` de uma empresa cria a entrada de créditos dela na apuração (829.331 stroops); as seguintes só atualizam (cerca de 428 mil). Já a `pagar` não cria nada e custa menos de um milésimo de XLM. Para baratear a emissão, o prazo de vida das cobranças pode cair para 30 dias, perto do vencimento típico, e ser renovado por quem paga.

## Implantação (uma vez)

| Contrato | Envio do código | Criação (com o construtor) | Total cobrado | Em R$ | `ctg estimate deploy` hoje |
|---|---|---|---|---|---|
| `regras` | 4.344.792 | 33.181.701 | 37.526.493 (3,75 XLM) | 2,64 | 38.180.881 (3,82 XLM) |
| `apuracao` | 9.144.781 | 69.465.342 | 78.610.123 (7,86 XLM) | 5,53 | 415.886 (0,04 XLM) |
| `racha` | 23.278.081 | 176.885.128 | 200.163.209 (20,02 XLM) | 14,08 | 1.120.359 (0,11 XLM) |
| **Total** | | | **316.299.825 (31,63 XLM)** | **22,24** | |

**Por que a estimativa de hoje é tão menor para `apuracao` e `racha`.** O construtor de cada contrato renova o prazo de vida da instância para 60 dias, e essa renovação estende também o código (WASM) do contrato. Na implantação, o código tinha acabado de ser enviado, com o prazo mínimo da testnet (120.960 ledgers, cerca de 7 dias), e o construtor o levou a 1.036.800 ledgers (60 dias): conferido na rede, o código da `apuracao` foi criado no ledger 6.147.020 e vale até o 7.183.820. Essa renovação de um WASM de 14 KB (o `racha`) é o que pesa. O `ctg estimate deploy` simula a implantação com o estado atual da rede, em que esses códigos já estão lá com 60 dias pagos, então ele mostra o custo de uma segunda instância do mesmo código. Para as `regras`, a estimativa é de 2027 (a versão vigente na configuração), cujo código foi enviado na atualização e ainda tem o prazo mínimo, por isso bate com o custo real. Conclusão prática: rode o `ctg estimate deploy` antes de enviar o código pela primeira vez, ou some o custo de renovar o código.

## Ligação, ativo e atualização

| Operação | Conta | Taxa cobrada | Em XLM |
|---|---|---|---|
| `ctg wire`: `apuracao.autorizar_psp` | fisco | 255.932 | 0,0256 |
| Criar o SAC do TREAL (`stellar contract asset deploy`) | emissor | 115.821 | 0,0116 |
| Autorizar o roteador no SAC (`set_authorized`) | emissor | 225.560 | 0,0226 |
| Operações clássicas (trustline, autorização, emissão) | cada conta | 100 cada | 0,00001 |
| `ctg upgrade regras` para 2027: envio do código | fisco | 4.346.636 | 0,4347 |
| `ctg upgrade regras` para 2027: chamada `upgrade` | fisco | 3.822 | 0,0004 |

## O que não entra aqui

- Taxas de PSP, de rede de pagamento ou de câmbio para o real digital: o TREAL é um ativo de teste.
- Quem paga as taxas em produção: na demonstração, cada participante paga a sua; um PSP pode patrocinar as transações dos clientes (fee bump) e cobrar de outro jeito.
