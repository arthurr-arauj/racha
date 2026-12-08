# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log)). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon. As recusas da demonstração (pagamento sem saldo e liquidação antes da autorização do fornecedor) não aparecem aqui: a simulação já devolve o erro do contrato e nada é enviado nem cobrado.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [6ddcee7dee22…](https://stellar.expert/explorer/testnet/tx/6ddcee7dee2243849a2c92016f1708a35da6266ca8183f54a4080bbbce9d8ccc) | 0.1453464 |
| 2 | `racha.pagar` | confeccao | [2c55ade9fa75…](https://stellar.expert/explorer/testnet/tx/2c55ade9fa75e0dcff23a9eb0fbc7155fddd77c8e430354a28de3ce328651511) | 0.0009097 |
| 3 | `racha.pagar` | confeccao | [df445024b101…](https://stellar.expert/explorer/testnet/tx/df445024b10109de4fa0ab4f8757f683990a6ef0a63a6d2b1a289a1252e83d6f) | 0.0009097 |
| 4 | `racha.liquidar` | psp | [c4e49563784d…](https://stellar.expert/explorer/testnet/tx/c4e49563784d86abd16085709e8cf13c05d44d78d17963899c7db4e972afa2bc) | 0.0829331 |
| 5 | `racha.emitir` | confeccao | [fac9e1d12a5b…](https://stellar.expert/explorer/testnet/tx/fac9e1d12a5b69286573101d021a3b1e149ac620e823c78da54b51f858dee5a3) | 0.1453464 |
| 6 | `racha.pagar` | loja | [8f338016f95e…](https://stellar.expert/explorer/testnet/tx/8f338016f95ec7f992fa4135998d77e8d61dd3d750d2cc49b44b2e372ca2360b) | 0.0009097 |
| 7 | `racha.liquidar` | psp | [e65e6ded9f55…](https://stellar.expert/explorer/testnet/tx/e65e6ded9f55e5513e5b9406b582f83b426b45a09d707c4232a49d16b0e51cd1) | 0.0428878 |
| 8 | `racha.emitir` | fiacao | [2c3f05dc354f…](https://stellar.expert/explorer/testnet/tx/2c3f05dc354f91e00c8d1167319b0b53ae2150cf13e388a302d7e56652f4f1ca) | 0.1454077 |
| 9 | `racha.cancelar` | fiacao | [9703b714ef43…](https://stellar.expert/explorer/testnet/tx/9703b714ef43fb6c7dc9e0db3a957199c3b8b818fc2b7a6f4203f6734252c1a5) | 0.0011947 |
| 10 | `racha.emitir` | fiacao | [0a792eee89d6…](https://stellar.expert/explorer/testnet/tx/0a792eee89d6754621c2a6baeb6a958bd824f3783d2f10681c0c8a3f3a488005) | 0.1454077 |
| 11 | `racha.pagar` | confeccao | [80ee45441459…](https://stellar.expert/explorer/testnet/tx/80ee45441459e16c68065afd8e9881ea909bd6a2726d122e92681d9a93122561) | 0.0009097 |
| 12 | `racha.cancelar` | fiacao | [897747a4b804…](https://stellar.expert/explorer/testnet/tx/897747a4b80462d559be42d7675236104bcdc48bee0575b9f059c1777afa3074) | 0.0016616 |
| 13 | `racha.emitir` | atacado | [38772d5aa234…](https://stellar.expert/explorer/testnet/tx/38772d5aa234ba3ccfc6b6b29845c3da7b5a282f6d264bb33d992a45f0dbe711) | 0.1454077 |
| 14 | `racha.pagar` | loja | [dc611b341ce9…](https://stellar.expert/explorer/testnet/tx/dc611b341ce92200cce720c3e8762f3bb35360d20bfd9c97d94ab3ad3c06eb34) | 0.0009097 |
| 15 | `racha.liquidar` | psp | [97a284fcc0d7…](https://stellar.expert/explorer/testnet/tx/97a284fcc0d75cf0f3692f6388d0599a186092d72bf67270e46aa1fbed43d09d) | 0.0428402 |
| 16 | `racha.emitir` | fiacao | [21f906588910…](https://stellar.expert/explorer/testnet/tx/21f9065889103f5186edff188d18b670022d3068f82752c842ee8e6b24c70fd1) | 0.1454077 |
| 17 | `racha.emitir` | fiacao | [1c02d96af80b…](https://stellar.expert/explorer/testnet/tx/1c02d96af80b34e0734b258a4ff4793244ef19de3a35a5f306d6e97047c46c9e) | 0.1454077 |
| 18 | `racha.cancelar` | fiacao | [19155ecd97bc…](https://stellar.expert/explorer/testnet/tx/19155ecd97bcf533cead89137c12a3ebf4dc1f848a6af47c957e33d2edd90c3b) | 0.0011947 |
| 19 | `racha.cancelar` | fiacao | [f31d460b71f7…](https://stellar.expert/explorer/testnet/tx/f31d460b71f7bb13bf3d254dcdf234a46d22f5a6f243acec60d17b5d86c4ad4f) | 0.0011947 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md).
