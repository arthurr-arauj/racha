# Métricas de uso do Caatinga

| Métrica | Valor |
|---|---|
| Template de partida | Nenhum: projeto escrito do zero, sem `ctg init` (o `caatinga.config.ts` foi escrito à mão). |
| Primeiro commit | 8/12/2026 19:25 UTC |
| Primeiro `ctg deploy` na testnet | 8/12/2026 19:38 UTC (envio do código das `regras`), 13 minutos depois do primeiro commit |
| Grafo completo, ligado e com smoke verde | 8/12/2026 19:39 UTC |
| Grafo atual (a cobrança e o evento da emissão com a data, o fuso e o vencimento da nota; a demonstração confere o código de cada recusa) | 9/12/2026 19:36 UTC, com a [demonstração](evidencias/demo/demo.log) no bash 3.2.57, e a mesma demonstração [de novo no mesmo grafo](evidencias/demo/demo-de-novo.log) |
| Implantação do zero (clone novo, contas novas, os passos do README sem apagar nada) | [verde](evidencias/implantacao-do-zero/implantacao.log), com a demonstração inteira e os custos, no commit e2ccb80 (os seguintes só mudam documentos e registros) |

## Comandos

| Usados | Onde |
|---|---|
| `ctg doctor` | começo ([`doctor-primeiro.txt`](evidencias/doctor-primeiro.txt)) e fim ([`doctor-ultimo.txt`](evidencias/doctor-ultimo.txt)); CI (`ci run`) |
| `ctg build` | `npm run build`, com a feature `v2` das regras escolhida por `RACHA_VIGENCIA` |
| `ctg deploy --no-wire --if-changed` (ou `--force` para um grafo novo) | [`scripts/implantar.sh`](../scripts/implantar.sh), assinado pelo implantador, com o código conferido antes contra o artefato ([FRICTION_LOG.md](FRICTION_LOG.md), item 12) |
| `ctg wire` | [`scripts/implantar.sh`](../scripts/implantar.sh), assinado pelo fisco |
| `ctg smoke`, `ctg status --strict` | implantação, demonstração e CI |
| `ctg invoke`, `ctg read` | toda a [demonstração](../scripts/demo.sh) (a renovação dos contratos, em [`scripts/renovar.sh`](../scripts/renovar.sh), vai pelo Stellar CLI: [FRICTION_LOG.md](FRICTION_LOG.md), item 14) |
| `ctg estimate deploy` | [`scripts/custos.sh`](../scripts/custos.sh), [`CUSTOS.md`](CUSTOS.md) |
| `ctg upgrade --expected-hash --generate` | virada das regras para 2027, assinada pelo fisco |
| `ctg generate` | a cada deploy (bindings em [`bindings/`](../bindings/)) e no upgrade; os bindings são usados pelo [painel do PSP](../scripts/painel.ts) |
| `ctg inspect` | conferência do roteador implantado contra o artefato local, a cada implantação ([`implantar.log`](evidencias/grafo/implantar.log)) |
| `ctg regression --skip-deploy` (testes, build e smoke), `ctg ci run` | [CI](../.github/workflows/ci.yml) |

| Não usados | Por quê |
|---|---|
| `ctg init` | O projeto começou do zero, com a estrutura do desenho; o `ctg deploy` exige o `caatinga.artifacts.json`, criado pelo script ([FRICTION_LOG.md](FRICTION_LOG.md), item 5). |
| `ctg rollback` | A virada de alíquota é uma atualização no lugar das regras, sem endereço novo; voltar a 2026 também é um `ctg upgrade` (a demonstração faz isso ao rodar de novo num grafo que já virou). |
| `ctg deploy --upgrade` | É o `--force` com o motivo "upgrade" no histórico. As correções do `racha` e da `apuracao` foram para um grafo novo inteiro (`RACHA_GRAFO_NOVO=1`, que usa `--force`), porque o `racha` recebe os endereços no construtor e a `apuracao` nova precisa autorizar o `racha` novo; o histórico de cada contrato fica no [`caatinga.artifacts.json`](../caatinga.artifacts.json). |
| `ctg zk`, `ctg dev`, `ctg sync-env`, `ctg identity`, `ctg migrate` | Sem circuito ZK, sem frontend e sem CI com identidade exportada (o CI usa uma conta descartável do friendbot). |

## Versões

| Ferramenta | Versão |
|---|---|
| @caatinga/cli e @caatinga/core | 3.14.1 |
| Stellar CLI | 28.0.0 |
| soroban-sdk | 27.0.6 |
| Rust | 1.100.1, alvo `wasm32v1-none` |
| Node | 22.23.5 |
| @stellar/stellar-sdk (dos bindings) | 17.5.0 (o Caatinga avisa que testou a 16.0.1) |
