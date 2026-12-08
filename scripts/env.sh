# shellcheck shell=bash
# Use com `source scripts/env.sh` antes do ctg ou do stellar neste projeto.
# As contas de teste do Racha ficam numa configuração do Stellar CLI só delas, longe das
# de outros projetos desta máquina. Para usar outra pasta, defina RACHA_CONFIG_HOME antes.
export XDG_CONFIG_HOME="${RACHA_CONFIG_HOME:-$HOME/racha-config}"
