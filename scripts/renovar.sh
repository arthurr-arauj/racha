#!/usr/bin/env bash
# Renova o prazo de vida dos três contratos (a instância e, com ela, o código WASM), pago pelo PSP
# (o roteador) e pelo fisco (regras e apuração), e não pelos clientes: as operações de emitir,
# pagar, liquidar e cancelar não renovam o contrato. Rode periodicamente, por exemplo num cron no
# dia 1º e no dia 15 de cada mês: cada contrato só é renovado quando faltam menos de 30 dias de
# vida, e então vai a 60. O Caatinga não tem comando de renovação (FRICTION_LOG.md, item 14):
# cada contrato tem a função renovar, chamada pelo ctg invoke.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa npx jq
for par in racha:psp apuracao:fisco regras:fisco; do
  c=${par%%:*}
  quem=${par##*:}
  npx ctg invoke "$c.renovar" --network testnet --source "$quem" 2>&1 | grep -E "✔|✖|Error|Hint" | sed "s/^/  $c ($quem): /"
done
