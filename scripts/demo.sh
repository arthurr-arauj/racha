#!/usr/bin/env bash
# Demonstração do Racha na testnet, de ponta a ponta, pelo Caatinga (ctg invoke, ctg read e
# ctg upgrade). Rode depois de scripts/implantar.sh.
#
#   1. A fiação vende fio à confecção: a confecção paga em duas partes e a liquidação divide
#      o dinheiro entre a fiação, a Receita (CBS) e o Comitê Gestor (IBS).
#   2. A confecção vende camisetas à loja: o crédito que ela ganhou na compra do fio abate
#      parte do imposto, e só o resto vai ao Fisco.
#   3. Falhas e estados parciais: um pagamento que falha na rede (assinado e enviado depois que
#      o emissor suspendeu quem paga), nota cancelada com devolução e cobrada de novo (só igual),
#      e fornecedor ainda não autorizado pelo emissor do TREAL (a liquidação espera e se repete).
#   4. Virada para 2027: ctg upgrade acrescenta 2027 à tabela das regras; uma nota de 2026
#      (mista: itens na alíquota padrão e da cesta básica) cobrada depois usa as de 2026.
# No fim, o script confere os saldos e os créditos e grava as taxas cobradas em
# docs/evidencias/demo/taxas.tsv. Roda no bash 3.2 (macOS) ou mais novo.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa jq curl npx stellar awk
REDE=(--network testnet)
HORIZON=https://horizon-testnet.stellar.org
UM=10000000
ATIVO=$(jq -r .ativo racha.testnet.json)
EVID=docs/evidencias/demo
mkdir -p "$EVID"
TAXAS=$EVID/taxas.tsv
printf 'operacao\tconta\thash\ttaxa_cobrada_stroops\n' > "$TAXAS"
: > "$EVID/links.txt"

# Endereço G de cada conta de teste, em variáveis G_<conta> (sem arrays associativos, que o
# bash 3.2 não tem).
for c in fiacao confeccao loja atacado rfb cgibs emissor psp; do
  printf -v "G_$c" '%s' "$(stellar keys address "$c")"
done
g() {
  local v="G_$1"
  printf '%s' "${!v}"
}
RACHA=$(jq -r .networks.testnet.contracts.racha.contractId caatinga.artifacts.json)

# Valores em stroops mostrados em TREAL, com duas casas.
treal() { awk -v v="$1" -v u="$UM" 'BEGIN { printf "%.2f", v / u }'; }

# Hash e taxa da transação mais nova de uma conta, no Horizon (com nova tentativa se ele não
# responder).
ultima_tx() {
  local i r
  for ((i = 0; i < 5; i++)); do
    if r=$(curl -fsS "$HORIZON/accounts/$(g "$1")/transactions?order=desc&limit=1" 2>/dev/null |
      jq -er '._embedded.records[0] | "\(.hash) \(.fee_charged)"'); then
      echo "$r"
      return
    fi
    sleep 2
  done
  echo "  ✗ o Horizon não respondeu" >&2
  exit 1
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
  for ((i = 0; i < 30; i++)); do
    read -r h taxa <<<"$(ultima_tx "$quem")"
    [[ -n $h && $h != "$antes" ]] && break
    sleep 2
  done
  # Sem a transação nova no Horizon, nada de registrar a anterior no lugar dela.
  if [[ -z $h || $h == "$antes" ]]; then
    echo "  ✗ a transação de $alvo não apareceu no Horizon em 60 s" >&2
    exit 1
  fi
  printf '%s\t%s\t%s\t%s\n' "$alvo" "$quem" "$h" "$taxa" >>"$TAXAS"
  echo "  ✓ $quem: $alvo${RET:+ → $RET}   tx ${h:0:8}…"
  echo "    https://stellar.expert/explorer/testnet/tx/$h" >>"$EVID/links.txt"
}

