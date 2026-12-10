# Custos do Racha

Quanto custa implantar o Racha e liquidar uma nota com o split payment, medido na testnet da Stellar em 9/12/2026. Os números saem de [`scripts/custos.sh`](../scripts/custos.sh), que grava [`evidencias/custos/custos.txt`](evidencias/custos/custos.txt): o `ctg estimate deploy` de cada contrato, a simulação da primeira implantação de um código novo e a taxa cobrada de verdade (`fee_charged`, lida do Horizon) em cada transação da implantação e da [demonstração](evidencias/demo/demo.log).

Conversão: 1 XLM = 10.000.000 stroops; R$ 0,7005 por XLM (CoinGecko, 8/12/2026 20:32 UTC). Trate os valores em reais como ordem de grandeza.

**Testnet e rede principal.** Quase todo o custo é aluguel de armazenamento, e o aluguel não é igual nas duas redes. O protocolo calcula a tarifa por KB pelo tamanho médio do estado vivo de cada rede, interpolando entre dois limites da configuração, com piso de 1.000 stroops por KB. Hoje ([`custos.txt`](evidencias/custos/custos.txt), seção 4, lido com `stellar network settings --internal`): 2.471 stroops por KB na testnet (estado vivo de 5,0 GB, para um alvo de 7 GB) e 1.000 na rede principal (1,5 GB de 3 GB, abaixo do piso). O prazo mínimo de uma entrada nova também muda: 120.960 ledgers (cerca de 7 dias) na testnet e 2.073.600 (cerca de 120 dias) na rede principal ([`ttl-redes.txt`](evidencias/custos/ttl-redes.txt)). Aqui o contrato leva cada entrada nova a 60 dias; lá ela já nasceria com 120. As duas diferenças quase se anulam. Com o aluguel de cada transação lido do meta dela, o `custos.sh` estima cada operação na rede principal: tarifa da principal sobre a da testnet, vezes 2 no prazo das entradas novas, e o resto da taxa igual. A `emitir` sairia por cerca de 0,81 vez o valor da testnet, e a nota inteira, por 0,16 a 0,20 XLM. As tarifas mudam com o estado das redes: refaça a conta com o `custos.sh` antes de usar os números. Os prazos dos contratos (renovar quando faltam menos de 30 dias, até 60) continuam valendo na rede principal; só passam a agir depois dos primeiros 90 dias.

## Por nota fiscal

| Operação | Quem paga a taxa | Taxa cobrada na testnet | Em XLM | Em R$ | Estimativa na rede principal |
|---|---|---|---|---|---|
| `emitir` (cobrança da nota) | fornecedor | 1.965.392 e 1.966.182 stroops (5 emissões de um item, entre elas a do atacado); 1.967.923 a nota mista, de duas linhas; 1.322.201 a nota cobrada de novo, que já tinha o índice | 0,1966 | 0,138 | 1.592.817 e 1.593.456 (0,159 XLM); 1.595.197; 1.072.227 |
| `pagar` (cada parte) | comprador | 9.821 e 9.822 stroops (6) | 0,0010 | 0,0007 | igual (não paga aluguel) |
| `liquidar`, comprador ainda sem entrada de crédito | quem pede (o PSP) | 448.249 e 450.084 stroops | 0,0448 a 0,0450 | 0,031 | 366.333 e 368.168 |
| `liquidar`, comprador que já tem entrada de crédito | quem pede | 26.744 stroops (2) | 0,0027 | 0,0019 | 21.838 |
| `cancelar` | fornecedor ou comprador | 14.105 sem devolução (2), 18.776 com devolução | 0,0014 a 0,0019 | 0,001 | 9.199 e 13.870 |
| `pagar` que falhou na rede (demonstração, 3a) | comprador | 8.777 stroops | 0,0009 | 0,0006 | igual |

Uma nota paga em uma ou duas partes e liquidada custa, somando todos, de 0,20 a 0,24 XLM na testnet, ou R$ 0,14 a R$ 0,17, dividido entre fornecedor, comprador e PSP; na rede principal, pela estimativa, de 0,16 a 0,20 XLM (R$ 0,11 a R$ 0,14). Uma transação que falha na rede também paga taxa (pouca: a execução para no primeiro erro).

**Estimativa antes do envio, ao lado da cobrada.** O `ctg estimate` só estima a implantação. Para as operações, a estimativa é a da simulação que o `ctg invoke` faz antes de enviar: a taxa máxima que a transação declara (a do envelope, lida com `stellar tx fetch`), que o [`custos.txt`](evidencias/custos/custos.txt) mostra ao lado da cobrada, na seção 4. A simulação fica acima da cobrança, com folga para o aluguel e os recursos: `emitir` 2.263.716 estimados contra 1.965.392 cobrados (15% acima), `liquidar` 518.078 contra 448.249, `pagar` 14.817 contra 9.821, `cancelar` 20.237 contra 14.105. A diferença volta a quem paga: a rede cobra o que foi usado.

