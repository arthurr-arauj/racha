# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log)). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [18ed45eb8591…](https://stellar.expert/explorer/testnet/tx/18ed45eb8591875b9ffe7ebcd442c969144736006f9c6e285c79b7d765b720a7) | 0.1577527 |
| 2 | `racha.pagar` | confeccao | [14187fd79cb4…](https://stellar.expert/explorer/testnet/tx/14187fd79cb4cf91be0b02599bdf04a7e0790552cd477f9f58c08f16339caffd) | 0.0009111 |
| 3 | `racha.pagar` | confeccao | [104d647a2c48…](https://stellar.expert/explorer/testnet/tx/104d647a2c488fbc7490abb6ba9fceb98f853f0630a5d5029a826748c79bfd58) | 0.0009112 |
| 4 | `racha.liquidar` | psp | [f631fea36972…](https://stellar.expert/explorer/testnet/tx/f631fea36972e92cb73ca589b62aa9f58cc2ce2124f23c2b87224442f45592aa) | 0.0420473 |
| 5 | `racha.emitir` | confeccao | [d00d4445de81…](https://stellar.expert/explorer/testnet/tx/d00d4445de815d2c3765518155d73eca4415afd7b7e34a0f6c9ddd82196c9e74) | 0.1577527 |
| 6 | `racha.pagar` | loja | [56f42a7aef56…](https://stellar.expert/explorer/testnet/tx/56f42a7aef5602c9d75ea17e5ab2f5851a5d22b30814877232fb5b7bf8fcf4ff) | 0.0009112 |
| 7 | `racha.liquidar` | psp | [61b0e9cb36b9…](https://stellar.expert/explorer/testnet/tx/61b0e9cb36b91b52ecce617c11ba5e5bb279b21bfb229bb122f5b425191d5541) | 0.0422309 |
| 8 | `racha.emitir` | fiacao | [6cd38a85bfde…](https://stellar.expert/explorer/testnet/tx/6cd38a85bfde6c06c59162cfba1b34c409c60e5801abb89317cc0c38ab8dc6df) | 0.1577527 |
| 9 | `racha.pagar (falhou na rede)` | loja | [b08a0b4bce41…](https://stellar.expert/explorer/testnet/tx/b08a0b4bce412bb1b63be37f07c5bd776c03b206401b31920f7b384ae97d4e1d) | 0.0008067 |
| 10 | `racha.cancelar` | fiacao | [b58aeee703b8…](https://stellar.expert/explorer/testnet/tx/b58aeee703b81bd6abe7c17f5d8da2c53996476d6d74771e04403925f9ac73b6) | 0.0011835 |
| 11 | `racha.emitir` | fiacao | [387815a922d0…](https://stellar.expert/explorer/testnet/tx/387815a922d0f37403e0ea4ef481ad613798c938fc9133db4f0fc802469dfa2b) | 0.1577527 |
| 12 | `racha.pagar` | confeccao | [777baedb9b52…](https://stellar.expert/explorer/testnet/tx/777baedb9b523d37ae2123689bd8c8b66292c2d8c7b738ec83246a83e3488a97) | 0.0009111 |
| 13 | `racha.cancelar` | fiacao | [4063492785d6…](https://stellar.expert/explorer/testnet/tx/4063492785d635e54a19e7e5c22c79ddcce567a076b19693426de0ecef3c1a10) | 0.0016504 |
| 14 | `racha.emitir` | atacado | [192215ce4d9c…](https://stellar.expert/explorer/testnet/tx/192215ce4d9cad5cf4f85a9a81adac87b7a5f40dd383c924e3f1d018c942ad8d) | 0.1577527 |
| 15 | `racha.pagar` | loja | [54f47bd113d7…](https://stellar.expert/explorer/testnet/tx/54f47bd113d710d8c044a0d87dae44cebc9fe7013017285afacd302568f554b2) | 0.0009112 |
| 16 | `racha.liquidar` | psp | [35b363637b9b…](https://stellar.expert/explorer/testnet/tx/35b363637b9b45030b4857a5e2373e9b16498ae1fe23fae5796871343f183bd3) | 0.0025659 |
| 17 | `racha.emitir` | fiacao | [a3fe4560b4e5…](https://stellar.expert/explorer/testnet/tx/a3fe4560b4e555a8f07a925d6fa2fae19d5612810daa47b74f9f1f982ebce544) | 0.1577527 |
| 18 | `racha.emitir` | fiacao | [c44e88616a3b…](https://stellar.expert/explorer/testnet/tx/c44e88616a3b4a2a5c4590dec79a26b9edd3841a8b1d974b5b24d91e0395f978) | 0.1577527 |
| 19 | `racha.cancelar` | fiacao | [f97524f6ca12…](https://stellar.expert/explorer/testnet/tx/f97524f6ca1246d158256bbcb4b74cc0a12b9a9870511449b0819344d77df351) | 0.0011835 |
| 20 | `racha.cancelar` | fiacao | [e2b295a154c1…](https://stellar.expert/explorer/testnet/tx/e2b295a154c117a8093fa2676a6fc573b7a0dbb2ed619bdc5afdc08b8260d83a) | 0.0011835 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md).