# Nome de cada erro do contrato racha.
erro() {
  case $1 in
    1) echo ValorInvalido ;; 2) echo NfeRepetida ;; 3) echo CobrancaInexistente ;; 4) echo EstadoInvalido ;;
    5) echo AcimaDoTotal ;; 6) echo NaoAutorizado ;; 7) echo AntesDoVencimento ;; 8) echo MesmaEmpresa ;;
    9) echo VencimentoPassado ;; 10) echo PagamentoRecusado ;; 11) echo TransferenciaRecusada ;;
    12) echo ApuracaoRecusou ;; 13) echo LiquidacaoNoPrazo ;; 14) echo VencimentoDistante ;;
    15) echo CobrancaDiferente ;; 16) echo ImpostoDivergente ;; 17) echo EmissaoForaDoPrazo ;;
    18) echo AnoSemAliquota ;; 19) echo RegrasRecusaram ;; 20) echo NotaDiferente ;; 21) echo FusoInvalido ;;
  esac
}

# Uma transação que tem de ser recusada com um erro certo do contrato: mostra o erro, e para se
# vier outro (uma falha do RPC, ou outra recusa, não passa como a esperada).
recusa() {
  local esperado=$1 quem=$2 alvo=$3
  shift 3
  local out cod
  if out=$(npx ctg invoke "$alvo" "${REDE[@]}" --source "$quem" --no-resolve-aliases -- "$@" 2>&1); then
    echo "  ✗ $alvo deveria ter sido recusado"
    exit 1
  fi
  cod=$(grep -oE 'Error\(Contract, #[0-9]+\)' <<<"$out" | head -1 | grep -oE '[0-9]+' || true)
  if [[ -z $cod || $(erro "$cod") != "$esperado" ]]; then
    echo "  ✗ $alvo: esperava $esperado, veio ${cod:+#$cod }$(erro "$cod")"
    tail -5 <<<"$out"
    exit 1
  fi
  echo "  ✓ recusado: $quem: $alvo → Error(Contract, #$cod) $(erro "$cod")"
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
creditos() { ler apuracao.creditos --empresa "$(g "$1")" | jq -r '"CBS \(.cbs|tonumber/1e7) e IBS \(.ibs|tonumber/1e7)"'; }
cobranca() { ler racha.cobranca --id "$1"; }
mostra() {
  cobranca "$1" | jq -r --argjson u $UM --arg id "$1" '"    cobrança \($id): \(.estado), valor \(.valor|tonumber/$u), CBS \(.cbs|tonumber/$u), IBS \(.ibs|tonumber/$u), total \(.total|tonumber/$u), pago \(.pago|tonumber/$u), alíquotas de \(.vigencia)"'
}
# Imposto destacado num item da NF-e: o valor do item vezes a alíquota (em partes por milhão),
# arredondado ao centavo, como na nota. O roteador confere cada item com as alíquotas do ano da
# nota (no máximo meio centavo de diferença).
destacado() {
  local centavos=$((($1 * $2 + 50000000000) / 100000000000))
  echo $((centavos * 100000))
}
# Dígito verificador módulo 11, com pesos de 2 a 9 da direita para a esquerda (o da chave de
# acesso da NF-e e os dois do CNPJ): resto 0 ou 1 dá 0.
modulo11() {
  local d=$1 soma=0 peso=2 i resto
  for ((i = ${#d} - 1; i >= 0; i--)); do
    soma=$((soma + ${d:i:1} * peso))
    peso=$((peso == 9 ? 2 : peso + 1))
  done
  resto=$((soma % 11))
  echo $((resto < 2 ? 0 : 11 - resto))
}
# CNPJ fictício de uma conta da demonstração: a raiz sai do nome, a filial é 0001.
cnpj() {
  local c
  c=$(printf '%08d0001' $(($(cksum <<<"$1" | cut -d' ' -f1) % 100000000)))
  c=$c$(modulo11 "$c")
  echo "$c$(modulo11 "$c")"
}
# Chave de acesso de uma NF-e de teste, com os 44 dígitos do leiaute: UF 35 (São Paulo), ano e
# mês da emissão, CNPJ do fornecedor, modelo 55, série 1, número da nota, forma de emissão 1,
# código numérico e dígito verificador. Número e código são sorteados: única a cada chamada.
chave_de_acesso() {
  local c
  c=$(printf '35%s%s55001%09d1%08d' "$(TZ=America/Sao_Paulo date -d "@$2" +%y%m 2>/dev/null || TZ=America/Sao_Paulo date -r "$2" +%y%m)" \
    "$(cnpj "$1")" $(((RANDOM * 32768 + RANDOM) % 1000000000)) $(((RANDOM * 32768 + RANDOM) % 100000000)))
  echo "$c$(modulo11 "$c")"
}
# As notas da demonstração são de São Paulo: fuso 3 (horas atrás do UTC, como no dhEmi da NF-e),
# e o ano delas é o de agora nesse fuso.
FUSO=3
ANO=$(TZ=America/Sao_Paulo date +%Y)
# linha <categoria> <valor de cada item, em TREAL> [itens]: uma linha da nota, em JSON, com a CBS,
# o IBS estadual e o IBS municipal destacados em cada item pelas alíquotas do ano da nota.
linha() {
  local cat=$1 v=$(($2 * UM)) itens=${3:-1} aliq
  aliq=$(ler regras.aliquotas --categoria "$cat" --ano "$ANO")
  printf '{"categoria":"%s","valor_item":"%s","itens":%s,"cbs_item":"%s","ibs_uf_item":"%s","ibs_mun_item":"%s"}' \
    "$cat" "$v" "$itens" "$(destacado "$v" "$(jq -r .cbs_ppm <<<"$aliq")")" \
    "$(destacado "$v" "$(jq -r .ibs_uf_ppm <<<"$aliq")")" "$(destacado "$v" "$(jq -r .ibs_mun_ppm <<<"$aliq")")"
}
# emitir_nota <fornecedor> <comprador> <linhas em JSON> [hash da nota] [emissão]: a nota foi emitida
# há um minuto (ou na data dada, ao cobrar de novo uma nota cancelada); deixa o número em ID, a nota
# em NFE e a emissão em EMISSAO, e guarda o fornecedor e a nota de cada cobrança (FORN_<id>,
# NFE_<id>) para o pagar.
emitir_nota() {
  local forn=$1 comp=$2 linhas=$3 chave
  EMISSAO=${5:-$(($(date +%s) - 60))}
  # A nota, no contrato, é o SHA-256 da chave de acesso (CONFORMIDADE.md).
  if [[ -n ${4:-} ]]; then
    NFE=$4
  else
    chave=$(chave_de_acesso "$forn" "$EMISSAO")
    NFE=$(printf '%s' "$chave" | sha256)
    echo "  … NF-e $chave"
  fi
  tx "$forn" racha.emitir --fornecedor "$(g "$forn")" --comprador "$(g "$comp")" --nfe "$NFE" \
    --emissao "$EMISSAO" --fuso "$FUSO" --vencimento $(($(date +%s) + 86400)) --linhas "$linhas"
  ID=$RET
  printf -v "FORN_$ID" '%s' "$(g "$forn")"
  printf -v "NFE_$ID" '%s' "$NFE"
}
# emitir <fornecedor> <comprador> <valor> <categoria> [hash da nota] [emissão]: nota de um item.
emitir() { emitir_nota "$1" "$2" "[$(linha "$4" "$3")]" "${5:-}" "${6:-}"; }
# pagar <comprador> <cobrança> <quantia>: o comprador informa também o fornecedor e a nota, e a
# assinatura dele diz a quem e o que está pagando.
pagar() {
  local f="FORN_$2" n="NFE_$2"
  tx "$1" racha.pagar --id "$2" --fornecedor "${!f}" --nfe "${!n}" --quantia "$3"
}
foto() { for c in "$@"; do echo "${c}:$(saldo "$(g "$c")")"; done; }
diferenca() { # diferenca <antes> <conta>: quanto a conta ganhou desde a foto
  local antes depois
  antes=$(grep "^$2:" <<<"$1" | cut -d: -f2)
  depois=$(saldo "$(g "$2")")
  echo $((depois - antes))
}
confere() { # confere <descrição> <obtido> <esperado>
  if [[ $2 == "$3" ]]; then echo "  ✓ $1: $(treal "$2") TREAL"; else
    echo "  ✗ $1: $(treal "$2"), esperado $(treal "$3")"
    exit 1
  fi
}
# confere_ctg <descrição> <texto esperado> <alvo> [args]: a conferência fica com o Caatinga
# (ctg read --expect, com o matcher "contains" sobre a resposta do contrato).
confere_ctg() {
  local desc=$1 texto=$2 alvo=$3 esperado out i
  shift 3
  # sed, e não ${texto//...}: a barra invertida na troca muda entre o bash 3.2 e o 5.
  # shellcheck disable=SC2001
  esperado=$(printf '{"matcher":"contains","value":"%s"}' "$(sed 's/"/\\"/g' <<<"$texto")")
  for ((i = 0; i < 3; i++)); do
    if out=$(npx ctg read "$alvo" "${REDE[@]}" --source psp --no-resolve-aliases --expect "$esperado" -- "$@" 2>&1); then
      echo "  ✓ $desc (ctg read --expect)"
      return
    fi
    grep -q "Expected contains" <<<"$out" && break
    sleep 3
  done
  echo "  ✗ $desc: o Caatinga não achou $texto na resposta de $alvo"
  exit 1
}
confere_aliquotas() { # confere_aliquotas <cobrança> <ano> <CBS esperada, em stroops>
  confere_ctg "cobrança $1: alíquotas de $2" "\"vigencia\":$2" racha.cobranca --id "$1"
  confere_ctg "cobrança $1: CBS de $(treal "$3") TREAL" "\"cbs\":\"$3\"" racha.cobranca --id "$1"
}

echo "Racha na testnet: roteador $RACHA, TREAL $ATIVO (bash $BASH_VERSION, $(date -u +%Y-%m-%dT%H:%MZ))"
# Preparação. A tabela das regras precisa ter o ano das notas de hoje: em 2026, a demonstração
# volta as regras a 2026 (para mostrar a virada no passo 4); em 2027, garante a tabela que tem
# 2027. Depois de 2027, falta a tabela do ano (a v2 vai até 2027). O atacado volta a ficar sem
# autorização e a loja volta a ter (se uma execução anterior parou com ela suspensa, no passo 3a).
VIG=$(ler regras.vigencia)
if ((ANO > 2027)); then
  echo "  ✗ as notas de hoje são de $ANO, e a tabela das regras vai até 2027: falta uma versão com $ANO" >&2
  exit 1
elif ((ANO == 2026 && VIG == 2027)); then
  echo "  (preparando: regras de volta a 2026, por ctg upgrade)"
  quieto env RACHA_VIGENCIA=2026 npx ctg upgrade regras "${REDE[@]}" --source fisco --expected-hash "$(sha256 target/versions/v1/regras.wasm)" --generate
elif ((VIG < ANO)); then
  echo "  (preparando: as notas de hoje são de $ANO; regras com a tabela de $ANO, por ctg upgrade)"
  quieto env RACHA_VIGENCIA=2027 npx ctg upgrade regras "${REDE[@]}" --source fisco --expected-hash "$(sha256 target/versions/v2/regras.wasm)" --generate
fi
quieto stellar tx new set-trustline-flags --source emissor --trustor atacado --asset "TREAL:$(g emissor)" --clear-authorize "${REDE[@]}"
quieto stellar tx new set-trustline-flags --source emissor --trustor loja --asset "TREAL:$(g emissor)" --set-authorize "${REDE[@]}"
# As empresas que compram começam com pelo menos 5.000 TREAL de teste.
for c in confeccao loja; do
  falta=$((5000 * UM - $(saldo "$(g "$c")")))
  if ((falta > 0)); then
    quieto stellar tx new payment --source emissor --destination "$c" --asset "TREAL:$(g emissor)" --amount "$falta" "${REDE[@]}"
    echo "  (preparando: $(treal "$falta") TREAL de teste para $c)"
  fi
done
ALIQ=$(ler regras.aliquotas --categoria Padrao --ano "$ANO")
echo "Tabela das regras até $(ler regras.vigencia); notas de $ANO, alíquota padrão $ALIQ"
# O imposto esperado em cada passo sai das alíquotas lidas na rede, para o ano das notas de hoje.
P_CBS=$(jq -r .cbs_ppm <<<"$ALIQ")
P_IBS_UF=$(jq -r .ibs_uf_ppm <<<"$ALIQ")
P_IBS_MUN=$(jq -r .ibs_mun_ppm <<<"$ALIQ")
cbs_de() { destacado $(($1 * UM)) "$P_CBS"; } # cbs_de <valor em TREAL>: a CBS de um item
ibs_de() { echo $(($(destacado $(($1 * UM)) "$P_IBS_UF") + $(destacado $(($1 * UM)) "$P_IBS_MUN"))); }
total_de() { cobranca "$1" | jq -r '.total | tonumber'; }
# Ponto de partida, para conferir no fim (num grafo que já rodou a demonstração, há créditos).
ROTEADOR0=$(saldo "$RACHA")
credito() { ler apuracao.creditos --empresa "$(g "$1")" | jq -r ".$2 | tonumber"; }
CONF_CBS0=$(credito confeccao cbs)
CONF_IBS0=$(credito confeccao ibs)
LOJA_CBS0=$(credito loja cbs)
LOJA_IBS0=$(credito loja ibs)

echo
echo "== 1. A fiação vende 1.000 TREAL de fio à confecção"
F0=$(foto fiacao rfb cgibs)
emitir fiacao confeccao 1000 Padrao
FIO=$ID
mostra "$FIO"
pagar confeccao "$FIO" $((600 * UM))
pagar confeccao "$FIO" $(($(total_de "$FIO") - 600 * UM))
tx psp racha.liquidar --id "$FIO"
confere "a fiação recebeu" "$(diferenca "$F0" fiacao)" $((1000 * UM))
confere_ctg "cobrança $FIO liquidada" '"estado":"Liquidada"' racha.cobranca --id "$FIO"
confere "a Receita recebeu de CBS" "$(diferenca "$F0" rfb)" "$(cbs_de 1000)"
confere "o Comitê Gestor recebeu de IBS" "$(diferenca "$F0" cgibs)" "$(ibs_de 1000)"
echo "  créditos da confecção: $(creditos confeccao)"

echo
echo "== 2. A confecção vende 2.000 TREAL de camisetas à loja; o crédito dela abate o imposto"
F0=$(foto confeccao rfb cgibs)
# O crédito que a confecção tem agora abate até o imposto da nota das camisetas.
CRED=$(ler apuracao.creditos --empresa "$(g confeccao)")
CC=$(jq -r '.cbs | tonumber' <<<"$CRED")
CI=$(jq -r '.ibs | tonumber' <<<"$CRED")
CBS2=$(cbs_de 2000)
IBS2=$(ibs_de 2000)
COMP_CBS=$((CC < CBS2 ? CC : CBS2))
COMP_IBS=$((CI < IBS2 ? CI : IBS2))
emitir confeccao loja 2000 Padrao
CAMISETAS=$ID
mostra "$CAMISETAS"
pagar loja "$CAMISETAS" "$(total_de "$CAMISETAS")"
tx psp racha.liquidar --id "$CAMISETAS"
confere "a confecção recebeu (2.000 + $(treal $((COMP_CBS + COMP_IBS))) compensados)" "$(diferenca "$F0" confeccao)" $((2000 * UM + COMP_CBS + COMP_IBS))
confere "a Receita recebeu de CBS ($(treal "$CBS2") - $(treal "$COMP_CBS") de crédito)" "$(diferenca "$F0" rfb)" $((CBS2 - COMP_CBS))
confere "o Comitê Gestor recebeu de IBS ($(treal "$IBS2") - $(treal "$COMP_IBS") de crédito)" "$(diferenca "$F0" cgibs)" $((IBS2 - COMP_IBS))
echo "  créditos da confecção: $(creditos confeccao); da loja: $(creditos loja)"

echo
echo "== 3a. Pagamento que falha na rede: a loja assina, e o emissor a suspende antes do envio"
emitir fiacao loja 300 Padrao
FALHA=$ID
# A transação é montada, simulada (passa) e assinada agora, e enviada depois que o emissor
# suspende a loja no TREAL (AUTH_REVOCABLE: por exemplo, uma ordem de bloqueio). O ctg invoke
# só envia o que a simulação aprova, então este passo usa o Stellar CLI direto.
F="NFE_$FALHA"
XDR=$(stellar contract invoke --id "$RACHA" --source loja "${REDE[@]}" --build-only -- pagar --id "$FALHA" --fornecedor "$(g fiacao)" --nfe "${!F}" --quantia "$(total_de "$FALHA")")
XDR=$(stellar tx simulate --source loja "${REDE[@]}" "$XDR" 2>/dev/null)
XDR=$(stellar tx sign --sign-with-key loja "${REDE[@]}" "$XDR" 2>/dev/null)
echo "  ✓ loja assinou o pagamento de $(treal "$(total_de "$FALHA")") TREAL (ainda não enviado)"
quieto stellar tx new set-trustline-flags --source emissor --trustor loja --asset "TREAL:$(g emissor)" --clear-authorize "${REDE[@]}"
echo "  … o emissor suspende a loja no TREAL"
H=$(stellar tx hash "${REDE[@]}" "$XDR" 2>/dev/null)
if stellar tx send "${REDE[@]}" "$XDR" >/dev/null 2>&1; then
  echo "  ✗ o pagamento deveria ter falhado"
  exit 1
fi
OK=""
for ((i = 0; i < 10; i++)); do
  read -r OK TAXA <<<"$(curl -s "$HORIZON/transactions/$H" | jq -r '"\(.successful) \(.fee_charged)"' || true)"
  [[ $OK == false ]] && break
  sleep 2
done
[[ $OK == false ]] || { echo "  ✗ a transação $H não aparece como falha na rede"; exit 1; }
# O erro do contrato vem do meta da transação: o último erro de contrato é o do roteador.
COD=$(stellar tx fetch meta --hash "$H" "${REDE[@]}" --output json 2>/dev/null |
  jq -r '[.. | objects | select(has("error")) | .error.contract? // empty] | last // empty')
[[ $COD == 10 ]] || { echo "  ✗ a transação $H falhou com o erro #${COD:-?}, esperado #10 (PagamentoRecusado)"; exit 1; }
printf '%s\t%s\t%s\t%s\n' "racha.pagar (falhou na rede)" loja "$H" "$TAXA" >>"$TAXAS"
echo "    https://stellar.expert/explorer/testnet/tx/$H" >>"$EVID/links.txt"
echo "  ✓ falhou na rede com o erro #$COD ($(erro "$COD")), lido do meta da transação, e a taxa cobrada ($TAXA stroops)   tx ${H:0:8}…"
mostra "$FALHA"
confere_ctg "cobrança $FALHA continua Aberta, sem nada pago" '"estado":"Aberta"' racha.cobranca --id "$FALHA"
quieto stellar tx new set-trustline-flags --source emissor --trustor loja --asset "TREAL:$(g emissor)" --set-authorize "${REDE[@]}"
echo "  … o emissor libera a loja de novo"
tx fiacao racha.cancelar --id "$FALHA" --quem "$(g fiacao)"

echo
echo "== 3b. Nota cancelada com pagamento parcial: o comprador recebe de volta, e a nota é cobrada de novo"
F0=$(foto confeccao)
emitir fiacao confeccao 500 Padrao
NOTA=$ID
NOTA_NFE=$NFE
NOTA_EMISSAO=$EMISSAO
pagar confeccao "$NOTA" $((200 * UM))
mostra "$NOTA"
tx fiacao racha.cancelar --id "$NOTA" --quem "$(g fiacao)"
mostra "$NOTA"
confere "a confecção terminou com o mesmo saldo" "$(diferenca "$F0" confeccao)" 0
echo "  … a mesma nota não volta com outro valor"
recusa NotaDiferente fiacao racha.emitir --fornecedor "$(g fiacao)" --comprador "$(g confeccao)" --nfe "$NOTA_NFE" \
  --emissao "$NOTA_EMISSAO" --fuso "$FUSO" --vencimento $(($(date +%s) + 86400)) --linhas "[$(linha Padrao 5000)]"
echo "  … a fiação cobra a mesma nota outra vez, igual (cobrança nova), e a confecção paga tudo"
F0=$(foto fiacao rfb cgibs)
emitir fiacao confeccao 500 Padrao "$NOTA_NFE" "$NOTA_EMISSAO"
DE_NOVO=$ID
mostra "$DE_NOVO"
pagar confeccao "$DE_NOVO" "$(total_de "$DE_NOVO")"
tx psp racha.liquidar --id "$DE_NOVO"
confere "a fiação recebeu" "$(diferenca "$F0" fiacao)" $((500 * UM))
confere "a Receita recebeu de CBS" "$(diferenca "$F0" rfb)" "$(cbs_de 500)"
confere "o Comitê Gestor recebeu de IBS" "$(diferenca "$F0" cgibs)" "$(ibs_de 500)"

echo
echo "== 3c. Fornecedor ainda não autorizado pelo emissor: a liquidação espera"
F0=$(foto atacado rfb cgibs)
emitir atacado loja 300 Padrao
LOTE=$ID
pagar loja "$LOTE" "$(total_de "$LOTE")"
recusa TransferenciaRecusada psp racha.liquidar --id "$LOTE"
mostra "$LOTE"
echo "    o roteador guarda $(treal "$(saldo "$RACHA")") TREAL"
echo "  … o emissor autoriza o atacado no TREAL"
quieto stellar tx new set-trustline-flags --source emissor --trustor atacado --asset "TREAL:$(g emissor)" --set-authorize "${REDE[@]}"
tx psp racha.liquidar --id "$LOTE"
confere "o atacado recebeu" "$(diferenca "$F0" atacado)" $((300 * UM))
confere "a Receita recebeu de CBS" "$(diferenca "$F0" rfb)" "$(cbs_de 300)"
confere "o Comitê Gestor recebeu de IBS" "$(diferenca "$F0" cgibs)" "$(ibs_de 300)"

echo
echo "== 4. Virada para 2027: ctg upgrade acrescenta o ano novo às regras, assinado pelo fisco"
H=$(sha256 target/versions/v2/regras.wasm)
RACHA_VIGENCIA=2027 npx ctg upgrade regras "${REDE[@]}" --source fisco --expected-hash "$H" --generate 2>&1 |
  grep -E "Upgrade complete|Error|Hint" | sed 's/^/  /'
[[ $(ler regras.vigencia) == 2027 ]] || { echo "  ✗ as regras não viraram para 2027"; exit 1; }
echo "  2027 na tabela: padrão $(ler regras.aliquotas --categoria Padrao --ano 2027)"
echo "  2026 continua: padrão $(ler regras.aliquotas --categoria Padrao --ano 2026)"
echo "  … uma nota de $ANO, mista (itens na alíquota padrão e da cesta básica), cobrada depois da virada"
emitir_nota fiacao confeccao "[$(linha Padrao 200 5),$(linha Zero 250 2)]"
MISTA=$ID
mostra "$MISTA"
confere_aliquotas "$MISTA" "$ANO" "$((5 * $(cbs_de 200)))"
confere_ctg "cobrança $MISTA: valor de 1.500,00 TREAL nas duas linhas" "\"valor\":\"$((1500 * UM))\"" racha.cobranca --id "$MISTA"
tx fiacao racha.cancelar --id "$MISTA" --quem "$(g fiacao)"

echo
echo "== Conferência final"
echo "  créditos: confecção $(creditos confeccao); loja $(creditos loja)"
# A confecção ganhou o imposto do fio e o da nota cobrada de novo e gastou o que compensou no passo
# 2; a loja ganhou o imposto das camisetas e o do lote do atacado.
CONF_CBS=$((CONF_CBS0 + $(cbs_de 1000) + $(cbs_de 500) - COMP_CBS))
CONF_IBS=$((CONF_IBS0 + $(ibs_de 1000) + $(ibs_de 500) - COMP_IBS))
LOJA_CBS=$((LOJA_CBS0 + CBS2 + $(cbs_de 300)))
LOJA_IBS=$((LOJA_IBS0 + IBS2 + $(ibs_de 300)))
confere_ctg "créditos da confecção: CBS $(treal "$CONF_CBS") e IBS $(treal "$CONF_IBS")" \
  "{\"cbs\":\"$CONF_CBS\",\"ibs\":\"$CONF_IBS\"}" apuracao.creditos --empresa "$(g confeccao)"
confere_ctg "créditos da loja: CBS $(treal "$LOJA_CBS") e IBS $(treal "$LOJA_IBS")" \
  "{\"cbs\":\"$LOJA_CBS\",\"ibs\":\"$LOJA_IBS\"}" apuracao.creditos --empresa "$(g loja)"
confere "o roteador guarda o mesmo que no começo (nada parado)" "$(saldo "$RACHA")" "$ROTEADOR0"
echo
echo "== O grafo depois da demonstração: ctg smoke (as ligações, as regras em 2027 e as alíquotas de 2026 e de 2027)"
RACHA_VIGENCIA=2027 npx ctg smoke "${REDE[@]}" --source psp 2>&1 | grep -E "✔|✖|✗|Error"
echo "DEMO_OK"
