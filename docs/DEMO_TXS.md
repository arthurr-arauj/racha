# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [d2a6306b2c45…](https://stellar.expert/explorer/testnet/tx/d2a6306b2c45ec9327ce50643b0ccdbb2687e56c9639991bbe67631dbc25ff6d) | 0.1536929 |
| 2 | `racha.pagar` | confeccao | [19162024ca3d…](https://stellar.expert/explorer/testnet/tx/19162024ca3dccf93ad584fce44022df1b786ce1dde2c954b2a713962a3d736c) | 0.0009458 |
| 3 | `racha.pagar` | confeccao | [308ddc8880f0…](https://stellar.expert/explorer/testnet/tx/308ddc8880f0b76c92e74d5a15b9f1c5aa4922e9970eb5ee1a345aa85f265fff) | 0.0009459 |
| 4 | `racha.liquidar` | psp | [6c3c289b8266…](https://stellar.expert/explorer/testnet/tx/6c3c289b8266e802a12f3ca22873fd9a88af780101c11273fbdd8996fc6e79d6) | 0.0410429 |
| 5 | `racha.emitir` | confeccao | [3d82a63bae52…](https://stellar.expert/explorer/testnet/tx/3d82a63bae52b4f055f6db7f9b31bf44e0c104b88bf2923bef0862dbb4e334c7) | 0.1536929 |
| 6 | `racha.pagar` | loja | [b868f72b79e3…](https://stellar.expert/explorer/testnet/tx/b868f72b79e3b920983a1d14400c1c7d5df6eea958df28ad04606af42195f7f3) | 0.0009459 |
| 7 | `racha.liquidar` | psp | [93495cfdbd17…](https://stellar.expert/explorer/testnet/tx/93495cfdbd1764b32fce69d38e26f79ea93b3c7eadcc0baa2112bdf39dd7c9df) | 0.0412166 |
| 8 | `racha.emitir` | fiacao | [3dbe41422cc6…](https://stellar.expert/explorer/testnet/tx/3dbe41422cc6ff907d66c216f5268a1468dec5a3289699e47473d95f17458fd9) | 0.1536929 |
| 9 | `racha.pagar (falhou na rede)` | loja | [964537d5eb70…](https://stellar.expert/explorer/testnet/tx/964537d5eb70d4425b44725d62ac1769dab22af5e2c1535a34bf038393e9d9d0) | 0.0008414 |
| 10 | `racha.cancelar` | fiacao | [189dd6e54d68…](https://stellar.expert/explorer/testnet/tx/189dd6e54d684bbfc4ac487ac67e4a3e5b86089fbfa726d15a46e6988068bb70) | 0.0013231 |
| 11 | `racha.emitir` | fiacao | [0e602b6d9ebe…](https://stellar.expert/explorer/testnet/tx/0e602b6d9ebe652151ba5e68eddce804d33ec5c355e30fe6a7e2226bba7a6ba7) | 0.1536929 |
| 12 | `racha.pagar` | confeccao | [8449c3b0d325…](https://stellar.expert/explorer/testnet/tx/8449c3b0d32502f4f56b3c322c748dd2622982b2de05da8b044bc141bbd33256) | 0.0009458 |
| 13 | `racha.cancelar` | fiacao | [0cf68293fee8…](https://stellar.expert/explorer/testnet/tx/0cf68293fee8d260efd3e0ae7d60eca768db8ff28f1474b649ef77aedbbf9475) | 0.0017902 |
| 14 | `racha.emitir` | fiacao | [f0692bcbf837…](https://stellar.expert/explorer/testnet/tx/f0692bcbf837955886c555d4f46fb4be420f84db892dfd95125932d27f40d82b) | 0.1536929 |
| 15 | `racha.pagar` | confeccao | [26bc332aeca6…](https://stellar.expert/explorer/testnet/tx/26bc332aeca608a14d0e049a40d82f445b0086cc31ce138d5e9360683cc4e4ce) | 0.0009459 |
| 16 | `racha.liquidar` | psp | [c9427fb95150…](https://stellar.expert/explorer/testnet/tx/c9427fb95150a65824112ce5cabd2f269288d3682323820ec384f4103fcced33) | 0.0410429 |
| 17 | `racha.emitir` | atacado | [5a710d59039a…](https://stellar.expert/explorer/testnet/tx/5a710d59039a790d7e8b404bde10bffbca6b30ccba54bdf7a0794d53f4350913) | 0.1536929 |
| 18 | `racha.pagar` | loja | [5d7613d89055…](https://stellar.expert/explorer/testnet/tx/5d7613d89055f8674d8505ec1d5d2c0618de475e94b4dae0b293a79c08f97c3e) | 0.0009459 |
| 19 | `racha.liquidar` | psp | [baab2ea6d4cb…](https://stellar.expert/explorer/testnet/tx/baab2ea6d4cbf962d8718f1ededca33c0cf4de180184cf79f52654eff0d52dac) | 0.0025814 |
| 20 | `racha.emitir` | fiacao | [20f1add86cb7…](https://stellar.expert/explorer/testnet/tx/20f1add86cb7b5e93ff62e91a27ee747344fa4bfe07579e5a91f737c1ca1addd) | 0.1536929 |
| 21 | `racha.emitir` | fiacao | [c58204c9adf0…](https://stellar.expert/explorer/testnet/tx/c58204c9adf0e181b5067cd5a248549e50ba71956375c56a115f8941b6b32926) | 0.1536929 |
| 22 | `racha.cancelar` | fiacao | [1f6751c9a115…](https://stellar.expert/explorer/testnet/tx/1f6751c9a1153d5d704438ba343c5b372cade5242e5267fc3456d48b92de94d4) | 0.0013231 |
| 23 | `racha.cancelar` | fiacao | [5cf05364d346…](https://stellar.expert/explorer/testnet/tx/5cf05364d346840e032e5d9564730d17f08297bf0e080d1493b5094fb990cf80) | 0.0013231 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

As transações do grafo anterior, o que aparece no vídeo, estão em [`evidencias/grafo-do-video/DEMO_TXS.md`](evidencias/grafo-do-video/DEMO_TXS.md).
