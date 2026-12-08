# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log)). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [8b4f85bb35e0…](https://stellar.expert/explorer/testnet/tx/8b4f85bb35e0c10ca842ba12b8d241072479c90d789d8a5e0de6e477617a9b16) | 0.1591061 |
| 2 | `racha.pagar` | confeccao | [fc8e3b1a3808…](https://stellar.expert/explorer/testnet/tx/fc8e3b1a380811d5115cf43adba754dd3e4df72efa171689bdd8c7d4e4d34d88) | 0.0009111 |
| 3 | `racha.pagar` | confeccao | [e60012f90771…](https://stellar.expert/explorer/testnet/tx/e60012f9077113e60492775cc336d314d08548ff8d07f6bd21ff9fdb2d1df111) | 0.0009112 |
| 4 | `racha.liquidar` | psp | [09e6e13a755b…](https://stellar.expert/explorer/testnet/tx/09e6e13a755b570a239f903d648549141a0c71499259cb4b8de930556b2279d0) | 0.0423942 |
| 5 | `racha.emitir` | confeccao | [3b433c64978e…](https://stellar.expert/explorer/testnet/tx/3b433c64978edee751e0beaed86e2f34cbfdfdbb216e86626bf1927584ca253c) | 0.1591061 |
| 6 | `racha.pagar` | loja | [5ab2adbc644d…](https://stellar.expert/explorer/testnet/tx/5ab2adbc644df70c6585cef14ebc2d76915f3c58ea3663c300a0648ec7f652cb) | 0.0009112 |
| 7 | `racha.liquidar` | psp | [01510235f616…](https://stellar.expert/explorer/testnet/tx/01510235f616646ec5aa55a3c6dac02ca5de067f1b29ed655c771a8c50421f83) | 0.0425777 |
| 8 | `racha.emitir` | fiacao | [3ae187d5523b…](https://stellar.expert/explorer/testnet/tx/3ae187d5523b4cbd172b250841d623c10a67d195dbafb729a7dd34ecd562f316) | 0.1591061 |
| 9 | `racha.pagar (falhou na rede)` | loja | [781727fa6a13…](https://stellar.expert/explorer/testnet/tx/781727fa6a13e5a9286b4991e98156da03401f850a1df34d1a28673fb3b22ff3) | 0.0008067 |
| 10 | `racha.cancelar` | fiacao | [55f6f22467c5…](https://stellar.expert/explorer/testnet/tx/55f6f22467c50978847951deac7f25def69867e39b7d85e60e7593a31ee9142b) | 0.0011902 |
| 11 | `racha.emitir` | fiacao | [470ac243ca60…](https://stellar.expert/explorer/testnet/tx/470ac243ca601dcea3d93b26f9efc81b9a187ee993c3dae90d851085ee082b87) | 0.1591061 |
| 12 | `racha.pagar` | confeccao | [b9c31861f277…](https://stellar.expert/explorer/testnet/tx/b9c31861f277d1971ebaed1ace01b406dbc94d9d9eb24bd7170ce65472c64d69) | 0.0009111 |
| 13 | `racha.cancelar` | fiacao | [fc935ff8b92b…](https://stellar.expert/explorer/testnet/tx/fc935ff8b92ba9f1182d1161adacb42640b4bb3595715a47f8ccee8ec1e22458) | 0.0016571 |
| 14 | `racha.emitir` | atacado | [25a5c557ed42…](https://stellar.expert/explorer/testnet/tx/25a5c557ed42e28a11cd96e93ed083372e2b4f185d940a66703245ba514e3cbf) | 0.1591061 |
| 15 | `racha.pagar` | loja | [a29c19b5c0a8…](https://stellar.expert/explorer/testnet/tx/a29c19b5c0a8e0b16c1a0f456888a1434696d64b5184e23890f76fd535f6ef45) | 0.0009112 |
| 16 | `racha.liquidar` | psp | [f7066d55eb34…](https://stellar.expert/explorer/testnet/tx/f7066d55eb347796ff4ce8cb6c0c87e6311af68b28e18a0f1c31dcb0f2f2e765) | 0.0025728 |
| 17 | `racha.emitir` | fiacao | [10d8ef807eff…](https://stellar.expert/explorer/testnet/tx/10d8ef807eff0817997e7cc6370bf60a283c2beaef6afa701a85e7f45906fa98) | 0.1591061 |
| 18 | `racha.emitir` | fiacao | [6bbdc6108d2a…](https://stellar.expert/explorer/testnet/tx/6bbdc6108d2a18cb2760cd91b518ce4032f698c7abc1c805bb137d758c18581a) | 0.1591061 |
| 19 | `racha.cancelar` | fiacao | [846716a8522b…](https://stellar.expert/explorer/testnet/tx/846716a8522b864e5cb5f792db1386d4076e1dbb71fdb78d9e157170dd0ff09b) | 0.0011902 |
| 20 | `racha.cancelar` | fiacao | [4cea1b48ab49…](https://stellar.expert/explorer/testnet/tx/4cea1b48ab49dcf50f29236fc2630ea4a0481a5cdfd20a8743d1f46c840dbedc) | 0.0011902 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md).
