#!/usr/bin/env bash
# Junta os números da análise de custos (docs/CUSTOS.md) em docs/evidencias/custos/custos.txt:
#   1. ctg estimate deploy de cada contrato, com o estado atual da rede;
#   2. a taxa cobrada de verdade em cada transação de implantação, ligação e atualização
#      (lida do Horizon, nas contas implantador, fisco e emissor);
#   3. a taxa média de cada operação da demonstração (docs/evidencias/demo/taxas.tsv);
#   4. a tarifa de aluguel por KB da testnet e da rede principal, como o protocolo a calcula, e,
#      para cada operação da demonstração, o aluguel cobrado (do meta da transação), a taxa
#      estimada na rede principal e a taxa máxima que a transação declarou (a estimativa da
#      simulação feita antes do envio, lida do envelope).
# Valores em stroops (1 XLM = 10.000.000 stroops).
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa jq curl npx stellar
HORIZON=https://horizon-testnet.stellar.org
# tarifa <rpc> <senha da rede>: "tarifa_por_KB prazo_mínimo estado_médio alvo". O protocolo
# interpola a tarifa entre dois limites pelo tamanho médio do estado vivo da rede (a janela de
# amostras da configuração), cresce acima do alvo e não cai abaixo de 1.000 stroops por KB.
tarifa() {
  stellar network settings --internal --rpc-url "$1" --network-passphrase "$2" 2>/dev/null | jq -r '
    def campo(k): [.. | objects | select(has(k)) | .[k]][0];
    (campo("live_soroban_state_size_window") | map(tonumber) | add / length) as $tam
    | (campo("soroban_state_target_size_bytes") | tonumber) as $alvo
    | (campo("rent_fee1_kb_soroban_state_size_low") | tonumber) as $baixo
    | (campo("rent_fee1_kb_soroban_state_size_high") | tonumber) as $alto
    | (campo("soroban_state_rent_fee_growth_factor") | tonumber) as $cresce
    | ($baixo + ($alto - $baixo) * $tam / $alvo) as $t
    | (if $tam > $alvo then $t + ($alto - $baixo) * $cresce * ($tam - $alvo) / $alvo else $t end) as $t
    | "\([$t, 1000] | max | floor) \(campo("min_persistent_ttl")) \($tam | floor) \($alvo)"'
}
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
  echo
  echo "## 4. Aluguel na testnet e na rede principal"
  read -r TT MT TAMT ALVOT <<<"$(tarifa https://soroban-testnet.stellar.org "Test SDF Network ; September 2015")"
  read -r TP MP TAMP ALVOP <<<"$(tarifa https://mainnet.sorobanrpc.com "Public Global Stellar Network ; September 2015")"
  [[ -n $TT && -n $TP ]] || { echo "  ✗ não consegui ler a configuração das redes" >&2; exit 1; }
  echo "testnet: $TT stroops por KB, prazo mínimo $MT ledgers, estado vivo médio $TAMT de $ALVOT bytes"
  echo "rede principal: $TP stroops por KB, prazo mínimo $MP ledgers, estado vivo médio $TAMP de $ALVOP bytes"
  echo "operacao taxa aluguel estimativa_na_rede_principal taxa_maxima_da_simulacao"
  tail -n +2 docs/evidencias/demo/taxas.tsv | while IFS=$'\t' read -r op _ h taxa _; do
    [[ $op == *falhou* ]] && continue
    meta=$(stellar tx fetch meta --hash "$h" --network testnet --output json 2>/dev/null)
    aluguel=$(jq -r '[.. | objects | select(has("rent_fee_charged")) | .rent_fee_charged][0] // 0' <<<"$meta")
    cria=$(jq '[.. | objects | select(has("created"))] | length' <<<"$meta")
    simulada=$(stellar tx fetch --hash "$h" --network testnet --output json 2>/dev/null |
      jq -r '[.. | objects | select(has("seq_num")) | .fee][0] // 0')
    # O resto da taxa (processamento, leitura, escrita, eventos) fica igual. O aluguel muda pela
    # tarifa e, nas operações que criam entradas, pelo prazo: aqui o contrato leva cada entrada
    # nova a 60 dias (1.036.800 ledgers); na rede principal ela já nasce com o prazo mínimo.
    awk -v op="$op" -v t="$taxa" -v a="$aluguel" -v c="$cria" -v tt="$TT" -v tp="$TP" -v mp="$MP" -v s="$simulada" 'BEGIN {
      prazo = 1; if (c > 0 && mp > 1036800) prazo = mp / 1036800
      printf "%s %d %d %d %d\n", op, t, a, (t - a) + a * tp / tt * prazo, s }'
  done
} | tee "$SAIDA"
