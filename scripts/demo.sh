#!/usr/bin/env bash
# Demonstração do Racha na testnet, de ponta a ponta, pelo Caatinga (ctg invoke, ctg read e
# ctg upgrade). Rode depois de scripts/implantar.sh.
#
#   1. A fiação vende fio à confecção: a confecção paga em duas partes e a liquidação divide
#      o dinheiro entre a fiação, a Receita (CBS) e o Comitê Gestor (IBS).
#   2. A confecção vende camisetas à loja: o crédito que ela ganhou na compra do fio abate
#      parte do imposto, e só o resto vai ao Fisco.
#   3. Falhas e estados parciais: um pagamento que falha na rede (assinado com saldo e enviado
#      depois que o saldo caiu), nota cancelada com devolução e fornecedor ainda não autorizado
#      pelo emissor do TREAL (a liquidação espera e se repete).
#   4. Virada para 2027: ctg upgrade no contrato de regras; a cobrança emitida antes guarda
#      as alíquotas de 2026.
# No fim, o script confere os saldos e os créditos e grava as taxas cobradas em
# docs/evidencias/demo/taxas.tsv.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
REDE=(--network testnet)
HORIZON=https://horizon-testnet.stellar.org
UM=10000000
ATIVO=$(jq -r .ativo racha.testnet.json)
EVID=docs/evidencias/demo
mkdir -p "$EVID"
TAXAS=$EVID/taxas.tsv
printf 'operacao\tconta\thash\ttaxa_cobrada_stroops\n' > "$TAXAS"

declare -A G
for c in fiacao confeccao loja atacado rfb cgibs emissor psp; do
  G[$c]=$(stellar keys address "$c")
done
RACHA=$(jq -r .networks.testnet.contracts.racha.contractId caatinga.artifacts.json)

# Valores em stroops mostrados em TREAL, com duas casas.
treal() { awk -v v="$1" -v u="$UM" 'BEGIN { printf "%.2f", v / u }'; }

# Hash e taxa da transação mais nova de uma conta, no Horizon.
ultima_tx() {
  curl -s "$HORIZON/accounts/${G[$1]}/transactions?order=desc&limit=1" |
    jq -r '._embedded.records[0] | "\(.hash) \(.fee_charged)"'
}

# Envia uma transação pelo ctg invoke e mostra o retorno e o link. O ctg invoke não mostra o
# hash da transação (FRICTION_LOG.md), então ele vem do Horizon, com a taxa cobrada.
# --no-resolve-aliases: valores, categorias e hashes não são apelidos de conta.
RET=""
tx() {
  local quem=$1 alvo=$2
  shift 2
  local antes out h="" taxa="" i tentativa
  antes=$(ultima_tx "$quem" | cut -d' ' -f1)
  # O RPC da testnet às vezes responde 520/502/503. Só tenta de novo se a transação comprovadamente
  # não entrou na rede (a mais nova da conta no Horizon não mudou): nunca paga duas vezes.
  for ((tentativa = 1; ; tentativa++)); do
    if out=$(npx ctg invoke "$alvo" "${REDE[@]}" --source "$quem" --no-resolve-aliases -- "$@" 2>&1); then
      break
    fi
    sleep 8
    if ((tentativa < 3)) && grep -qE "Request rejected .5(20|02|03)|timed out|ETIMEDOUT|ECONNRESET" <<<"$out" &&
      [[ $(ultima_tx "$quem" | cut -d' ' -f1) == "$antes" ]]; then
      echo "  … RPC da testnet ocupado; tentando de novo"
      continue
    fi
    echo "  ✗ $alvo falhou:"
    grep -E "Error|Hint|Code" <<<"$out" | sed 's/^/    /'
    exit 1
  done
  RET=$(grep -E '^ℹ ([[{"0-9-]|true|false|null)' <<<"$out" | tail -1 | sed 's/^ℹ //; s/"//g')
  for ((i = 0; i < 15; i++)); do
    read -r h taxa <<<"$(ultima_tx "$quem")"
    [[ -n $h && $h != "$antes" ]] && break
    sleep 2
  done
  printf '%s\t%s\t%s\t%s\n' "$alvo" "$quem" "$h" "$taxa" >>"$TAXAS"
  echo "  ✓ $quem: $alvo${RET:+ → $RET}   tx ${h:0:8}…"
  echo "    https://stellar.expert/explorer/testnet/tx/$h" >>"$EVID/links.txt"
}

