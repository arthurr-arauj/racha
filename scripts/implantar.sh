#!/usr/bin/env bash
# Implanta o grafo do Racha na testnet (rode antes scripts/identidades.sh e scripts/ativo.sh):
#   1. compila os três contratos (e as duas versões das regras, para os testes);
#   2. ctg deploy, assinado pelo implantador, na ordem do dependsOn: regras, apuracao, racha;
#   3. ctg wire, assinado pelo fisco: autoriza o roteador como PSP na apuração;
#   4. o emissor autoriza o saldo do roteador no TREAL (passo fora do Caatinga, que não conhece o SAC);
#   5. ctg smoke (uma leitura por ligação) e ctg status --strict.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
REDE=(--network testnet)
# A implantação começa com as alíquotas de 2026; a virada para 2027 é um ctg upgrade (demo.sh).
export RACHA_VIGENCIA=2026
[[ -f racha.testnet.json ]] || { echo "rode antes: bash scripts/ativo.sh" >&2; exit 1; }
# O ctg deploy recusa começar sem o caatinga.artifacts.json (FRICTION_LOG.md, item 5).
[[ -f caatinga.artifacts.json ]] || printf '{
  "project": "racha",
  "networks": { "testnet": { "contracts": {}, "dependencyGraph": {} } },
  "version": 2
}
' > caatinga.artifacts.json
npm run -s build >/dev/null 2>&1
# --if-changed: só reimplanta o contrato cujo WASM mudou (num grafo novo, implanta tudo).
# RACHA_GRAFO_NOVO=1: reimplanta os três com endereços novos (--force), estado zerado.
MODO=--if-changed
[[ ${RACHA_GRAFO_NOVO:-} == 1 ]] && MODO=--force
npx ctg deploy "${REDE[@]}" --source implantador --no-wire "$MODO"
npx ctg wire "${REDE[@]}" --source fisco
ATIVO=$(jq -r .ativo racha.testnet.json)
RACHA=$(jq -r .networks.testnet.contracts.racha.contractId caatinga.artifacts.json)
echo "== O emissor autoriza o roteador $RACHA a guardar TREAL"
stellar contract invoke --id "$ATIVO" --source emissor "${REDE[@]}" -- set_authorized --id "$RACHA" --authorize true >/dev/null 2>&1
AUTORIZADO=$(stellar contract invoke --id "$ATIVO" --source emissor "${REDE[@]}" --send=no -- authorized --id "$RACHA" 2>/dev/null)
[[ $AUTORIZADO == true ]] || { echo "  ✗ o roteador não ficou autorizado no TREAL" >&2; exit 1; }
echo "  autorizado: $AUTORIZADO"
npx ctg smoke "${REDE[@]}" --source implantador
npx ctg status "${REDE[@]}" --strict
npx ctg inspect racha "${REDE[@]}"