**Onde está o custo.** Quase tudo é aluguel de armazenamento, não processamento. A `emitir` cria duas entradas novas (a cobrança e o índice da nota do fornecedor, que guarda a data de emissão e o hash do conteúdo da nota) e paga o aluguel delas por 60 dias; cobrar de novo uma nota cancelada sai mais barato, porque o índice já existe. A `liquidar` cria a entrada de crédito do comprador na primeira compra dele (cerca de 0,04 XLM); depois, só a atualiza, mesmo que o crédito tenha se esgotado numa venda: a entrada zerada continua gravada, porque apagá-la não devolve aluguel e a próxima compra pagaria a criação de novo (na demonstração, a confecção gastou todo o crédito no passo 2 e a liquidação da nota cobrada de novo, no 3b, custou 26.744 stroops). Nota sem imposto (alíquota zero) e fornecedor sem crédito a compensar não criam entrada nenhuma. Para baratear a emissão, o prazo de vida das cobranças pode cair para perto do vencimento típico e ser renovado por quem paga.

## Implantação

Cada versão do código paga, na primeira implantação, o envio do WASM e a renovação dele por 60 dias; as seguintes, com o código já na rede, pagam só a criação do contrato. Onde o código atual foi implantado pela primeira vez: o do `racha`, no grafo do README; o das `regras`, no grafo anterior (9/12, 17h); o da `apuracao`, que não mudou, num grafo de 9/12 que parou antes da demonstração. Em stroops (1 XLM = 10.000.000).

| Contrato | Primeira implantação, cobrada (envio + criação) | Primeira implantação, simulada agora (envio + criação + renovação do código) | Com o código já na rede, cobrada (só a criação) | `ctg estimate deploy` agora |
|---|---|---|---|---|
| `regras` | 5.112.994 + 38.985.974 = 44.098.968 (4,41 XLM, R$ 3,09) | 6.406.399 + 436.586 + 48.164.125 = 55.007.110 (5,50 XLM) | 375.601 (0,04 XLM), no grafo atual | 436.586 (0,04 XLM) |
| `apuracao` | 9.593.304 + 72.834.522 = 82.427.826 (8,24 XLM, R$ 5,77) | 11.979.548 + 436.595 + 90.303.446 = 102.719.589 (10,27 XLM) | 375.610 (0,04 XLM), no grafo atual | 436.595 (0,04 XLM) |
| `racha` | 31.296.511 + 237.485.991 = 268.782.502 (26,88 XLM, R$ 18,83) | 36.047.872 + 1.176.941 + 272.162.594 = 309.387.407 (30,94 XLM) | 995.618 (0,10 XLM), na [implantação do zero](evidencias/implantacao-do-zero/implantacao.log) | 1.176.941 (0,12 XLM) |

**Por que a primeira implantação custa tanto, e o `ctg estimate deploy` não a vê.** O construtor de cada contrato renova o prazo de vida da instância para 60 dias, e essa renovação estende também o código (WASM). Um código recém-enviado tem o prazo mínimo da testnet (120.960 ledgers, cerca de 7 dias), e levá-lo a 1.036.800 ledgers é o que pesa: no `racha`, um WASM de 21 KB, cerca de 23,6 XLM, 88% da primeira implantação; com o envio do WASM, 99,6%. O `ctg estimate deploy` simula só a criação, com o código que já está na rede e renovado, e por isso fica perto da quarta coluna (de 15% a 20% acima; na implantação do zero, com o mesmo código, a criação custou 367.051, 367.060 e 995.618). Com um código que a rede ainda não tem, a simulação dele falha e não dá número nenhum ([friction log](FRICTION_LOG.md), item 16).

**Como estimar a primeira implantação.** O [`custos.sh`](../scripts/custos.sh) simula as partes que faltam, sem enviar nada ([`custos.txt`](evidencias/custos/custos.txt), seção 1b): o envio de um WASM que a rede não tem (o código da rede com uma seção a mais, que muda o hash, em `stellar contract upload --build-only` e `stellar tx simulate`) e a renovação do código pelos 915.840 ledgers que separam o prazo mínimo dos 60 dias (`stellar contract extend --build-only`), e soma a criação estimada pelo Caatinga. A soma fica de 15% a 25% acima do que a primeira implantação custou: é a taxa máxima que a simulação declara, com folga, como nas operações. Para um código novo, rode `bash scripts/custos.sh` antes e leia a seção 1b, que dá a ordem de grandeza de um código do mesmo tamanho; o custo cresce com o tamanho do WASM (a `apuracao`, de 5 KB, custou 7,86, 8,33, 8,14, 8,05 e 8,24 XLM em cinco versões; ver o histórico em [`custos.txt`](evidencias/custos/custos.txt)).

## Ligação, ativo e atualização