declare -A ERRO=([1]=ValorInvalido [2]=NfeRepetida [3]=CobrancaInexistente [4]=EstadoInvalido
  [5]=AcimaDoTotal [6]=NaoAutorizado [7]=AntesDoVencimento [8]=MesmaEmpresa [9]=VencimentoPassado
  [10]=PagamentoRecusado [11]=TransferenciaRecusada [12]=ApuracaoRecusou)

# Uma transação que tem de ser recusada: mostra o erro do contrato.
recusa() {
  local quem=$1 alvo=$2
  shift 2
  local out cod
  if out=$(npx ctg invoke "$alvo" "${REDE[@]}" --source "$quem" --no-resolve-aliases -- "$@" 2>&1); then
    echo "  ✗ $alvo deveria ter sido recusado"
    exit 1
  fi
  cod=$(grep -oE 'Error\(Contract, #[0-9]+\)' <<<"$out" | head -1 | grep -oE '[0-9]+' || true)
  echo "  ✓ recusado: $quem: $alvo → Error(Contract, #$cod) ${ERRO[$cod]:-}"
}

# Leitura simulada (nada é enviado). Uma consulta à rede pode voltar vazia (RPC ocupado): tenta
# de novo e, se não conseguir, para com erro, em vez de seguir com um valor vazio.
ler() {
  local alvo=$1 v i
  shift
  for ((i = 0; i < 5; i++)); do
    v=$(npx ctg read "$alvo" "${REDE[@]}" --source psp --no-resolve-aliases -- "$@" 2>&1 |
      grep -E '^ℹ ([[{"0-9-]|true|false|null)' | tail -1 | sed 's/^ℹ //')
    [[ -n $v ]] && { echo "$v"; return; }
    sleep 3
  done
  echo "  ✗ leitura de $alvo falhou" >&2
  exit 1
}
saldo() {
  local v i
  for ((i = 0; i < 5; i++)); do
    v=$(stellar contract invoke --id "$ATIVO" "${REDE[@]}" --source psp --send=no -- balance --id "$1" 2>/dev/null | tr -d '"')
    [[ $v =~ ^-?[0-9]+$ ]] && { echo "$v"; return; }
    sleep 3
  done
  echo "  ✗ saldo de $1 não lido" >&2
  exit 1
}
creditos() { ler apuracao.creditos --empresa "${G[$1]}" | jq -r '"CBS \(.cbs|tonumber/1e7) e IBS \(.ibs|tonumber/1e7)"'; }
cobranca() { ler racha.cobranca --id "$1"; }
mostra() {
  cobranca "$1" | jq -r --argjson u $UM --arg id "$1" '"    cobrança \($id): \(.estado), valor \(.valor|tonumber/$u), CBS \(.cbs|tonumber/$u), IBS \(.ibs|tonumber/$u), total \(.total|tonumber/$u), pago \(.pago|tonumber/$u), alíquotas de \(.vigencia)"'
}
nfe() { printf 'NFe-%s-%s' "$1" "$(date +%s%N)" | sha256sum | cut -c1-64; }
emitir() {
  local forn=$1 comp=$2 valor=$3 cat=$4
  tx "$forn" racha.emitir --fornecedor "${G[$forn]}" --comprador "${G[$comp]}" --valor $((valor * UM)) \
    --categoria "$cat" --nfe "$(nfe "$forn")" --vencimento $(($(date +%s) + 86400))
  ID=$RET
}
foto() { for c in "$@"; do echo "${c}:$(saldo "${G[$c]}")"; done; }
diferenca() { # diferenca <antes> <conta>: quanto a conta ganhou desde a foto
  local antes depois
  antes=$(grep "^$2:" <<<"$1" | cut -d: -f2)
  depois=$(saldo "${G[$2]}")
  echo $((depois - antes))
}
confere() { # confere <descrição> <obtido> <esperado>
  if [[ $2 == "$3" ]]; then echo "  ✓ $1: $(treal "$2") TREAL"; else
    echo "  ✗ $1: $(treal "$2"), esperado $(treal "$3")"
    exit 1
  fi
}

echo "Racha na testnet: roteador $RACHA, TREAL $ATIVO"
# Para rodar de novo: as regras voltam a 2026 e o atacado volta a ficar sem autorização.
if [[ $(ler regras.vigencia) == 2027 ]]; then
  echo "  (preparando: regras de volta a 2026, por ctg upgrade)"
  RACHA_VIGENCIA=2026 npx ctg upgrade regras "${REDE[@]}" --source fisco >/dev/null 2>&1
