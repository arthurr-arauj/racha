# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [2064b24ca4e4…](https://stellar.expert/explorer/testnet/tx/2064b24ca4e4900aaf4523eda053a16c4783554b6e06d007bf1f6f70e223f76b) | 0.1718844 |
| 2 | `racha.pagar` | confeccao | [0c01b01b75a2…](https://stellar.expert/explorer/testnet/tx/0c01b01b75a26c674d313134e18a4f7d1599171898daa5873203982e7d1a2ba2) | 0.0009808 |
| 3 | `racha.pagar` | confeccao | [de2e4639e867…](https://stellar.expert/explorer/testnet/tx/de2e4639e867f63df23a25f65267eeb9476d1c4f7064518cf3f8938286523202) | 0.0009808 |
| 4 | `racha.liquidar` | psp | [668948f4130c…](https://stellar.expert/explorer/testnet/tx/668948f4130c2142543587e25304e4786155a14d9b8468119f7596c46d775d76) | 0.0426741 |
| 5 | `racha.emitir` | confeccao | [375fabb2d92e…](https://stellar.expert/explorer/testnet/tx/375fabb2d92eb99f6354e830d1db3cb41d87ecb121233b4557bd79cabfc175a6) | 0.1718844 |
| 6 | `racha.pagar` | loja | [f8e81e2d7f26…](https://stellar.expert/explorer/testnet/tx/f8e81e2d7f26a1ba2591855f48d4aba9b77911b3950a3b7e3233249154423f99) | 0.0009808 |
| 7 | `racha.liquidar` | psp | [1188d4b0fc83…](https://stellar.expert/explorer/testnet/tx/1188d4b0fc837139a5a4e7da124fdf771ebf9b5eea6fd66a9c778a2382c54c09) | 0.0428577 |
| 8 | `racha.emitir` | fiacao | [c9a461b0040a…](https://stellar.expert/explorer/testnet/tx/c9a461b0040a0b34fbde2d4f0b590163b6b38d901f14e191a8289b74ddc63534) | 0.1718844 |
| 9 | `racha.pagar (falhou na rede)` | loja | [739a0cfff0bc…](https://stellar.expert/explorer/testnet/tx/739a0cfff0bc9f7c21d445f6a4df9fab9eb6344770c0b044262c421a92ec7e63) | 0.0008763 |
| 10 | `racha.cancelar` | fiacao | [331938c84d5a…](https://stellar.expert/explorer/testnet/tx/331938c84d5a2fe150c09abe068997a3b4cee4736f6bb05e1a6e534674ca9ad8) | 0.0013644 |
| 11 | `racha.emitir` | fiacao | [e76d0b166e09…](https://stellar.expert/explorer/testnet/tx/e76d0b166e093ed07706a45d2c50d066df74ca35c5c9f993e1443c86e1cb43e5) | 0.1718844 |
| 12 | `racha.pagar` | confeccao | [9c3a1bccebce…](https://stellar.expert/explorer/testnet/tx/9c3a1bccebceef49fa86989d177671abcc71f8181ff81572022acfc662eb7a4a) | 0.0009808 |
| 13 | `racha.cancelar` | fiacao | [3126a4fe9543…](https://stellar.expert/explorer/testnet/tx/3126a4fe95437f0b9b7c1ad7e4944be246a83bf23ddb484917058ea340b7852f) | 0.0018316 |
| 14 | `racha.emitir` | fiacao | [0c1ae99bb2f2…](https://stellar.expert/explorer/testnet/tx/0c1ae99bb2f254cd057c9826bcb05359a857d67aa75ad456bf89b6c5ebca66e2) | 0.1216674 |
| 15 | `racha.pagar` | confeccao | [797189574775…](https://stellar.expert/explorer/testnet/tx/7971895747755c368c849ed6d5127ef28ef7159e1c7d4f51468d923d9b937bfd) | 0.0009808 |
| 16 | `racha.liquidar` | psp | [923b8beac73f…](https://stellar.expert/explorer/testnet/tx/923b8beac73f19128866ea710a5ee6c3e194661fda30a1a31c6ca6858be0fe29) | 0.0026316 |
| 17 | `racha.emitir` | atacado | [8ca5fdd9dc4c…](https://stellar.expert/explorer/testnet/tx/8ca5fdd9dc4cef9173a2aa2259a419972e2fb69a99446a364114a0265a35e3d7) | 0.1718844 |
| 18 | `racha.pagar` | loja | [8ba229b3497b…](https://stellar.expert/explorer/testnet/tx/8ba229b3497bbce3623c67e9943773ed637e68900024c81163295d23aa7e264a) | 0.0009808 |
| 19 | `racha.liquidar` | psp | [0a53e9462142…](https://stellar.expert/explorer/testnet/tx/0a53e94621421fbd9ff3bc94a1ff6f8c9755cbf86fc4f11580a9b451bdfcf98d) | 0.0026316 |
| 20 | `racha.emitir` | fiacao | [41541f5872f9…](https://stellar.expert/explorer/testnet/tx/41541f5872f95e9faf88f0eb0297ac14046801f83c44bc2218e406c767c518fa) | 0.1723822 |
| 21 | `racha.cancelar` | fiacao | [092b2c9d78ba…](https://stellar.expert/explorer/testnet/tx/092b2c9d78bac1b061349c3bb5e7eb7f638e5d326b948ede4d2d29303b4ffc01) | 0.0013661 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, a demonstração rodou de novo no mesmo grafo, voltando as regras a 2026 antes de virar outra vez ([registro](evidencias/demo/demo-de-novo.log)), e o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

Esta é a execução que aparece no vídeo. As transações do grafo anterior (o da primeira versão do vídeo) estão em [`evidencias/grafo-anterior/DEMO_TXS.md`](evidencias/grafo-anterior/DEMO_TXS.md).
