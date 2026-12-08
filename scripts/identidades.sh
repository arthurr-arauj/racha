#!/usr/bin/env bash
# Cria na testnet (ou reabastece pelo friendbot) as contas de teste do Racha e mostra os endereços.
#   implantador  implanta os contratos pelo Caatinga
#   emissor      emite o TREAL, o real de teste, e autoriza quem pode recebê-lo
#   fisco        administra as alíquotas e o sistema de apuração (papel da Receita e do Comitê Gestor)
#   psp          opera o roteador de pagamentos
#   rfb, cgibs   recebem a CBS e o IBS
#   fiacao, confeccao, loja, atacado   as empresas da demonstração
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/env.sh
source scripts/env.sh
for nome in implantador emissor fisco psp rfb cgibs fiacao confeccao loja atacado; do
  if stellar keys address "$nome" >/dev/null 2>&1; then
    stellar keys fund "$nome" --network testnet >/dev/null 2>&1 || true
  else
    stellar keys generate "$nome" --network testnet --fund >/dev/null
  fi
  echo "$nome $(stellar keys address "$nome")"
done
