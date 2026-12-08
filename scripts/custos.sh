#!/usr/bin/env bash
# Junta os números da análise de custos (docs/CUSTOS.md) em docs/evidencias/custos/custos.txt:
#   1. ctg estimate deploy de cada contrato, com o estado atual da rede;
#   2. a taxa cobrada de verdade em cada transação de implantação, ligação e atualização
#      (lida do Horizon, nas contas implantador, fisco e emissor);
#   3. a taxa média de cada operação da demonstração (docs/evidencias/demo/taxas.tsv).
# Valores em stroops (1 XLM = 10.000.000 stroops).
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
HORIZON=https://horizon-testnet.stellar.org
SAIDA=docs/evidencias/custos/custos.txt
mkdir -p "$(dirname "$SAIDA")"
{
  echo "# Custos do Racha na testnet ($(date -u +%Y-%m-%dT%H:%MZ))"
  echo
  echo "## 1. ctg estimate deploy"
  for c in regras apuracao racha; do
    total=$(npx ctg estimate deploy "$c" --network testnet --source implantador 2>&1 | grep -oE 'Total \(estimate\): [0-9]+' | grep -oE '[0-9]+$')
    echo "$c $total"
  done
  echo
  echo "## 2. Implantação, ligação e atualização (taxa cobrada)"
  for conta in implantador fisco emissor; do
    g=$(stellar keys address "$conta")
    curl -s "$HORIZON/accounts/$g/transactions?order=asc&limit=50" | jq -r '._embedded.records[] | "\(.hash) \(.fee_charged)"' |
      while read -r h taxa; do
        op=$(curl -s "$HORIZON/transactions/$h/operations" | jq -r '._embedded.records[0] | "\(.type) \(.function // "")"' | sed 's/HostFunctionTypeHostFunctionType//')
        if [[ $op == invoke_host_function* ]]; then echo "$conta ${h:0:8} $taxa $op"; fi
      done
  done
  echo
  echo "## 3. Operações da demonstração (média da taxa cobrada)"
  awk -F'\t' 'NR > 1 { soma[$1] += $4; n[$1]++ } END { for (o in soma) printf "%s %d %d\n", o, n[o], soma[o] / n[o] }' docs/evidencias/demo/taxas.tsv | sort
} | tee "$SAIDA"
