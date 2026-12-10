#!/usr/bin/env bash
# Renova o prazo de vida de tudo o que o Racha usa na rede, pago pelo PSP (o roteador), pelo fisco
# (regras e apuração) e pelo emissor do TREAL, e não pelos clientes: as operações de emitir,
# pagar, liquidar e cancelar não renovam o contrato.
#   1. Os três contratos, pela função renovar de cada um: a instância e, com ela, o código WASM.
#   2. O TREAL: a instância do contrato do ativo (SAC), que o próprio SAC só estende por 7 dias a
#      cada uso, e o saldo do roteador nele.
#   3. As cobranças vivas (abertas, parciais e quitadas) e o índice da nota de cada uma: uma
#      cobrança nasce com 60 dias de vida e pode vencer em até 180, e não pode ir ao arquivo antes
#      de ser paga, liquidada ou cancelada (senão quem a usasse pagaria a restauração).
# Cada entrada só é renovada quando faltam menos de 30 dias, e então vai a 60. Rode toda semana:
# o workflow .github/workflows/renovar.yml faz isso às segundas, com uma conta descartável
# (RACHA_RENOVA_COM), porque nada disso exige a assinatura de ninguém; fora do GitHub, qualquer
# agendador (um cron) serve.
#
# Fora do Caatinga: o ctg invoke não envia uma transação que a simulação considera só leitura, e
# estender o prazo de vida não grava dado nenhum; ele não tem a opção --send=yes do Stellar CLI
# nem estende entradas soltas, como as do SAC e as das cobranças (FRICTION_LOG.md, item 14). Por
# isso tudo vai pelo Stellar CLI.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa stellar jq curl
HORIZON=https://horizon-testnet.stellar.org
DIA=17280 # ledgers de 5 segundos
ABAIXO_DE=$((30 * DIA))
ATE=$((60 * DIA))
contrato() { jq -r --arg c "$1" '.networks.testnet.contracts[$c].contractId' caatinga.artifacts.json; }
RACHA=$(contrato racha)
SAC=$(jq -r .ativo racha.testnet.json)
PSP=${RACHA_RENOVA_COM:-psp}

# Mostra a transação enviada e a taxa cobrada, lida no Horizon: enviada <descrição> <saída do CLI>.
enviada() {
  local h taxa=""
  h=$(grep -oE 'Signing transaction: [0-9a-f]{64}' <<<"$2" | grep -oE '[0-9a-f]{64}' || true)
  [[ -n $h ]] || { echo "  ✗ $1: a transação não foi enviada" >&2; exit 1; }
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    taxa=$(curl -fsS "$HORIZON/transactions/$h" 2>/dev/null | jq -r '.fee_charged // empty' || true)
    [[ -n $taxa ]] && break
    sleep 3
  done
  echo "  $1: tx ${h:0:12}…, taxa ${taxa:-?} stroops"
  echo "    https://stellar.expert/explorer/testnet/tx/$h"
}

# Chave de armazenamento em XDR, a partir do ScVal em JSON (montado antes numa variável: o bash 3.2
# não trata bem aspas escapadas dentro de $(...)).
chave() { stellar xdr encode --type ScVal <<<"$1"; }

# Renova uma entrada de um contrato se faltam menos de 30 dias:
# renova <descrição> <quem paga> <contrato> [chave em XDR] (sem chave, a instância do contrato).
renova() {
  local desc=$1 quem=$2 id=$3 k=${4:-} falta saida
  if [[ $# -ge 4 && -z $k ]]; then
    echo "  ✗ $desc: chave inválida" >&2
    exit 1
  fi
  if [[ -n $k ]]; then
    falta=$(stellar ledger entry fetch contract-data --contract "$id" --key-xdr "$k" --network testnet 2>/dev/null |
      jq -r 'if (.entries | length) > 0 then .entries[0].liveUntilLedgerSeq - .latestLedger else empty end')
  else
    falta=$(stellar ledger entry fetch contract-data --contract "$id" --instance --network testnet 2>/dev/null |
      jq -r 'if (.entries | length) > 0 then .entries[0].liveUntilLedgerSeq - .latestLedger else empty end')
  fi
  [[ -n $falta ]] || { echo "  ✗ $desc: a entrada não está na rede" >&2; exit 1; }
  ((falta >= 0)) || { echo "  ✗ $desc: arquivada (restaure com stellar contract restore)" >&2; exit 1; }
  if ((falta >= ABAIXO_DE)); then
    echo "  $desc: faltam $((falta / DIA)) dias, nada a fazer"
    return
  fi
  if [[ -n $k ]]; then
    saida=$(stellar contract extend --id "$id" --key-xdr "$k" --ledgers-to-extend "$ATE" --source "$quem" --network testnet 2>&1) ||
      { echo "  ✗ $desc: $saida" >&2; exit 1; }
  else
    saida=$(stellar contract extend --id "$id" --ledgers-to-extend "$ATE" --source "$quem" --network testnet 2>&1) ||
      { echo "  ✗ $desc: $saida" >&2; exit 1; }
  fi
  enviada "$desc ($quem): faltavam $((falta / DIA)) dias, renovada até 60" "$saida"
}

echo "1. Contratos (função renovar)"
for par in racha:psp apuracao:fisco regras:fisco; do
  c=${par%%:*}
  quem=${RACHA_RENOVA_COM:-${par##*:}}
  saida=$(stellar contract invoke --id "$(contrato "$c")" --source "$quem" --network testnet --send=yes -- renovar 2>&1) ||
    { echo "  ✗ $c: $saida" >&2; exit 1; }
  enviada "$c ($quem): renovar enviado" "$saida"
done

echo "2. TREAL (SAC)"
renova "instância do SAC" "${RACHA_RENOVA_COM:-emissor}" "$SAC"
saldo='{"vec":[{"symbol":"Balance"},{"address":"'"$RACHA"'"}]}'
renova "saldo do roteador no SAC" "$PSP" "$SAC" "$(chave "$saldo")"

echo "3. Cobranças vivas"
ultima=$(stellar contract invoke --id "$RACHA" --source "$PSP" --network testnet -- ultima 2>/dev/null)
vivas=0
nao_lidas=""
for ((i = 1; i <= ultima; i++)); do
  c=$(stellar contract invoke --id "$RACHA" --source "$PSP" --network testnet -- cobranca --id "$i" 2>/dev/null || echo null)
  if [[ $c == null ]]; then
    nao_lidas="$nao_lidas $i"
    continue
  fi
  estado=$(jq -r .estado <<<"$c")
  case $estado in
    Aberta | Parcial | Quitada) ;;
    *) continue ;;
  esac
  vivas=$((vivas + 1))
  forn=$(jq -r .fornecedor <<<"$c")
  nfe=$(jq -r .nfe <<<"$c")
  cobranca='{"vec":[{"symbol":"Cobranca"},{"u64":"'"$i"'"}]}'
  nota='{"vec":[{"symbol":"Nfe"},{"address":"'"$forn"'"},{"bytes":"'"$nfe"'"}]}'
  renova "cobrança $i ($estado)" "$PSP" "$RACHA" "$(chave "$cobranca")"
  renova "nota da cobrança $i" "$PSP" "$RACHA" "$(chave "$nota")"
done
echo "  $vivas viva(s) entre as $ultima cobranças (as liquidadas e as canceladas não precisam de renovação)"
if [[ -n $nao_lidas ]]; then
  echo "  ✗ cobranças que não se leem (arquivadas?):$nao_lidas" >&2
  exit 1
fi
