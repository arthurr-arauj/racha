# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. As outras recusas da demonstração (a mesma nota cobrada de novo com outro valor, `NotaDiferente`, no passo 3b, e a liquidação antes da autorização do fornecedor, no passo 3c) não aparecem aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [32be66e8b1c2…](https://stellar.expert/explorer/testnet/tx/32be66e8b1c23413c5ef76b379883fc47a84dcd3f7e072836bb4ef267625a067) | 0.1869868 |
| 2 | `racha.pagar` | confeccao | [c4a55d084af0…](https://stellar.expert/explorer/testnet/tx/c4a55d084af0caa5c6602369417538926bd6900499fe604cff3d27c38b0cb0dc) | 0.0009813 |
| 3 | `racha.pagar` | confeccao | [9909b305520d…](https://stellar.expert/explorer/testnet/tx/9909b305520dac1a5c825b2aa13339ef1ac37928447e24fc0187e3284ca55838) | 0.0009813 |
| 4 | `racha.liquidar` | psp | [fb5231c9425c…](https://stellar.expert/explorer/testnet/tx/fb5231c9425c5552dbdddf01cb71d50425b469743eaec784f7ec4cdfb1725b52) | 0.0435935 |
| 5 | `racha.emitir` | confeccao | [8aa0418a293e…](https://stellar.expert/explorer/testnet/tx/8aa0418a293eefb4ada436d7acdd71271316762e08f647f626eb27d3ab3209a5) | 0.1869868 |
| 6 | `racha.pagar` | loja | [66a81d59b88f…](https://stellar.expert/explorer/testnet/tx/66a81d59b88feb0534d92079f3aa9b23c235c698e3e62a0e456349098140d014) | 0.0009813 |
| 7 | `racha.liquidar` | psp | [8a412982efbc…](https://stellar.expert/explorer/testnet/tx/8a412982efbc760ada890c00f8d9c94a5f474e4e09e690829592338304dd19d6) | 0.0437771 |
| 8 | `racha.emitir` | fiacao | [ba23e2518af9…](https://stellar.expert/explorer/testnet/tx/ba23e2518af9df2fddb08387430df6d7a1f0793ceaa77c7896d3e1624e561fa8) | 0.1869868 |
| 9 | `racha.pagar (falhou na rede)` | loja | [97e42d99a0ce…](https://stellar.expert/explorer/testnet/tx/97e42d99a0ce58f1bf2a6b92e2819d3370e6f8abd9963bc77b3f3276b74925a0) | 0.0008768 |
| 10 | `racha.cancelar` | fiacao | [b5e48616b3e0…](https://stellar.expert/explorer/testnet/tx/b5e48616b3e09d035d074ff4ef9725b55482518bedafd50f1c2517b8299a10c1) | 0.0013860 |
| 11 | `racha.emitir` | fiacao | [e2b429f8354f…](https://stellar.expert/explorer/testnet/tx/e2b429f8354fb81414e27bb68edc961301414e219ba59eda6dc9e76e0867ec63) | 0.1869868 |
| 12 | `racha.pagar` | confeccao | [891405197261…](https://stellar.expert/explorer/testnet/tx/891405197261c3257db54467b2d2c416f3e5070bdb8eea798563ff5ae434b007) | 0.0009813 |
| 13 | `racha.cancelar` | fiacao | [f96323172d40…](https://stellar.expert/explorer/testnet/tx/f96323172d40a80bd03eca6db433080a2faa19519d6edb8cb9d2dda9b98e66c2) | 0.0018531 |
| 14 | `racha.emitir` | fiacao | [ad514a18547e…](https://stellar.expert/explorer/testnet/tx/ad514a18547e6e268d33dabc5cc56977bcbd7214cdb785f2483468ea7cf0bc3b) | 0.1244347 |
| 15 | `racha.pagar` | confeccao | [ea620a7545b8…](https://stellar.expert/explorer/testnet/tx/ea620a7545b89c462047872d53da24bdd3af09ea477fa8b32d84deae8aaf0b79) | 0.0009813 |
| 16 | `racha.liquidar` | psp | [2f35fff61274…](https://stellar.expert/explorer/testnet/tx/2f35fff61274d4cbfcd069490c522f495c551681ea1f96348c7ca4c0bb087588) | 0.0026514 |
| 17 | `racha.emitir` | atacado | [74c1c4e9ceda…](https://stellar.expert/explorer/testnet/tx/74c1c4e9cedaeabbde6242cc77111dd775cf67bfc1b0e5674fb79f8f270af0fc) | 0.1872961 |
| 18 | `racha.pagar` | loja | [c48e4abbf33a…](https://stellar.expert/explorer/testnet/tx/c48e4abbf33ab4ba46d80a197b7f90e5e6c37cefae68f74c28fddffdc1086519) | 0.0009813 |
| 19 | `racha.liquidar` | psp | [b6e006ef7f18…](https://stellar.expert/explorer/testnet/tx/b6e006ef7f18f3f28ee19d0d3219c1190d2de2ca2088735dc187955b3b8564f5) | 0.0026514 |
| 20 | `racha.emitir` | fiacao | [05fa2ea810eb…](https://stellar.expert/explorer/testnet/tx/05fa2ea810eb20ac58f66ddc5eab42b404b1b5113faf4b991e11584e5aba3f9c) | 0.1874702 |
| 21 | `racha.cancelar` | fiacao | [49e2c0aecbd7…](https://stellar.expert/explorer/testnet/tx/49e2c0aecbd7280dea2e5655dd1f1cf85b1400843e58a2381183654c2c25665b) | 0.0013873 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, a demonstração rodou de novo no mesmo grafo, voltando as regras a 2026 antes de virar outra vez ([registro](evidencias/demo/demo-de-novo.log)), e o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

Esta é a execução que aparece no vídeo. As transações do grafo anterior (o da primeira versão do vídeo) estão em [`evidencias/grafo-anterior/DEMO_TXS.md`](evidencias/grafo-anterior/DEMO_TXS.md).
