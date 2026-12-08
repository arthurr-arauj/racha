#!/usr/bin/env bash
# Compila as duas versões do contrato de regras (2026 e 2027) em target/versions, para os testes da atualização.
set -euo pipefail
cd "$(dirname "$0")/.."
(cd contracts/regras && stellar contract build --features v2 --out-dir ../../target/versions/v2 >/dev/null 2>&1)
(cd contracts/regras && stellar contract build --out-dir ../../target/versions/v1 >/dev/null 2>&1)
ls -1 target/versions/v1 target/versions/v2
