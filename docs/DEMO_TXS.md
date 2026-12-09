# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [f372c0c21898…](https://stellar.expert/explorer/testnet/tx/f372c0c218984b668f6076d1e16eaf45d86e2048135090c39aea7f5c2fcbfe59) | 0.1540990 |
| 2 | `racha.pagar` | confeccao | [eecc6762e247…](https://stellar.expert/explorer/testnet/tx/eecc6762e247d74107ebd10162f1636d33b21d84da9e7edb87f72c6a0c8ea0f8) | 0.0009458 |
| 3 | `racha.pagar` | confeccao | [b6d0948fc18b…](https://stellar.expert/explorer/testnet/tx/b6d0948fc18baf147ee3658f456964f5677df958d2228be40c202c18c0ed7101) | 0.0009459 |
| 4 | `racha.liquidar` | psp | [0f40abbb6fb1…](https://stellar.expert/explorer/testnet/tx/0f40abbb6fb1ea616c2b853b2ef3df22a92a98bfebd2d02669a13b15fe75319d) | 0.0411469 |
| 5 | `racha.emitir` | confeccao | [7928f843d770…](https://stellar.expert/explorer/testnet/tx/7928f843d770b3d4b62e68e8ef3d321e2e13da20ccc41486e487024f4c82c8f2) | 0.1540990 |
| 6 | `racha.pagar` | loja | [137af03f4b8b…](https://stellar.expert/explorer/testnet/tx/137af03f4b8bd5363329c7fa8ea8cae03efb25380624c980053a05dcece1c845) | 0.0009459 |
| 7 | `racha.liquidar` | psp | [c8865768ff32…](https://stellar.expert/explorer/testnet/tx/c8865768ff32e9cb747deff24a0b6f2ce62bc7e272d43827b7cb09017337d440) | 0.0413304 |
| 8 | `racha.emitir` | fiacao | [7f8fa8ca98d2…](https://stellar.expert/explorer/testnet/tx/7f8fa8ca98d2d0da50f2e18c373cbf55a89d3867c3224cd25bbc35b13ed62156) | 0.1540990 |
| 9 | `racha.pagar (falhou na rede)` | loja | [fc1f84e92895…](https://stellar.expert/explorer/testnet/tx/fc1f84e92895751c78d241872e520598a5d52986beec55c745cfa0805390627c) | 0.0008414 |
| 10 | `racha.cancelar` | fiacao | [dfe28cf24a55…](https://stellar.expert/explorer/testnet/tx/dfe28cf24a55c029f8b019a493c33489d87290e03efdb02fb597b4d449560e5c) | 0.0013251 |
| 11 | `racha.emitir` | fiacao | [3b62cf9080a4…](https://stellar.expert/explorer/testnet/tx/3b62cf9080a47af2c426ab67ad34fe74fd6c17bbea2c0ecfb6c093bf807922b2) | 0.1540990 |
| 12 | `racha.pagar` | confeccao | [22b504355ceb…](https://stellar.expert/explorer/testnet/tx/22b504355cebd62c6556d4b986f33bee2cd4d568d66a52aa843136b71086a545) | 0.0009458 |
| 13 | `racha.cancelar` | fiacao | [20b5ca8a4b90…](https://stellar.expert/explorer/testnet/tx/20b5ca8a4b903de46207b2b9186edeed017047cc494c2af45025049950e04530) | 0.0017922 |
| 14 | `racha.emitir` | fiacao | [236bc2bc4d0e…](https://stellar.expert/explorer/testnet/tx/236bc2bc4d0e2ff4ac9cfaa8f5b658d22c5aca574cc1ad2cd6c53b86329ce294) | 0.1540990 |
| 15 | `racha.pagar` | confeccao | [e992ff943d80…](https://stellar.expert/explorer/testnet/tx/e992ff943d800643f813e171f2a5e03a9900158cc50183150698e6dea2de2497) | 0.0009459 |
| 16 | `racha.liquidar` | psp | [64b11d5c3ea8…](https://stellar.expert/explorer/testnet/tx/64b11d5c3ea8b3430663aa8b8764f0a7b182bbd9991c130225ad429561ae59a1) | 0.0025834 |
| 17 | `racha.emitir` | atacado | [e290309b15be…](https://stellar.expert/explorer/testnet/tx/e290309b15be52c651f2ab998ded0adb67c6bcee133afe5e4ff4dc6f7780f822) | 0.1540990 |
| 18 | `racha.pagar` | loja | [87b51fac1942…](https://stellar.expert/explorer/testnet/tx/87b51fac1942285cdf2683613fac5302323b90e15c597ca247bc9be5605414ae) | 0.0009459 |
| 19 | `racha.liquidar` | psp | [a3234cc1ebd8…](https://stellar.expert/explorer/testnet/tx/a3234cc1ebd8c90b45b757197e1002800b03e860fd99b298297bf1d23fc740e7) | 0.0025834 |
| 20 | `racha.emitir` | fiacao | [d6dd6ea84ede…](https://stellar.expert/explorer/testnet/tx/d6dd6ea84ede82f568aa7751d1de8596f925a7c685ee808d7ce0fc85f58498ad) | 0.1540990 |
| 21 | `racha.emitir` | fiacao | [ed675301db56…](https://stellar.expert/explorer/testnet/tx/ed675301db564de48d9b61677a1f0a67a217acb7d77c33482e1787dbabc152c0) | 0.1540990 |
| 22 | `racha.cancelar` | fiacao | [172c72c7dd8c…](https://stellar.expert/explorer/testnet/tx/172c72c7dd8c8b1ed472a6d404446fc8ac65cc52b547386b693b86d7d83965b1) | 0.0013251 |
| 23 | `racha.cancelar` | fiacao | [b731f7ce17d2…](https://stellar.expert/explorer/testnet/tx/b731f7ce17d26556691b9ba0feb18f1ea580479d55293142e3a962c7497331fe) | 0.0013251 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

As transações do grafo anterior, o que aparece no vídeo, estão em [`evidencias/grafo-do-video/DEMO_TXS.md`](evidencias/grafo-do-video/DEMO_TXS.md).
