# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [b3163d94a68a…](https://stellar.expert/explorer/testnet/tx/b3163d94a68a5defc9084b61bbec17b95c440c08f659e8952750bfffb12f264a) | 0.1537606 |
| 2 | `racha.pagar` | confeccao | [b38d9aa8f659…](https://stellar.expert/explorer/testnet/tx/b38d9aa8f659918408e1f703d401b92cd945bc8109412a090882ebc38e195d4c) | 0.0009458 |
| 3 | `racha.pagar` | confeccao | [d5301dfef676…](https://stellar.expert/explorer/testnet/tx/d5301dfef676050f5d8cf7f8b65172c1534417c1923bd2c3bc39b1553059d40b) | 0.0009459 |
| 4 | `racha.liquidar` | psp | [9026dddaf046…](https://stellar.expert/explorer/testnet/tx/9026dddaf0464a25dd0e79c07f365e1261fa979e3f500d66658a824e697cb1a3) | 0.0410601 |
| 5 | `racha.emitir` | confeccao | [46f1d6820ef9…](https://stellar.expert/explorer/testnet/tx/46f1d6820ef9883ba327b6c2c0183d18dd6960c0f0a197dd3df471d1651f60e7) | 0.1537606 |
| 6 | `racha.pagar` | loja | [41dbcdd151bd…](https://stellar.expert/explorer/testnet/tx/41dbcdd151bd233b682c52e96284d97a58e2e432754485217407775bdf20e3b2) | 0.0009459 |
| 7 | `racha.liquidar` | psp | [d2f6e0699495…](https://stellar.expert/explorer/testnet/tx/d2f6e0699495c897aa2113d61467c02800d734ddf53754dddb2e4896c26df2cb) | 0.0412437 |
| 8 | `racha.emitir` | fiacao | [0bb530102176…](https://stellar.expert/explorer/testnet/tx/0bb53010217658e2cd5565b4019c7d48f6d8f98cccc2415abe5ce0534632996a) | 0.1537606 |
| 9 | `racha.pagar (falhou na rede)` | loja | [13a255f662a0…](https://stellar.expert/explorer/testnet/tx/13a255f662a0a85b1dc5ec7c193524c2fea169cd24a4aa8d42a598ec9b004345) | 0.0008414 |
| 10 | `racha.cancelar` | fiacao | [326ae0adc3ea…](https://stellar.expert/explorer/testnet/tx/326ae0adc3ea5dc05b9683671f8be2d865ba553716822ebf18a7e996bafa66b2) | 0.0013234 |
| 11 | `racha.emitir` | fiacao | [fcb88619c941…](https://stellar.expert/explorer/testnet/tx/fcb88619c941a4c19e33c460f62959c00604ffc9edc701b4a09462dfa32590dd) | 0.1537606 |
| 12 | `racha.pagar` | confeccao | [601383296c7f…](https://stellar.expert/explorer/testnet/tx/601383296c7f34f76add466ecb8ee4f3e62516249fa766efb115e05f3ae13e32) | 0.0009458 |
| 13 | `racha.cancelar` | fiacao | [21b660823052…](https://stellar.expert/explorer/testnet/tx/21b6608230526d382d6ab3dce1862d5771ba66ca90a6e1b662d866abd8337c51) | 0.0017905 |
| 14 | `racha.emitir` | fiacao | [4bcc6bfdec80…](https://stellar.expert/explorer/testnet/tx/4bcc6bfdec805cddad2fbfc4e771669c6780692a289616a9404d895f06742c74) | 0.1537606 |
| 15 | `racha.pagar` | confeccao | [c35881f95e70…](https://stellar.expert/explorer/testnet/tx/c35881f95e70d3e8436c0f520b090c305ac18b46d0466cf5b73769591fa127e8) | 0.0009459 |
| 16 | `racha.liquidar` | psp | [c4ead3547772…](https://stellar.expert/explorer/testnet/tx/c4ead35477726ba88dcde1724d45bdb6a61d8080bb66a5fecdcac5fc38d9720b) | 0.0025817 |
| 17 | `racha.emitir` | atacado | [6142b2cb7617…](https://stellar.expert/explorer/testnet/tx/6142b2cb761755fa888947399be26f9254c6977bbabbcabd140b9b2565004074) | 0.1537606 |
| 18 | `racha.pagar` | loja | [af06f0f55925…](https://stellar.expert/explorer/testnet/tx/af06f0f55925bf06a38904d04083d65fd1f26c473ac264aa490d8c2ef480b607) | 0.0009459 |
| 19 | `racha.liquidar` | psp | [8f28da21e490…](https://stellar.expert/explorer/testnet/tx/8f28da21e4906cd4a502fd74062c203ecfb249a67691088dc0e845e0969b43ab) | 0.0025817 |
| 20 | `racha.emitir` | fiacao | [2070c3cc3424…](https://stellar.expert/explorer/testnet/tx/2070c3cc3424d8fcc3fd844ea14ab3904841efd1573c8b662f63745d55d137ce) | 0.1537606 |
| 21 | `racha.emitir` | fiacao | [26564ad87a7a…](https://stellar.expert/explorer/testnet/tx/26564ad87a7a96f9addc6dcf771af7afbccd3b3b4173fd7eb30be8d1f3f96511) | 0.1537606 |
| 22 | `racha.cancelar` | fiacao | [caac23f36906…](https://stellar.expert/explorer/testnet/tx/caac23f36906ace24e926a80cb4d5c73f4db6826a2b361d7911a5ce39b887102) | 0.0013234 |
| 23 | `racha.cancelar` | fiacao | [fa86e8c83908…](https://stellar.expert/explorer/testnet/tx/fa86e8c83908c4c942e40d4975582e82eeee3c66a7acab65a5f467c9bb64046a) | 0.0013234 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

As transações do grafo anterior, o que aparece no vídeo, estão em [`evidencias/grafo-do-video/DEMO_TXS.md`](evidencias/grafo-do-video/DEMO_TXS.md).
