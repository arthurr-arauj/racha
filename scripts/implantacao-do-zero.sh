#!/usr/bin/env bash
# Implantação do zero: clona este repositório numa pasta temporária, cria contas novas numa
# configuração do Stellar CLI só dela e roda, em ordem, os passos do README: identidades, ativo,
# implantar, demo, renovar, o painel do PSP e os testes. Prova que o repositório basta para refazer
# tudo, com outro TREAL e outro grafo, e mede os custos dele. O registro vai para docs/evidencias/implantacao-do-zero/implantacao.log.
set -euo pipefail
cd "$(dirname "$0")/.."
ORIGEM=$PWD
DESTINO=$(mktemp -d /tmp/racha-zero.XXXXXX)
git clone -q "$ORIGEM" "$DESTINO/racha"
cd "$DESTINO/racha"
echo "clone em $DESTINO/racha, commit $(git log --format=%h -1)"
export RACHA_CONFIG_HOME="$DESTINO/config"
# Os passos do README, como estão: o clone traz o caatinga.artifacts.json do grafo do README, e o
# implantar.sh percebe que as contas novas não são as dele e implanta um grafo novo.
npm ci --no-fund --no-audit >/dev/null 2>&1
bash scripts/identidades.sh | sed -E "s/ G[A-Z0-9]{55}$/ (conta nova)/"
bash scripts/ativo.sh
bash scripts/implantar.sh 2>&1 | grep -vE "stellar-sdk|Pin @stellar|^$"
bash scripts/demo.sh
# A renovação: os contratos acabaram de nascer com 60 dias, mas o SAC novo e o saldo do roteador
# nele têm o prazo mínimo da rede e são renovados.
bash scripts/renovar.sh
# O painel do PSP, pelos bindings que o ctg generate criou neste clone.
npx tsx scripts/painel.ts
npm test 2>&1 | grep -E "^test result|passed|failed"
# Custos deste grafo (com o código já na rede, só a criação de cada contrato), lidos das contas novas.
bash scripts/custos.sh 2>&1 | grep -vE "stellar-sdk|Pin @stellar"
# shellcheck source=scripts/env.sh
source scripts/env.sh
npx ctg doctor --network testnet --source implantador 2>&1 | grep -E "✓|✗|!|Status|Fix"
