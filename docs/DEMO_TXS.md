# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. As outras recusas da demonstração (a mesma nota cobrada de novo com outro valor, `NotaDiferente`, no passo 3b, e a liquidação antes da autorização do fornecedor, no passo 3c) não aparecem aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [a1c5d936f4ff…](https://stellar.expert/explorer/testnet/tx/a1c5d936f4ff0791a3f7831cb7d3a77d3a48383772407cacaa3a924e98c498f1) | 0.1965392 |
| 2 | `racha.pagar` | confeccao | [90654aefaf2c…](https://stellar.expert/explorer/testnet/tx/90654aefaf2c58276626c61dedc6a2eccad80fa946386537c01316df57aa1207) | 0.0009821 |
| 3 | `racha.pagar` | confeccao | [a94fb06422dc…](https://stellar.expert/explorer/testnet/tx/a94fb06422dcdfc9bda09637c3ee6e1675f1a87e8e880d21e717b6cdcb5493a9) | 0.0009822 |
| 4 | `racha.liquidar` | psp | [7c6f48447435…](https://stellar.expert/explorer/testnet/tx/7c6f48447435b36518db51759a80eb6ce8035bde468f61702e8c61f9acda7141) | 0.0448249 |
| 5 | `racha.emitir` | confeccao | [d7da539aa554…](https://stellar.expert/explorer/testnet/tx/d7da539aa5543dc0db3be58f3a957c775c840ca4e64665ca28573b7ee8c557b6) | 0.1966182 |
| 6 | `racha.pagar` | loja | [f112aba75c46…](https://stellar.expert/explorer/testnet/tx/f112aba75c4650047a2793b2fb0e608bfe034570a4e1ec5f4c36238a8679860b) | 0.0009822 |
| 7 | `racha.liquidar` | psp | [c7552a6000f8…](https://stellar.expert/explorer/testnet/tx/c7552a6000f85700a2227df365b0b328cc7c511bd4215a0fd2ddd7bc432315f5) | 0.0450084 |
| 8 | `racha.emitir` | fiacao | [2bd46ecde0a1…](https://stellar.expert/explorer/testnet/tx/2bd46ecde0a154ae7ce4bc9b6a37786ddb881a30eeb693f75bf9d4adcb103786) | 0.1966182 |
| 9 | `racha.pagar (falhou na rede)` | loja | [f37eac670ef1…](https://stellar.expert/explorer/testnet/tx/f37eac670ef1440b41de33cf672a5ace860c81aea7684f886ca000bf0642241f) | 0.0008777 |
| 10 | `racha.cancelar` | fiacao | [072fae622518…](https://stellar.expert/explorer/testnet/tx/072fae622518d2f5af2a9b5a4d522bd1ad0676bf11bea8944b7b5ed96007ae41) | 0.0014105 |
| 11 | `racha.emitir` | fiacao | [ee405450ce05…](https://stellar.expert/explorer/testnet/tx/ee405450ce058c6f7a22b8641dd84783edaf536fba6d049ca3390e0f992d931e) | 0.1966182 |
| 12 | `racha.pagar` | confeccao | [66ae26d82ca2…](https://stellar.expert/explorer/testnet/tx/66ae26d82ca256856104a5b1774e3dfd1e334a3b3243324d517164ba8da12ac7) | 0.0009821 |
| 13 | `racha.cancelar` | fiacao | [db5095d828a0…](https://stellar.expert/explorer/testnet/tx/db5095d828a090d550b7380c091d00d53bdbfccfb30305a6d68c06e418ee0cee) | 0.0018776 |
| 14 | `racha.emitir` | fiacao | [6e2e77390453…](https://stellar.expert/explorer/testnet/tx/6e2e7739045325b4acdfe62197299db2366c5e111514cfb97f51d8269bb21592) | 0.1322201 |
| 15 | `racha.pagar` | confeccao | [e9e2083778a1…](https://stellar.expert/explorer/testnet/tx/e9e2083778a1b0a862afcd97c451304c73cad215073145ecff09e5c12f7e10e3) | 0.0009822 |
| 16 | `racha.liquidar` | psp | [0bf8a5a53b50…](https://stellar.expert/explorer/testnet/tx/0bf8a5a53b509083c3d2f3de1b3f2702b74775bc0b7dde9a3d43a6a0ffb33bf6) | 0.0026744 |
| 17 | `racha.emitir` | atacado | [8ed859758625…](https://stellar.expert/explorer/testnet/tx/8ed8597586255b2dc34414d8bc71832d806e73e0ca107756e895a0345ea38556) | 0.1966182 |
| 18 | `racha.pagar` | loja | [ba9ed940d0f1…](https://stellar.expert/explorer/testnet/tx/ba9ed940d0f1475bbb4f1a9872a83c6c8779aa075b9d24069c8d0d35986fc3a8) | 0.0009822 |
| 19 | `racha.liquidar` | psp | [6b654bb1b65e…](https://stellar.expert/explorer/testnet/tx/6b654bb1b65e0b0db449958176210bcc9590be0d34c6c5d20e777d816ee87607) | 0.0026744 |
| 20 | `racha.emitir` | fiacao | [5c2a933edd9e…](https://stellar.expert/explorer/testnet/tx/5c2a933edd9e3bf9c56e97d4cda1abd6b61e3e2ae5feee15a31ff677b4ccb538) | 0.1967923 |
| 21 | `racha.cancelar` | fiacao | [a011138fc1e9…](https://stellar.expert/explorer/testnet/tx/a011138fc1e97744faf8fac303775ff9886d2ba48edeb8a65cc672ccf8610dfa) | 0.0014105 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, a demonstração rodou de novo no mesmo grafo, voltando as regras a 2026 antes de virar outra vez ([registro](evidencias/demo/demo-de-novo.log)), e o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

Esta é a execução que aparece no vídeo. Depois dela, às 23h07 de 9/12/2026 em Brasília (2h07 UTC de 10/12), as `regras` do grafo passaram à CBS de 2027 aprovada pelo plenário do Senado naquele dia, 10,4% ([registro](evidencias/grafo/upgrade-senado.log)): a seção 4 do registro da demonstração mostra a tabela anterior, com a CBS de 2027 em 11,2% (112.000 ppm). As transações do grafo anterior (o da primeira versão do vídeo) estão em [`evidencias/grafo-anterior/DEMO_TXS.md`](evidencias/grafo-anterior/DEMO_TXS.md).
