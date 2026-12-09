#!/usr/bin/env bash
# Renova o prazo de vida dos três contratos (a instância e, com ela, o código WASM), pago pelo PSP
# (o roteador) e pelo fisco (regras e apuração), e não pelos clientes: as operações de emitir,
# pagar, liquidar e cancelar não renovam o contrato. Rode periodicamente, por exemplo num cron no
# dia 1º e no dia 15 de cada mês: cada contrato só é renovado quando faltam menos de 30 dias de
# vida, e então vai a 60. O workflow .github/workflows/renovar.yml roda isto toda segunda-feira,
# com uma conta descartável (RACHA_RENOVA_COM): a função não exige a assinatura de ninguém.
#
# Fora do Caatinga: o ctg invoke não envia uma transação que a simulação considera só leitura, e
# estender o prazo de vida não grava dado nenhum; ele não tem a opção --send=yes do Stellar CLI
# (FRICTION_LOG.md, item 14). Por isso a chamada vai pelo Stellar CLI.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa stellar jq curl
HORIZON=https://horizon-testnet.stellar.org
for par in racha:psp apuracao:fisco regras:fisco; do
  c=${par%%:*}
  quem=${RACHA_RENOVA_COM:-${par##*:}}
  id=$(jq -r --arg c "$c" '.networks.testnet.contracts[$c].contractId' caatinga.artifacts.json)
  saida=$(stellar contract invoke --id "$id" --source "$quem" --network testnet --send=yes -- renovar 2>&1) ||
    { echo "  ✗ $c: $saida" >&2; exit 1; }
  h=$(grep -oE 'Signing transaction: [0-9a-f]{64}' <<<"$saida" | grep -oE '[0-9a-f]{64}' || true)
  [[ -n $h ]] || { echo "  ✗ $c: a transação não foi enviada" >&2; exit 1; }
  taxa=""
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    taxa=$(curl -fsS "$HORIZON/transactions/$h" 2>/dev/null | jq -r '.fee_charged // empty' || true)
    [[ -n $taxa ]] && break
    sleep 3
  done
  echo "  $c ($quem): renovar enviado, tx ${h:0:12}…, taxa ${taxa:-?} stroops"
  echo "    https://stellar.expert/explorer/testnet/tx/$h"
done