| Operação | Conta | Taxa cobrada | Em XLM |
|---|---|---|---|
| `ctg wire`: `apuracao.autorizar_psp` | fisco | 268.629 | 0,0269 |
| `ctg wire` de novo, com o PSP já autorizado (`implantar.sh` depois da demonstração) | fisco | 3.787 | 0,0004 |
| Criar o SAC do TREAL (`stellar contract asset deploy`) | emissor | 115.821 | 0,0116 |
| Autorizar o roteador no SAC (`set_authorized`) | emissor | 254.711 | 0,0255 |
| Operações clássicas (trustline, autorização, emissão, suspensão) | cada conta | 100 cada | 0,00001 |
| `ctg upgrade regras` para 2027, a primeira vez (na demonstração registrada): envio do código | fisco | 5.391.113 | 0,5391 |
| `ctg upgrade regras` para 2027, a primeira vez: `upgrade`, que já renova o código novo por 60 dias | fisco | 40.729.077 | 4,0729 |
| `ctg upgrade regras` com o código já na rede e renovado (as viradas da demonstração registrada, e a volta a 2026 quando ela roda de novo) | fisco | 3.829 | 0,0004 |

A virada de ano custa ao fisco cerca de 4,6 XLM na primeira vez, e não a quem emite depois dela: o `upgrade` já renova o código novo. Antes disso, a renovação ficava para a primeira `emitir` depois da virada, que custou 36.160.503 stroops (3,6 XLM) a um fornecedor ([transação](https://stellar.expert/explorer/testnet/tx/add528318ef776fe18f959d25a43c648d51a514c599fca4c2804167d3abb6e13), num grafo anterior).

## Custo de regime: a renovação dos contratos

Os contratos não renovam o próprio prazo de vida nas operações de cliente. Quem renova é o [`scripts/renovar.sh`](../scripts/renovar.sh), toda segunda-feira pelo workflow [`renovar.yml`](../.github/workflows/renovar.yml) ([registro](evidencias/grafo/renovar.log); a [execução registrada do workflow](evidencias/ci/renovar-agendado.log) foi disparada à mão, porque o repositório ainda não passou por uma segunda-feira). Cada entrada só é renovada quando faltam menos de 30 dias, e então vai a 60: a instância e o código de cada contrato, pela função `renovar`, pagos pelo PSP e pelo fisco; a instância do SAC do TREAL, que o próprio SAC só estende por 7 dias a cada uso, paga pelo emissor; o saldo do roteador no SAC; e cada cobrança viva (aberta, parcial ou quitada), com a nota dela, para que nenhuma vá ao arquivo antes do vencimento (até 180 dias) e da liquidação. Quase todo o custo é o aluguel do código: pela criação de cada contrato (que levou o código de cerca de 7 a 60 dias de vida, 915.840 ledgers), 30 dias de código (518.400 ledgers) custam, na testnet, cerca de 13,4 XLM pelo `racha`, 4,1 pela `apuracao` e 2,2 pelas `regras`: uns 20 XLM por mês (R$ 14); na rede principal, com a tarifa de 1.000 stroops por KB, uns 8 XLM por mês (R$ 6). O resto é pequeno: no registro, a instância do SAC, de 6 para 60 dias, custou 873.564 stroops (0,09 XLM), o saldo do roteador, de 29 para 60, 229.737 (0,02 XLM), e o `renovar` de um contrato que ainda tem mais de 30 dias, uns 1.550. É o custo fixo de manter o sistema na rede, e entra na tarifa do PSP. O [painel do PSP](../scripts/painel.ts) mostra o prazo de vida de cada uma dessas entradas e acusa a que tiver menos de 14 dias.

Se o job parar, o contrato vai ao arquivo depois dos 60 dias, e a primeira operação seguinte paga a restauração automática, código incluído. Num repositório público, o GitHub desliga os workflows agendados depois de 60 dias sem atividade no repositório: sem commits, o grafo do README iria ao arquivo uns 4 meses depois do último. O `renovar.sh` não depende do GitHub e roda em qualquer agendador (cron, um job do PSP); em produção, é o que o PSP, o fisco e o emissor fariam. Uma cobrança liquidada ou cancelada não é renovada: vai ao arquivo 60 dias depois do último uso, e só a reemissão da nota cancelada, que lê o índice dela, pagaria a restauração automática. A autorização do roteador na apuração e o crédito de cada empresa são renovados a cada uso (cada liquidação renova a autorização do PSP e os créditos em que mexe); um crédito parado por mais de 60 dias vai ao arquivo, e a liquidação seguinte que o usa paga a restauração automática; nada se perde.

## O que não entra aqui

- Taxas de PSP, de rede de pagamento ou de câmbio para o real digital: o TREAL é um ativo de teste.
- Quem paga as taxas em produção: na demonstração, cada participante paga a sua; um PSP pode patrocinar as transações dos clientes (fee bump) e cobrar de outro jeito.
