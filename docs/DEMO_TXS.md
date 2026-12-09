# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [0d694267587e…](https://stellar.expert/explorer/testnet/tx/0d694267587e46ab111c59fb6f0c665b60707a29aa5e66aaf21b6c6ef00e44f9) | 0.1516208 |
| 2 | `racha.pagar` | confeccao | [e2252a7df3f8…](https://stellar.expert/explorer/testnet/tx/e2252a7df3f81fe4dcf9c52d9e399dc823fc45bd45f1c280ba147cbc01f2cd34) | 0.0009809 |
| 3 | `racha.pagar` | confeccao | [2e348efe7ae5…](https://stellar.expert/explorer/testnet/tx/2e348efe7ae5bb9adbdae013b6aec189fd0f9bd2e6d69acac162f2921b3d4c92) | 0.0009810 |
| 4 | `racha.liquidar` | psp | [72c59af04b9a…](https://stellar.expert/explorer/testnet/tx/72c59af04b9ae24a364a938085d0b05f698e7364a35665082adcd40816d11f81) | 0.0414783 |
| 5 | `racha.emitir` | confeccao | [6424996252e5…](https://stellar.expert/explorer/testnet/tx/6424996252e5c3e834cff5fcae27f78cd1d33132469a25e6f75bff4ef547fde0) | 0.1516208 |
| 6 | `racha.pagar` | loja | [01c545d329cc…](https://stellar.expert/explorer/testnet/tx/01c545d329cc7a45062bc9ae77522254b353342f8ec09d2bec6ff756b09450f1) | 0.0009810 |
| 7 | `racha.liquidar` | psp | [273432753855…](https://stellar.expert/explorer/testnet/tx/2734327538557df564f28eb833b89d6cad616bc93e58ce29e2101fcaf3cec02a) | 0.0416619 |
| 8 | `racha.emitir` | fiacao | [f894cecf9916…](https://stellar.expert/explorer/testnet/tx/f894cecf9916b0317bb5348c61a7e24e9786a0e91ead204c716824a68e27b85d) | 0.1516208 |
| 9 | `racha.pagar (falhou na rede)` | loja | [cb400201440c…](https://stellar.expert/explorer/testnet/tx/cb400201440cca2ec1df3dac78faa2bad949f1813cb57906efdb23f8223e1fe6) | 0.0008765 |
| 10 | `racha.cancelar` | fiacao | [9cec6f5605bc…](https://stellar.expert/explorer/testnet/tx/9cec6f5605bc7de99f8c2637b74f7440b72b33cdc8fa34e683210b4459bbab03) | 0.0013292 |
| 11 | `racha.emitir` | fiacao | [8e04c303d9aa…](https://stellar.expert/explorer/testnet/tx/8e04c303d9aac640bbb85e15f36e1e315001eb95ad8c67390407fba353c144b9) | 0.1516208 |
| 12 | `racha.pagar` | confeccao | [b091fac529e7…](https://stellar.expert/explorer/testnet/tx/b091fac529e7b4bfdedda60abe6ada3fb89fdf5d94b9ce875af709ca50b6ff4c) | 0.0009809 |
| 13 | `racha.cancelar` | fiacao | [acf53cba7e9f…](https://stellar.expert/explorer/testnet/tx/acf53cba7e9f6d3a776633824601c2262944eecae41f0e246abe7fa765f141ed) | 0.0017963 |
| 14 | `racha.emitir` | fiacao | [1256ec8d8140…](https://stellar.expert/explorer/testnet/tx/1256ec8d81401b7b5389caf06e3409c713bcf77dba8621434906f0983ef4aa50) | 0.1516208 |
| 15 | `racha.pagar` | confeccao | [e8123d76412c…](https://stellar.expert/explorer/testnet/tx/e8123d76412c9af4b4c3746bb7e4658ce94fe363a989acb385544538f32e214b) | 0.0009810 |
| 16 | `racha.liquidar` | psp | [2d237114f627…](https://stellar.expert/explorer/testnet/tx/2d237114f627c267a83a08e4d56bec9217a67710b0f89effba69625e135270ea) | 0.0026088 |
| 17 | `racha.emitir` | atacado | [f20e3942d4d6…](https://stellar.expert/explorer/testnet/tx/f20e3942d4d6463892b8b5ee889067091baea2bcacfb3923d152148fea082cbc) | 0.1516208 |
| 18 | `racha.pagar` | loja | [9c27c5414382…](https://stellar.expert/explorer/testnet/tx/9c27c5414382550ef1f7fcea8d3e50f74b1fd7c2b85f9fd1ad3008fd1c117061) | 0.0009810 |
| 19 | `racha.liquidar` | psp | [f401e978a4ab…](https://stellar.expert/explorer/testnet/tx/f401e978a4abff09a7d1080c0c31a94cec239ef145e1467f54c2d1baa8e07ccb) | 0.0026088 |
| 20 | `racha.emitir` | fiacao | [10b90f7695e4…](https://stellar.expert/explorer/testnet/tx/10b90f7695e42908859de16e21afecc1ea43c589757253e7e39395cc982ebc34) | 0.1517107 |
| 21 | `racha.cancelar` | fiacao | [eb7c1b2a1fb9…](https://stellar.expert/explorer/testnet/tx/eb7c1b2a1fb92b266b6452d4cab6257e5be5341f7d6b1309b57b3758241b9ff9) | 0.0013292 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, a demonstração rodou de novo no mesmo grafo, voltando as regras a 2026 antes de virar outra vez ([registro](evidencias/demo/demo-de-novo.log)), e o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

Esta é a execução que aparece no vídeo. As transações do grafo anterior (o da primeira versão do vídeo) estão em [`evidencias/grafo-anterior/DEMO_TXS.md`](evidencias/grafo-anterior/DEMO_TXS.md).
