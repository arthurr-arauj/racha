#!/usr/bin/env bash
# Cria o TREAL, o real de teste do Racha, na testnet, e o contrato dele (SAC).
#
# O emissor exige autorização para cada conta que guarda TREAL (AUTH_REQUIRED) e pode
# retirá-la (AUTH_REVOCABLE): é o cadastro do participante no PSP. Este script:
#   1. liga as duas exigências no emissor (antes de qualquer trustline);
#   2. abre a trustline de cada conta e autoriza todas, menos o atacado (a demonstração
#      mostra a liquidação esperando por essa autorização);
#   3. emite TREAL de teste para as empresas que compram;
#   4. cria o SAC do TREAL pelo Stellar CLI (o Caatinga não cria SAC; ver FRICTION_LOG.md).
# No fim, grava em racha.testnet.json o endereço do SAC e as contas públicas que o
# caatinga.config.ts usa (fisco, rfb e cgibs), para o grafo e o CI lerem sem as chaves.
# Pode rodar de novo: cada passo que já foi feito não muda nada (a emissão soma mais TREAL).
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
REDE=testnet
EMISSOR=$(stellar keys address emissor)
ATIVO="TREAL:$EMISSOR"
# 1 TREAL = 10.000.000 (7 casas)
UM=10000000

# Roda um comando do Stellar CLI em silêncio; se falhar, mostra a saída e para.
rodar() {
  local saida
  if ! saida=$("$@" 2>&1); then
    echo "$saida" >&2
    return 1
  fi
}

echo "== Emissor $EMISSOR: autorização obrigatória e revogável"
rodar stellar tx new set-options --source emissor --set-required --set-revocable --network "$REDE"

echo "== Trustlines e autorizações"
for conta in rfb cgibs fiacao confeccao loja atacado; do
  rodar stellar tx new change-trust --source "$conta" --line "$ATIVO" --network "$REDE"
  if [[ $conta == atacado ]]; then
    echo "  $conta: trustline aberta, sem autorização"
  else
    rodar stellar tx new set-trustline-flags --source emissor --trustor "$conta" --asset "$ATIVO" --set-authorize --network "$REDE"
    echo "  $conta: trustline aberta e autorizada"
  fi
done

echo "== Emissão de TREAL de teste"
for par in confeccao:5000 loja:5000; do
  conta=${par%%:*}
  quantia=${par##*:}
  rodar stellar tx new payment --source emissor --destination "$conta" --asset "$ATIVO" --amount $((quantia * UM)) --network "$REDE"
  echo "  $conta: +$quantia TREAL"
done

echo "== Contrato do ativo (SAC)"
stellar contract asset deploy --asset "$ATIVO" --source emissor --network "$REDE" >/dev/null 2>&1 || true
SAC=$(stellar contract id asset --asset "$ATIVO" --network "$REDE")
echo "  TREAL: $SAC"
cat > racha.testnet.json <<JSON
{
  "ativo": "$SAC",
  "emissor": "$EMISSOR",
  "fisco": "$(stellar keys address fisco)",
  "rfb": "$(stellar keys address rfb)",
  "cgibs": "$(stellar keys address cgibs)"
}
JSON
echo "  gravado em racha.testnet.json"