fi
stellar tx new set-trustline-flags --source emissor --trustor atacado --asset "TREAL:${G[emissor]}" --clear-authorize "${REDE[@]}" >/dev/null 2>&1
# As empresas que compram começam com pelo menos 5.000 TREAL de teste.
for c in confeccao loja; do
  falta=$((5000 * UM - $(saldo "${G[$c]}")))
  if ((falta > 0)); then
    stellar tx new payment --source emissor --destination "$c" --asset "TREAL:${G[emissor]}" --amount "$falta" "${REDE[@]}" >/dev/null 2>&1
    echo "  (preparando: $(treal "$falta") TREAL de teste para $c)"
  fi
done
echo "Alíquotas vigentes: $(ler regras.vigencia); padrão $(ler regras.aliquotas --categoria Padrao)"

echo
echo "== 1. A fiação vende 1.000 TREAL de fio à confecção"
F0=$(foto fiacao rfb cgibs)
emitir fiacao confeccao 1000 Padrao
FIO=$ID
mostra "$FIO"
tx confeccao racha.pagar --id "$FIO" --quantia $((600 * UM))
tx confeccao racha.pagar --id "$FIO" --quantia $((410 * UM))
tx psp racha.liquidar --id "$FIO"
confere "a fiação recebeu" "$(diferenca "$F0" fiacao)" $((1000 * UM))
confere "a Receita recebeu de CBS" "$(diferenca "$F0" rfb)" $((9 * UM))
confere "o Comitê Gestor recebeu de IBS" "$(diferenca "$F0" cgibs)" $((1 * UM))
echo "  créditos da confecção: $(creditos confeccao)"

echo
echo "== 2. A confecção vende 2.000 TREAL de camisetas à loja; o crédito dela abate o imposto"
F0=$(foto confeccao rfb cgibs)
# O crédito que a confecção tem agora abate até 18 de CBS e 2 de IBS (num grafo novo, 9 e 1).
CRED=$(ler apuracao.creditos --empresa "${G[confeccao]}")
CC=$(jq -r '.cbs | tonumber' <<<"$CRED")
CI=$(jq -r '.ibs | tonumber' <<<"$CRED")
COMP_CBS=$((CC < 18 * UM ? CC : 18 * UM))
COMP_IBS=$((CI < 2 * UM ? CI : 2 * UM))
emitir confeccao loja 2000 Padrao
CAMISETAS=$ID
mostra "$CAMISETAS"
tx loja racha.pagar --id "$CAMISETAS" --quantia $((2020 * UM))
tx psp racha.liquidar --id "$CAMISETAS"
confere "a confecção recebeu (2.000 + $(treal $((COMP_CBS + COMP_IBS))) compensados)" "$(diferenca "$F0" confeccao)" $((2000 * UM + COMP_CBS + COMP_IBS))
confere "a Receita recebeu de CBS (18 - $(treal "$COMP_CBS") de crédito)" "$(diferenca "$F0" rfb)" $((18 * UM - COMP_CBS))
confere "o Comitê Gestor recebeu de IBS (2 - $(treal "$COMP_IBS") de crédito)" "$(diferenca "$F0" cgibs)" $((2 * UM - COMP_IBS))
echo "  créditos da confecção: $(creditos confeccao); da loja: $(creditos loja)"

echo
echo "== 3a. Pagamento que falha na rede: a loja assina, e o emissor a suspende antes do envio"
emitir fiacao loja 300 Padrao
FALHA=$ID
# A transação é montada, simulada (passa) e assinada agora, e enviada depois que o emissor
# suspende a loja no TREAL (AUTH_REVOCABLE: por exemplo, uma ordem de bloqueio). O ctg invoke
# só envia o que a simulação aprova, então este passo usa o Stellar CLI direto.
XDR=$(stellar contract invoke --id "$RACHA" --source loja "${REDE[@]}" --build-only -- pagar --id "$FALHA" --quantia $((303 * UM)))
XDR=$(stellar tx simulate --source loja "${REDE[@]}" "$XDR" 2>/dev/null)
XDR=$(stellar tx sign --sign-with-key loja "${REDE[@]}" "$XDR" 2>/dev/null)
echo "  ✓ loja assinou o pagamento de 303 TREAL (ainda não enviado)"
stellar tx new set-trustline-flags --source emissor --trustor loja --asset "TREAL:${G[emissor]}" --clear-authorize "${REDE[@]}" >/dev/null 2>&1
echo "  … o emissor suspende a loja no TREAL"
H=$(stellar tx hash "${REDE[@]}" "$XDR" 2>/dev/null)
if stellar tx send "${REDE[@]}" "$XDR" >/dev/null 2>&1; then
  echo "  ✗ o pagamento deveria ter falhado"
  exit 1
