#!/usr/bin/env bash
# Renova o prazo de vida de tudo o que o Racha usa na rede, pago pelo PSP (o roteador), pelo fisco
# (regras e apuração) e pelo emissor do TREAL, e não pelos clientes: as operações de emitir,
# pagar, liquidar e cancelar não renovam o contrato.
#   1. Os três contratos, pela função renovar de cada um: a instância e, com ela, o código WASM;
#      e a autorização do roteador na apuração, que cada liquidação renova, mas que, sem
#      liquidação por um tempo, iria ao arquivo.
#   2. O TREAL: a instância do contrato do ativo (SAC), que o próprio SAC só estende por 7 dias a
#      cada uso, e o saldo do roteador nele.
#   3. As cobranças com dinheiro dentro (parciais e quitadas) e o índice da nota de cada uma: o
#      dinheiro fica no roteador até a liquidação ou o cancelamento, e a cobrança não pode ir ao
#      arquivo enquanto isso. As outras não são renovadas: a liquidada e a cancelada acabaram, e a
#      aberta sem pagamento tem os 60 dias que quem a emitiu pagou (e cada operação nela renova);
#      se for ao arquivo, quem a tocar depois paga a restauração, que a simulação põe na mesma
#      transação. Assim, cobranças emitidas aos montes não custam aluguel ao PSP.
#      As cobranças são lidas direto do livro-razão, 100 por consulta (stellar ledger entry
#      fetch), sem simular nada: 10 mil cobranças são 100 consultas. Uma que não está mais no
#      livro, ou que já foi ao arquivo sem dinheiro dentro, só entra na contagem.
# Cada entrada só é renovada quando faltam menos de 30 dias, e então vai a 60
# (RACHA_RENOVAR_ABAIXO_DE_DIAS muda os 30, para testar a renovação sem esperar). Rode toda semana:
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
ABAIXO_DE_DIAS=${RACHA_RENOVAR_ABAIXO_DE_DIAS:-30}
[[ $ABAIXO_DE_DIAS =~ ^[0-9]+$ ]] || { echo "  ✗ RACHA_RENOVAR_ABAIXO_DE_DIAS não é um número de dias" >&2; exit 1; }
ABAIXO_DE=$((ABAIXO_DE_DIAS * DIA))
ATE=$((60 * DIA))
contrato() { jq -r --arg c "$1" '.networks.testnet.contracts[$c].contractId' caatinga.artifacts.json; }
RACHA=$(contrato racha)
SAC=$(jq -r .ativo racha.testnet.json)
PSP=${RACHA_RENOVA_COM:-psp}

# Uma entrada que não se renova (arquivada, ou a renovação falhou) não para o job: as outras
# seguem, e ele sai com erro no fim, com a lista.
falhas=()
falhou() {
  echo "  ✗ $1" >&2
  falhas+=("$1")
}

# Mostra a transação enviada e a taxa cobrada, lida no Horizon: enviada <descrição> <saída do CLI>.
enviada() {
  local h taxa=""
  h=$(grep -oE 'Signing transaction: [0-9a-f]{64}' <<<"$2" | grep -oE '[0-9a-f]{64}' || true)
  [[ -n $h ]] || { falhou "$1: a transação não foi enviada"; return 0; }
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
  [[ -n $falta ]] || { falhou "$desc: a entrada não está na rede"; return 0; }
  ((falta >= 0)) || { falhou "$desc: arquivada (restaure com stellar contract restore --id $id${k:+ --key-xdr $k})"; return 0; }
  if ((falta >= ABAIXO_DE)); then
    echo "  $desc: faltam $((falta / DIA)) dias, nada a fazer"
    return
  fi
  if [[ -n $k ]]; then
    saida=$(stellar contract extend --id "$id" --key-xdr "$k" --ledgers-to-extend "$ATE" --source "$quem" --network testnet 2>&1) ||
      { falhou "$desc: $saida"; return 0; }
  else
    saida=$(stellar contract extend --id "$id" --ledgers-to-extend "$ATE" --source "$quem" --network testnet 2>&1) ||
      { falhou "$desc: $saida"; return 0; }
  fi
  enviada "$desc ($quem): faltavam $((falta / DIA)) dias, renovada até 60" "$saida"
}

