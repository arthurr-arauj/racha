# shellcheck shell=bash
# Funções dos scripts do Racha; carregue com `source scripts/comum.sh` (já inclui o env.sh).
# Os scripts rodam no Linux e no macOS: bash 3.2 ou mais novo, e só opções de date, sed, grep
# e awk que existem nas duas versões (GNU e BSD).
# shellcheck source=scripts/env.sh
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"

# Para logo no começo se faltar alguma ferramenta.
precisa() {
  local cmd
  for cmd in "$@"; do
    command -v "$cmd" >/dev/null 2>&1 || { echo "  ✗ falta o comando $cmd (ver os pré-requisitos no README)" >&2; exit 1; }
  done
}

# Roda um comando em silêncio; se ele falhar, mostra o que disse e para o script.
quieto() {
  local saida
  if ! saida=$("$@" 2>&1); then
    echo "  ✗ falhou: $*" >&2
    printf '%s\n' "$saida" | tail -15 | sed 's/^/    /' >&2
    exit 1
  fi
}

# sha256 em hexadecimal de um arquivo ou da entrada: sha256sum no Linux, shasum no macOS.
sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi | cut -c1-64
}
