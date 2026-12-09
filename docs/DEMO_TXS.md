# Transações da demonstração

As transações de [`scripts/demo.sh`](../scripts/demo.sh) no grafo do README, na ordem em que foram enviadas ([registro completo](evidencias/demo/demo.log), rodado no bash 3.2.57). A taxa é a cobrada de verdade (`fee_charged`), lida do Horizon.

A transação 9 é o pagamento que **falhou na rede** (passo 3a): a loja assinou, o emissor a suspendeu no TREAL antes do envio, e o contrato recusou (`PagamentoRecusado`); ela fica registrada como falha, com a taxa cobrada, e a cobrança não mudou. A outra recusa da demonstração (a liquidação antes da autorização do fornecedor, passo 3c) não aparece aqui: a simulação já devolve o erro do contrato e nada é enviado.

As transações 11 a 16 são o passo 3b: a nota paga em parte e cancelada (com a devolução) e a mesma nota cobrada de novo, paga e liquidada.

| # | Operação | Conta | Transação | Taxa (XLM) |
|---|---|---|---|---|
| 1 | `racha.emitir` | fiacao | [beddc7543271…](https://stellar.expert/explorer/testnet/tx/beddc75432715c3ae2ec359e5ce6a0db690933adfed67199326b66c4362f0620) | 0.1547080 |
| 2 | `racha.pagar` | confeccao | [f4131d098a3f…](https://stellar.expert/explorer/testnet/tx/f4131d098a3f1f08276d6faa5ae595a648228e4484eeb14bbed5696a923ac6af) | 0.0009828 |
| 3 | `racha.pagar` | confeccao | [ccfb4d028b60…](https://stellar.expert/explorer/testnet/tx/ccfb4d028b60ce6be280566e98062a438bb1e0156c2b52ded69dbe4da6f78e75) | 0.0009829 |
| 4 | `racha.liquidar` | psp | [f79b8a87e4fc…](https://stellar.expert/explorer/testnet/tx/f79b8a87e4fc900a5011c4a6313b56f0bc0f6f6d2b3924ca8f79680ce598860f) | 0.0413029 |
| 5 | `racha.emitir` | confeccao | [6516477f64d1…](https://stellar.expert/explorer/testnet/tx/6516477f64d163d82dc40455ccdcd326166f2daa1a406778a840664a619be0d3) | 0.1547080 |
| 6 | `racha.pagar` | loja | [ad28797dc2fa…](https://stellar.expert/explorer/testnet/tx/ad28797dc2fa0c476a97401c8eae80e1b4ee73a7b738e68a12c33b6bff6a8e86) | 0.0009829 |
| 7 | `racha.liquidar` | psp | [39f2ecfd1308…](https://stellar.expert/explorer/testnet/tx/39f2ecfd13084406222de0ca536f586054da5998845ed249ca85621622cd044a) | 0.0414864 |
| 8 | `racha.emitir` | fiacao | [e36653d04621…](https://stellar.expert/explorer/testnet/tx/e36653d0462107190453a6d712c784012b0f9d4c254947522936350829ebb134) | 0.1547080 |
| 9 | `racha.pagar (falhou na rede)` | loja | [197bf01f4448…](https://stellar.expert/explorer/testnet/tx/197bf01f444808df12e58424c5187352de8c764fa0dee46df6f1f9ef0179b9d3) | 0.0008784 |
| 10 | `racha.cancelar` | fiacao | [aa1cb54ea7b4…](https://stellar.expert/explorer/testnet/tx/aa1cb54ea7b41d27dd9731d1cb58719bc443aba3f0b7c8245d182ef42060b4ae) | 0.0013288 |
| 11 | `racha.emitir` | fiacao | [21ab1763c385…](https://stellar.expert/explorer/testnet/tx/21ab1763c3853357f0590aca4fff5f4f5eeb08ab867d146369126071815e24c9) | 0.1548433 |
| 12 | `racha.pagar` | confeccao | [ed1ca52b1404…](https://stellar.expert/explorer/testnet/tx/ed1ca52b1404f2f286cf4be452f1724795111c51b2121d01b1856ecef784c84e) | 0.0009828 |
| 13 | `racha.cancelar` | fiacao | [7cd81a8c8383…](https://stellar.expert/explorer/testnet/tx/7cd81a8c838394398f5e5f5442b7dc6924c3304648aba5f9b834f61a9939fce8) | 0.0017959 |
| 14 | `racha.emitir` | fiacao | [c2d4188c6669…](https://stellar.expert/explorer/testnet/tx/c2d4188c666985e8eb3b22119eb5e55855fe475948c276f7bb8d47c9429549ac) | 0.1548433 |
| 15 | `racha.pagar` | confeccao | [6d93a3ea4dee…](https://stellar.expert/explorer/testnet/tx/6d93a3ea4deea21b602c14978d0ca3e91afbfe59062ea4da0da1c7855508daac) | 0.0009829 |
| 16 | `racha.liquidar` | psp | [9472d29bbe09…](https://stellar.expert/explorer/testnet/tx/9472d29bbe09ff9d5ec6c4bd38840083dd7f74d93320a2da5aa13e0ac41c6cbb) | 0.0025872 |
| 17 | `racha.emitir` | atacado | [9a4349c533fd…](https://stellar.expert/explorer/testnet/tx/9a4349c533fda3cdb31df51d6f50a6e6a47b7447d368fa40a96c94d1168b055c) | 0.1548433 |
| 18 | `racha.pagar` | loja | [cce8e08c3b06…](https://stellar.expert/explorer/testnet/tx/cce8e08c3b0668c6875ce351222852d0086c23add62fa3455c986be21dbf8280) | 0.0009829 |
| 19 | `racha.liquidar` | psp | [9412da3019c3…](https://stellar.expert/explorer/testnet/tx/9412da3019c35bf54bb3bbdfc84afc45cf77a7e1b53fe5b53ee69698555fcc29) | 0.0025872 |
| 20 | `racha.emitir` | fiacao | [2cb4d730ec2a…](https://stellar.expert/explorer/testnet/tx/2cb4d730ec2a9c8303cc87835ecbbf61fc82997184789a41b6eb008d8311d76b) | 0.1548433 |
| 21 | `racha.emitir` | fiacao | [1c25330134e6…](https://stellar.expert/explorer/testnet/tx/1c25330134e62c7fcc3e7b71ee109de1dd34c708b126d9f11b93e225470ede49) | 0.1548433 |
| 22 | `racha.cancelar` | fiacao | [bec0eec8757b…](https://stellar.expert/explorer/testnet/tx/bec0eec8757b0b51a457aca084a89a242893acdb0c6cae9d324df5c8a6a26724) | 0.0013288 |
| 23 | `racha.cancelar` | fiacao | [9dba40f451e5…](https://stellar.expert/explorer/testnet/tx/9dba40f451e5941b1d8b128523a5dd0346a26f3d368357592ebd8eb2c0c67f05) | 0.0013288 |

Antes da demonstração: [implantação, ligação e autorização do roteador](evidencias/grafo/implantar.log). Durante, a virada para 2027 (`ctg upgrade regras`) foi assinada pelo fisco; as taxas dela estão em [`CUSTOS.md`](CUSTOS.md). Depois, a demonstração rodou de novo no mesmo grafo, voltando as regras a 2026 antes de virar outra vez ([registro](evidencias/demo/demo-de-novo.log)), e o `implantar.sh` rodou de novo sobre o grafo e não reimplantou nada ([registro](evidencias/grafo/implantar-depois-da-demo.log)).

As transações do grafo anterior, o que aparece no vídeo, estão em [`evidencias/grafo-do-video/DEMO_TXS.md`](evidencias/grafo-do-video/DEMO_TXS.md).
