#!/usr/bin/env bash
# Junta os números da análise de custos (docs/CUSTOS.md) em docs/evidencias/custos/custos.txt:
#   1. ctg estimate deploy de cada contrato, com o estado atual da rede (só a criação do contrato,
#      com o código que já está lá);
#   1b. a primeira implantação de um código novo, simulada sem enviar nada: o envio do WASM e a
#      renovação do código novo até os 60 dias que o construtor pede, que o ctg estimate não cobre;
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
# simulada <xdr>: a taxa que a simulação põe na transação (inclusão + recursos), sem enviar.
simulada() {
  stellar tx simulate --source implantador --network testnet "$1" 2>/dev/null |
    stellar tx decode --output json | jq -r '.tx.tx.fee'
}
# variante <wasm> <saída>: o mesmo WASM com uma seção custom a mais (um nome com o momento), para
# ter um hash que a rede ainda não conhece. Acrescenta uns 30 bytes ao código.
variante() {
  local nome
  nome="estimativa-$(date +%s)-$RANDOM"
  { cat "$1"; printf "\\000\\$(printf %03o $((${#nome} + 1)))\\$(printf %03o ${#nome})%s" "$nome"; } >"$2"
}
SAIDA=docs/evidencias/custos/custos.txt
mkdir -p "$(dirname "$SAIDA")"
{
  echo "# Custos do Racha na testnet ($(date -u +%Y-%m-%dT%H:%MZ))"
  echo
  echo "## 1. ctg estimate deploy"
  ESTIMADO=""
  for c in regras apuracao racha; do
    total=$(npx ctg estimate deploy "$c" --network testnet --source implantador 2>&1 | grep -oE 'Total \(estimate\): [0-9]+' | grep -oE '[0-9]+$' || true)
    [[ -n $total ]] || { echo "  ✗ ctg estimate deploy $c não devolveu o total" >&2; exit 1; }
    echo "$c $total"
    ESTIMADO="$ESTIMADO $c=$total"
  done
  echo
  echo "## 1b. Primeira implantação de um código novo (simulada)"
  # O código de cada contrato é o da rede (o wasmHash do artefato, baixado com stellar contract
  # fetch). Envio: esse WASM com um hash novo (variante), em contract upload --build-only. Renovação:
  # o código novo nasce com o prazo mínimo da rede e o construtor o leva a 60 dias (1.036.800
  # ledgers, o RENOVAR_ATE dos contratos); simulada estendendo o código atual em (60 dias - prazo
  # mínimo) ledgers além do prazo que ele tem agora, que é o mesmo aluguel. Criação: a do item 1.
  minimo=$(stellar network settings --internal --network testnet 2>/dev/null |
    jq '[.. | objects | select(has("min_persistent_ttl")) | .min_persistent_ttl][0] | tonumber')
  [[ $minimo -gt 0 ]] || { echo "  ✗ não consegui ler o prazo mínimo da testnet" >&2; exit 1; }
  echo "prazo mínimo de uma entrada nova na testnet: $minimo ledgers"
  echo "contrato envio criacao renovacao_do_codigo total"
  tmp=$(mktemp -d)
  for c in regras apuracao racha; do
    h=$(jq -r ".networks.testnet.contracts.$c.wasmHash" caatinga.artifacts.json)
    stellar contract fetch --wasm-hash "$h" --network testnet --out-file "$tmp/$c.wasm" 2>/dev/null
    variante "$tmp/$c.wasm" "$tmp/$c-novo.wasm"
    envio=$(simulada "$(stellar contract upload --wasm "$tmp/$c-novo.wasm" --source implantador --network testnet --build-only 2>/dev/null)")
    entrada=$(stellar ledger entry fetch contract-code --wasm-hash "$h" --network testnet --output json)
    resta=$(jq '.entries[0].liveUntilLedgerSeq - .latestLedger' <<<"$entrada")
    renovacao=$(simulada "$(stellar contract extend --wasm-hash "$h" --ledgers-to-extend $((resta + 1036800 - minimo)) --durability persistent --source implantador --network testnet --build-only 2>/dev/null)")
    criacao=$(tr ' ' '\n' <<<"$ESTIMADO" | sed -n "s/^$c=//p")
    [[ $envio -gt 0 && $renovacao -gt 0 && $criacao -gt 0 ]] || { echo "  ✗ a simulação da primeira implantação de $c falhou" >&2; exit 1; }
    echo "$c $envio $criacao $renovacao $((envio + criacao + renovacao))"
  done
  rm -rf "$tmp"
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
