# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [6dc83e714a9d…](https://stellar.expert/explorer/testnet/tx/6dc83e714a9d4321329e96c0a2a401211f9467eac697ffab849001d812e43832) | 0.1556049 |
| 2 | `racha.pagar` | confeccao | [119957b6b4e4…](https://stellar.expert/explorer/testnet/tx/119957b6b4e416773d35c500124ce54cf188e7fdf848517b65fe8002033cbb7d) | 0.0009825 |
| 3 | `racha.pagar` | confeccao | [74f362af5c5a…](https://stellar.expert/explorer/testnet/tx/74f362af5c5af2607f892e84a42ec5e9fe1a6e6e3ed2ea1b538d68f8f7a1174b) | 0.0009826 |
| 4 | `racha.liquidar` | psp | [698e1beff2fb…](https://stellar.expert/explorer/testnet/tx/698e1beff2fb973d142ea4e6b2ac9c5ba46b8cf609230269d9941bb33a093701) | 0.0415274 |
| 5 | `racha.emitir` | confeccao | [dac4ba1c6f41…](https://stellar.expert/explorer/testnet/tx/dac4ba1c6f41178aa73cfff0322db3d8cd953c42dc8444b6f8bbc48e09d7895c) | 0.1556049 |
| 6 | `racha.pagar` | loja | [d6afcfa56262…](https://stellar.expert/explorer/testnet/tx/d6afcfa5626294b0189de0bdb8b1a68ee742f0ae385dbb22863dbb8800c1560e) | 0.0009826 |
| 7 | `racha.liquidar` | psp | [ea1c15650299…](https://stellar.expert/explorer/testnet/tx/ea1c15650299a95867ea286eba6aa20ed0bc3669bee2f161179e99f6058a264d) | 0.0417283 |
| 8 | `racha.emitir` | fiacao | [015ccd9b6e4c…](https://stellar.expert/explorer/testnet/tx/015ccd9b6e4c8da6063e915cc4693fa47802382793bddd11841ebac358a0dc0f) | 0.1556725 |
| 9 | `racha.pagar (falhou na rede)` | loja | [0bc3c2d50cfb…](https://stellar.expert/explorer/testnet/tx/0bc3c2d50cfbd9345b9870013049e200041e23dc42736c6303e998149d5a9b13) | 0.0008781 |
| 10 | `racha.cancelar` | fiacao | [0eff2b2c1a0a…](https://stellar.expert/explorer/testnet/tx/0eff2b2c1a0a7ff0e883205f82a9694ef488648909ebab26e8413c0af45f953d) | 0.0013326 |
| 11 | `racha.emitir` | fiacao | [77fb0ec078a3…](https://stellar.expert/explorer/testnet/tx/77fb0ec078a38aeaa113e9ac20dcf8f9a596657871fde38b528d6aeb662bbe16) | 0.1556725 |
| 12 | `racha.pagar` | confeccao | [ae8448c8a941…](https://stellar.expert/explorer/testnet/tx/ae8448c8a941e8e4429ab914e9559818a9aa479ae165735e7f52b92ffc4869ff) | 0.0009825 |
| 13 | `racha.cancelar` | fiacao | [3f739e687616…](https://stellar.expert/explorer/testnet/tx/3f739e68761633309f51f6f29cf4905db2872e4bf13ecdc57b5f292dce0de1f5) | 0.0017996 |
| 14 | `racha.emitir` | fiacao | [7c7244795ac7…](https://stellar.expert/explorer/testnet/tx/7c7244795ac75ceaed10f3886d31ad61c1866c48ea4b0602b9083750cc0f51b4) | 0.1556725 |
| 15 | `racha.pagar` | confeccao | [608b8d4546a6…](https://stellar.expert/explorer/testnet/tx/608b8d4546a6f114295eba805e85b4cd48baf2a69992a15d04a4150dd47a0486) | 0.0009826 |
| 16 | `racha.liquidar` | psp | [5b07e0ca99c2…](https://stellar.expert/explorer/testnet/tx/5b07e0ca99c20c5381280b418aa0a90f105fa20c02e44140ee2ac141555ec088) | 0.0025903 |
| 17 | `racha.emitir` | atacado | [a78a0704cf69…](https://stellar.expert/explorer/testnet/tx/a78a0704cf6931ca675241f12d21784c934df6951cd680648fc24ed254ccab3b) | 0.1556725 |
| 18 | `racha.pagar` | loja | [9aa99f7bb0d0…](https://stellar.expert/explorer/testnet/tx/9aa99f7bb0d0d9769f86ed88704a132d2dacd3d636a4e854c6a49509a1bcfbf0) | 0.0009826 |
| 19 | `racha.liquidar` | psp | [1702359b99fe…](https://stellar.expert/explorer/testnet/tx/1702359b99fea3f43e98cc3ef3d9b697b1e24ab778362cd842aa313da11846b9) | 0.0025903 |
| 20 | `racha.emitir` | fiacao | [9110ea822c13…](https://stellar.expert/explorer/testnet/tx/9110ea822c13d43eab34d19a9aa81af00af45ffd3baba745a9f35e57cbb408c1) | 0.1556725 |
| 21 | `racha.emitir` | fiacao | [b813f8fb0834…](https://stellar.expert/explorer/testnet/tx/b813f8fb08345530a3da20f0d5ff9b535930330b3a0b48431a9d91ec3052e462) | 0.1556725 |
| 22 | `racha.cancelar` | fiacao | [a0a5c9794cd9…](https://stellar.expert/explorer/testnet/tx/a0a5c9794cd992bc7ac9c709d793769393924920879cb00ae8857e3ae1472843) | 0.0013326 |
| 23 | `racha.cancelar` | fiacao | [fde10e59ac67…](https://stellar.expert/explorer/testnet/tx/fde10e59ac67a5f55d131e894eb299ee710218a0d1d04e6c4a455cab1e5f7e82) | 0.0013326 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, a demonstração rodou de novo no mesmo grafo, voltando as regras a 2026 antes de virar outra vez ([registro](evidencias/demo/demo-de-novo.log)), e o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

Esta é a execução que aparece no vídeo. As transações do grafo anterior (o da primeira versão do vídeo) estão em [`evidencias/grafo-anterior/DEMO_TXS.md`](evidencias/grafo-anterior/DEMO_TXS.md).
