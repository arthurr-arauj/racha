#!/usr/bin/env bash
# Implanta o grafo do Racha na testnet (rode antes scripts/identidades.sh e scripts/ativo.sh):
#   1. compila os três contratos (e as duas versões das regras, para os testes);
#   2. ctg deploy, assinado pelo implantador, na ordem do dependsOn: regras, apuracao, racha;
#   3. ctg wire, assinado pelo fisco: autoriza o roteador como PSP na apuração;
#   4. o emissor autoriza o saldo do roteador no TREAL (passo fora do Caatinga, que não conhece o SAC);
#   5. ctg smoke (uma leitura por ligação), ctg status --strict e ctg inspect;
#   6. confere o código de cada contrato na rede (stellar contract fetch) contra o artefato.
#
# Pode rodar de novo sobre o grafo já implantado: com o mesmo código, nada é reimplantado e tudo
# é conferido outra vez. Se o código de um contrato mudou, o script para antes do deploy: o
# --if-changed do Caatinga criaria um contrato novo sem reimplantar os que guardam o endereço
# antigo (FRICTION_LOG.md, item 12). Grafo novo, com os três reimplantados: RACHA_GRAFO_NOVO=1.
# Se as contas de racha.testnet.json (fisco, TREAL, Receita, Comitê Gestor) não forem as do grafo
# do artefato, como num clone novo depois de identidades.sh e ativo.sh, o grafo é novo.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa jq npx stellar cargo
REDE=(--network testnet)
[[ -f racha.testnet.json ]] || { echo "rode antes: bash scripts/ativo.sh" >&2; exit 1; }
# O ctg deploy recusa começar sem o caatinga.artifacts.json (FRICTION_LOG.md, item 5).
[[ -f caatinga.artifacts.json ]] || printf '{
  "project": "racha",
  "networks": { "testnet": { "contracts": {}, "dependencyGraph": {} } },
  "version": 2
}
' > caatinga.artifacts.json
implantado() { jq -r --arg c "$1" '.networks.testnet.contracts[$c].contractId // empty' caatinga.artifacts.json; }
mesmas_contas() {
  jq -e --slurpfile r racha.testnet.json '.networks.testnet.contracts as $c | $r[0] as $r
    | $c.regras.resolvedDeployArgs.admin == $r.fisco and $c.apuracao.resolvedDeployArgs.admin == $r.fisco
      and $c.racha.resolvedDeployArgs.ativo == $r.ativo and $c.racha.resolvedDeployArgs.rfb == $r.rfb
      and $c.racha.resolvedDeployArgs.cgibs == $r.cgibs' caatinga.artifacts.json >/dev/null
}

NOVO=${RACHA_GRAFO_NOVO:-}
if [[ $NOVO != 1 && -n $(implantado regras) ]] && ! mesmas_contas; then
  echo "== As contas de racha.testnet.json não são as do grafo do caatinga.artifacts.json (outro fisco"
  echo "   ou outro TREAL): implantando um grafo novo, com endereços novos"
  NOVO=1
fi
if [[ $NOVO != 1 && -n $(implantado regras) ]]; then
  # Grafo já implantado: as regras são compiladas na vigência em que estão na rede (a
  # demonstração as vira para 2027 por ctg upgrade), para comparar o mesmo código.
  VIG=$(npx ctg read regras.vigencia "${REDE[@]}" --source implantador 2>&1 | grep -E '^ℹ [0-9]+$' | tail -1 | grep -oE '[0-9]+$' || true)
  [[ $VIG == 2026 || $VIG == 2027 ]] || { echo "  ✗ não consegui ler a vigência das regras na rede" >&2; exit 1; }
  export RACHA_VIGENCIA=$VIG
else
  # Grafo novo: em 2026, começa com a tabela de 2026 (a virada para 2027 é um ctg upgrade, na
  # demonstração); a partir de 2027, já com a tabela que tem 2027.
  if (($(TZ=America/Sao_Paulo date +%Y) <= 2026)); then export RACHA_VIGENCIA=2026; else export RACHA_VIGENCIA=2027; fi
fi
echo "== Compilação (regras com as alíquotas de $RACHA_VIGENCIA)"
quieto npm run -s build
if [[ $NOVO != 1 ]]; then
  for c in regras apuracao racha; do
    [[ -n $(implantado "$c") ]] || continue
    aqui=$(sha256 "target/wasm32v1-none/release/$c.wasm")
    no_artefato=$(jq -r --arg c "$c" '.networks.testnet.contracts[$c].wasmHash' caatinga.artifacts.json)
    if [[ $aqui != "$no_artefato" ]]; then
      echo "  ✗ o código de $c (ou o compilador) mudou desde a implantação (${no_artefato:0:8} no artefato, ${aqui:0:8} aqui)." >&2
      echo "    O ctg deploy --if-changed criaria um $c novo sem religar quem guarda o endereço antigo." >&2
      echo "    Para implantar o grafo inteiro de novo, com endereços novos: RACHA_GRAFO_NOVO=1 bash scripts/implantar.sh" >&2
      exit 1
    fi
    echo "  $c: mesmo código do grafo implantado (${aqui:0:8})"
  done
fi
# --if-changed: só implanta o que falta (num grafo novo, tudo); --force: os três de novo.
MODO=--if-changed
[[ $NOVO == 1 ]] && MODO=--force
npx ctg deploy "${REDE[@]}" --source implantador --no-wire "$MODO"
npx ctg wire "${REDE[@]}" --source fisco
ATIVO=$(jq -r .ativo racha.testnet.json)
RACHA=$(implantado racha)
echo "== O emissor autoriza o roteador $RACHA a guardar TREAL"
quieto stellar contract invoke --id "$ATIVO" --source emissor "${REDE[@]}" -- set_authorized --id "$RACHA" --authorize true
AUTORIZADO=$(stellar contract invoke --id "$ATIVO" --source emissor "${REDE[@]}" --send=no -- authorized --id "$RACHA" 2>/dev/null || true)
[[ $AUTORIZADO == true ]] || { echo "  ✗ o roteador não ficou autorizado no TREAL" >&2; exit 1; }
echo "  autorizado: $AUTORIZADO"
npx ctg smoke "${REDE[@]}" --source implantador
npx ctg status "${REDE[@]}" --strict
npx ctg inspect racha "${REDE[@]}"
# O ctg inspect compara o WASM local com o artefato; aqui o código baixado da rede é comparado também.
echo "== Código na rede (stellar contract fetch) contra o artefato"
BAIXADO=$(mktemp -d)
for c in regras apuracao racha; do
  quieto stellar contract fetch --id "$(implantado "$c")" "${REDE[@]}" --out-file "$BAIXADO/$c.wasm"
  na_rede=$(sha256 "$BAIXADO/$c.wasm")
  esperado=$(jq -r --arg c "$c" '.networks.testnet.contracts[$c].wasmHash' caatinga.artifacts.json)
  [[ $na_rede == "$esperado" ]] || { echo "  ✗ $c: ${na_rede:0:8} na rede, ${esperado:0:8} no artefato" >&2; exit 1; }
  echo "  $c: ${na_rede:0:8} na rede, igual ao artefato"
done
rm -rf "$BAIXADO"