echo "1. Contratos (função renovar)"
for par in racha:psp apuracao:fisco regras:fisco; do
  c=${par%%:*}
  quem=${RACHA_RENOVA_COM:-${par##*:}}
  if saida=$(stellar contract invoke --id "$(contrato "$c")" --source "$quem" --network testnet --send=yes -- renovar 2>&1); then
    enviada "$c ($quem): renovar enviado" "$saida"
  else
    falhou "$c: $saida"
  fi
done

psp='{"vec":[{"symbol":"Psp"},{"address":"'"$RACHA"'"}]}'
renova "autorização do roteador na apuração" "$PSP" "$(contrato apuracao)" "$(chave "$psp")"

echo "2. TREAL (SAC)"
renova "instância do SAC" "${RACHA_RENOVA_COM:-emissor}" "$SAC"
saldo='{"vec":[{"symbol":"Balance"},{"address":"'"$RACHA"'"}]}'
renova "saldo do roteador no SAC" "$PSP" "$SAC" "$(chave "$saldo")"

echo "3. Cobranças com dinheiro dentro"
ultima=$(stellar contract invoke --id "$RACHA" --source "$PSP" --network testnet --send=no -- ultima 2>/dev/null)
[[ $ultima =~ ^[0-9]+$ ]] || { echo "  ✗ não consegui ler a última cobrança" >&2; exit 1; }
LOTE=100
lidas=0 com_dinheiro=0 arquivadas=0
for ((inicio = 1; inicio <= ultima; inicio += LOTE)); do
  jsons=()
  for ((i = inicio; i <= ultima && i < inicio + LOTE; i++)); do
    jsons+=('{"vec":[{"symbol":"Cobranca"},{"u64":"'"$i"'"}]}')
  done
  chaves=()
  while read -r k; do chaves+=(--key-xdr "$k"); done < <(stellar xdr encode --type ScVal "${jsons[@]}")
  ((${#chaves[@]} == 2 * ${#jsons[@]})) || { echo "  ✗ não consegui montar as chaves das cobranças" >&2; exit 1; }
  # Uma linha por cobrança no livro: id, estado, pago, fornecedor, nota e dias de vida (negativo
  # se já foi ao arquivo).
  linhas=$(stellar ledger entry fetch contract-data --contract "$RACHA" "${chaves[@]}" --network testnet |
    jq -r '.latestLedger as $l | (.entries // [])[] | .val.contract_data as $d |
      ($d.val.map | map({(.key.symbol): .val}) | add) as $c |
      [$d.key.vec[1].u64, $c.estado.vec[0].symbol, $c.pago.i128, $c.fornecedor.address, $c.nfe.bytes,
       (.liveUntilLedgerSeq - $l)] | @tsv')
  # (A lista vai pelo descritor 3: os comandos de dentro do laço não leem dela.)
  while IFS=$'\t' read -r id estado pago forn nfe falta <&3; do
    [[ -n $id ]] || continue
    lidas=$((lidas + 1))
    ((falta >= 0)) || arquivadas=$((arquivadas + 1))
    case $estado in
      Aberta | Parcial | Quitada) ;;
      *) continue ;;
    esac
    [[ $pago != 0 ]] || continue
    com_dinheiro=$((com_dinheiro + 1))
    cobranca='{"vec":[{"symbol":"Cobranca"},{"u64":"'"$id"'"}]}'
    nota='{"vec":[{"symbol":"Nfe"},{"address":"'"$forn"'"},{"bytes":"'"$nfe"'"}]}'
    renova "cobrança $id ($estado, $(awk -v p="$pago" 'BEGIN { printf "%.2f", p / 1e7 }') TREAL dentro)" "$PSP" "$RACHA" "$(chave "$cobranca")"
    renova "nota da cobrança $id" "$PSP" "$RACHA" "$(chave "$nota")"
  done 3<<<"$linhas"
done
echo "  $com_dinheiro com dinheiro dentro entre as $ultima cobranças; $lidas no livro-razão, $arquivadas delas já no arquivo"
echo "  (as liquidadas, as canceladas e as abertas sem pagamento não são renovadas; as que não estão no livro também não)"
if ((${#falhas[@]} > 0)); then
  echo "${#falhas[@]} entrada(s) sem renovação:" >&2
  printf '  %s\n' "${falhas[@]}" >&2
  exit 1
fi
