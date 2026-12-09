#!/usr/bin/env bash
# Junta os números da análise de custos (docs/CUSTOS.md) em docs/evidencias/custos/custos.txt:
#   1. ctg estimate deploy de cada contrato, com o estado atual da rede;
#   2. a taxa cobrada de verdade em cada transação de implantação, ligação e atualização
#      (lida do Horizon, nas contas implantador, fisco e emissor);
#   3. a taxa média de cada operação da demonstração (docs/evidencias/demo/taxas.tsv).
# Valores em stroops (1 XLM = 10.000.000 stroops).
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa jq curl npx stellar
HORIZON=https://horizon-testnet.stellar.org
SAIDA=docs/evidencias/custos/custos.txt
mkdir -p "$(dirname "$SAIDA")"
{
  echo "# Custos do Racha na testnet ($(date -u +%Y-%m-%dT%H:%MZ))"
  echo
  echo "## 1. ctg estimate deploy"
  for c in regras apuracao racha; do
    total=$(npx ctg estimate deploy "$c" --network testnet --source implantador 2>&1 | grep -oE 'Total \(estimate\): [0-9]+' | grep -oE '[0-9]+$' || true)
    [[ -n $total ]] || { echo "  ✗ ctg estimate deploy $c não devolveu o total" >&2; exit 1; }
    echo "$c $total"
  done
  echo
  echo "## 2. Implantação, ligação e atualização (taxa cobrada)"
  for conta in implantador fisco emissor; do
    g=$(stellar keys address "$conta")
    # Todas as páginas do Horizon (200 transações por página), até uma vir vazia.
    url="$HORIZON/accounts/$g/transactions?order=asc&limit=200"
    while :; do
      pagina=$(curl -fsS "$url")
      [[ $(jq '._embedded.records | length' <<<"$pagina") -gt 0 ]] || break
      jq -r '._embedded.records[] | "\(.hash) \(.fee_charged)"' <<<"$pagina" |
        while read -r h taxa; do
          op=$(curl -fsS "$HORIZON/transactions/$h/operations" | jq -r '._embedded.records[0] | "\(.type) \(.function // "")"' | sed 's/HostFunctionTypeHostFunctionType//')
          if [[ $op == invoke_host_function* ]]; then echo "$conta ${h:0:8} $taxa $op"; fi
        done
      url=$(jq -r '._links.next.href' <<<"$pagina")
    done
  done
  echo
  echo "## 3. Operações da demonstração (média da taxa cobrada)"
  awk -F'\t' 'NR > 1 { soma[$1] += $4; n[$1]++ } END { for (o in soma) printf "%s %d %d\n", o, n[o], soma[o] / n[o] }' docs/evidencias/demo/taxas.tsv | sort
} | tee "$SAIDA"