fi
OK=""
for ((i = 0; i < 10; i++)); do
  read -r OK TAXA <<<"$(curl -s "$HORIZON/transactions/$H" | jq -r '"\(.successful) \(.fee_charged)"')"
  [[ $OK == false ]] && break
  sleep 2
done
[[ $OK == false ]] || { echo "  ✗ a transação $H não aparece como falha na rede"; exit 1; }
printf '%s\t%s\t%s\t%s\n' "racha.pagar (falhou na rede)" loja "$H" "$TAXA" >>"$TAXAS"
echo "    https://stellar.expert/explorer/testnet/tx/$H" >>"$EVID/links.txt"
echo "  ✓ falhou na rede (PagamentoRecusado), com a taxa cobrada ($TAXA stroops)   tx ${H:0:8}…"
mostra "$FALHA"
stellar tx new set-trustline-flags --source emissor --trustor loja --asset "TREAL:${G[emissor]}" --set-authorize "${REDE[@]}" >/dev/null 2>&1
echo "  … o emissor libera a loja de novo"
tx fiacao racha.cancelar --id "$FALHA" --quem "${G[fiacao]}"

echo "== 3b. Nota cancelada com pagamento parcial: o comprador recebe de volta"
F0=$(foto confeccao)
emitir fiacao confeccao 500 Padrao
NOTA=$ID
tx confeccao racha.pagar --id "$NOTA" --quantia $((200 * UM))
mostra "$NOTA"
tx fiacao racha.cancelar --id "$NOTA" --quem "${G[fiacao]}"
mostra "$NOTA"
confere "a confecção terminou com o mesmo saldo" "$(diferenca "$F0" confeccao)" 0

echo
echo "== 3c. Fornecedor ainda não autorizado pelo emissor: a liquidação espera"
F0=$(foto atacado rfb cgibs)
emitir atacado loja 300 Padrao
LOTE=$ID
tx loja racha.pagar --id "$LOTE" --quantia $((303 * UM))
recusa psp racha.liquidar --id "$LOTE"
mostra "$LOTE"
echo "    o roteador guarda $(treal "$(saldo "$RACHA")") TREAL"
echo "  … o emissor autoriza o atacado no TREAL"
stellar tx new set-trustline-flags --source emissor --trustor atacado --asset "TREAL:${G[emissor]}" --set-authorize "${REDE[@]}" >/dev/null 2>&1
tx psp racha.liquidar --id "$LOTE"
confere "o atacado recebeu" "$(diferenca "$F0" atacado)" $((300 * UM))
confere "a Receita recebeu de CBS" "$(diferenca "$F0" rfb)" $((27 * UM / 10))
confere "o Comitê Gestor recebeu de IBS" "$(diferenca "$F0" cgibs)" $((3 * UM / 10))

echo
echo "== 4. Virada para 2027: ctg upgrade no contrato de regras, assinado pelo fisco"
emitir fiacao confeccao 1000 Padrao
ANTES=$ID
H=$(sha256sum target/versions/v2/regras.wasm | cut -c1-64)
RACHA_VIGENCIA=2027 npx ctg upgrade regras "${REDE[@]}" --source fisco --expected-hash "$H" --generate 2>&1 |
  grep -E "Upgrade complete|Error|Hint" | sed 's/^/  /'
[[ $(ler regras.vigencia) == 2027 ]] || { echo "  ✗ as regras não viraram para 2027"; exit 1; }
echo "  alíquotas vigentes: $(ler regras.vigencia); padrão $(ler regras.aliquotas --categoria Padrao)"
emitir fiacao confeccao 1000 Padrao
DEPOIS=$ID
mostra "$ANTES"
mostra "$DEPOIS"
tx fiacao racha.cancelar --id "$ANTES" --quem "${G[fiacao]}"
tx fiacao racha.cancelar --id "$DEPOIS" --quem "${G[fiacao]}"

echo
echo "Créditos finais: confecção $(creditos confeccao); loja $(creditos loja)"
echo "Roteador sem dinheiro parado: $(treal "$(saldo "$RACHA")") TREAL"
echo "DEMO_OK"
