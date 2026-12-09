#!/usr/bin/env bash
# Testes de mutação dos contratos: cada linha da lista abaixo estraga o código de um jeito (tira
# uma assinatura, troca um < por <=, ignora uma falha do ativo...) e os testes do contrato têm de
# falhar. Uma mutação que passa nos testes ("sobreviveu") é um teste que falta.
#
# Roda numa cópia isolada (git worktree em pasta temporária), sem tocar nos WASM da implantação.
# Grava o resultado em docs/evidencias/mutacoes.log. Uso: bash scripts/mutacoes.sh
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck source=scripts/comum.sh
source scripts/comum.sh
precisa git cargo npm stellar
ORIGEM=$PWD
SAIDA=$ORIGEM/docs/evidencias/mutacoes.log
COPIA=$(mktemp -d /tmp/racha-mutacoes.XXXXXX)
trap 'cd "$ORIGEM"; git worktree remove --force "$COPIA/racha" >/dev/null 2>&1 || true; rm -rf "$COPIA"' EXIT
git worktree add -q --detach "$COPIA/racha" HEAD
cd "$COPIA/racha"
# Os testes do roteador usam as regras e a apuração compiladas em WASM (target/versions e release).
quieto npm ci --no-fund --no-audit
quieto npm run -s build
cargo test -q --workspace >/dev/null 2>&1 || { echo "  ✗ os testes já falham sem mutação" >&2; exit 1; }

R=contracts/racha/src/lib.rs
A=contracts/apuracao/src/lib.rs
G=contracts/regras/src/lib.rs
# arquivo ~ pacote ~ trecho original (único no arquivo; \n é quebra de linha) ~ trecho mutado ~ o que quebra
LISTA=$(cat <<'FIM'
R~racha~        fornecedor.require_auth();~~emitir sem a assinatura do fornecedor
R~racha~        if valor <= 0 || valor > i64::MAX as i128 || cbs < 0 || ibs < 0 {~        if valor < 0 || valor > i64::MAX as i128 || cbs < 0 || ibs < 0 {~aceita valor zero
R~racha~        if valor <= 0 || valor > i64::MAX as i128 || cbs < 0 || ibs < 0 {~        if valor <= 0 || valor > i64::MAX as i128 {~aceita imposto destacado negativo
R~racha~        if (cbs - cbs_pela_aliquota).abs() >= CENTAVO || (ibs - ibs_pela_aliquota).abs() >= CENTAVO {~        if (cbs - cbs_pela_aliquota).abs() > CENTAVO || (ibs - ibs_pela_aliquota).abs() > CENTAVO {~aceita 1 centavo inteiro de diferença
R~racha~        if (cbs - cbs_pela_aliquota).abs() >= CENTAVO || (ibs - ibs_pela_aliquota).abs() >= CENTAVO {~        if (cbs - cbs_pela_aliquota).abs() >= CENTAVO {~não confere o IBS destacado
R~racha~        if fornecedor == comprador {~        if false {~aceita fornecedor igual ao comprador
R~racha~        if vencimento <= agora {~        if vencimento < agora {~aceita vencer agora
R~racha~        if vencimento - agora > PRAZO_MAXIMO {~        if vencimento - agora >= PRAZO_MAXIMO {~recusa o vencimento no teto
R~racha~        if env.storage().persistent().has(&chave_nfe) {~        if false {~aceita nota repetida
R~racha~        let cbs_pela_aliquota = valor * a.cbs_ppm as i128 / MILHAO;~        let cbs_pela_aliquota = valor * a.ibs_ppm as i128 / MILHAO;~CBS conferida com a alíquota do IBS
R~racha~        c.comprador.require_auth();~~pagar sem a assinatura do comprador
R~racha~        if c.fornecedor != fornecedor || c.nfe != nfe {~        if c.nfe != nfe {~pagar sem conferir o fornecedor
R~racha~        if quantia <= 0 {~        if quantia < 0 {~aceita pagamento zero
R~racha~        if env.ledger().timestamp() > c.vencimento {~        if env.ledger().timestamp() >= c.vencimento {~recusa pagar no dia do vencimento
R~racha~.filter(|p| *p <= c.total)~.filter(|p| *p <= c.total + 1)~aceita pagar acima do total
R~racha~            return Err(Erro::PagamentoRecusado);~~segue quando o ativo recusa o pagamento
R~racha~        if c.estado != Estado::Quitada {~        if c.estado == Estado::Cancelada {~liquida cobrança não quitada
R~racha~            fornecedor: c.valor + compensado.cbs + compensado.ibs,~            fornecedor: c.valor + compensado.cbs,~fornecedor sem o IBS compensado
R~racha~            rfb: c.cbs - compensado.cbs,~            rfb: c.cbs,~Receita recebe sem descontar o crédito
R~racha~        if !(0..=c.cbs).contains(&compensado.cbs) || !(0..=c.ibs).contains(&compensado.ibs) {~        if false {~aceita compensação impossível da apuração
R~racha~        enviar(&env, &ativo, &endereco(&env, &Chave::Cgibs), l.cgibs)?;~        let _ = enviar(&env, &ativo, &endereco(&env, &Chave::Cgibs), l.cgibs);~ignora a falha da última transferência
R~racha~        quem.require_auth();~~cancelar sem assinatura
R~racha~                if agora <= c.quitada_em + PRAZO_LIQUIDACAO {~                if agora < c.quitada_em + PRAZO_LIQUIDACAO {~comprador desfaz no último segundo do prazo
R~racha~            } else if agora <= c.vencimento {~            } else if agora < c.vencimento {~comprador cancela no dia do vencimento
R~racha~        } else if quem != c.fornecedor {~        } else if false {~qualquer um cancela
R~racha~        let devolvido = c.pago;~        let devolvido = 0;~cancelamento sem devolução
R~racha~        s.remove(&nota);~~nota cancelada continua ocupada
R~racha~        s.extend_ttl(&nota, RENOVAR_ABAIXO_DE, RENOVAR_ATE);~~índice da nota sem renovação
R~racha~        Paga { id, quantia, pago: c.pago }.publish(&env);~        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);\n        Paga { id, quantia, pago: c.pago }.publish(&env);~pagamento de cliente volta a renovar o roteador
R~racha~    pub fn renovar(env: Env) {\n        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~    pub fn renovar(env: Env) {\n        let _ = env;~renovar não renova o roteador
R~racha~            && endereco(&env, &Chave::Regras) == regras~~ligado sem conferir as regras
R~racha~            && endereco(&env, &Chave::Apuracao) == apuracao~~ligado sem conferir a apuração
R~racha~            && endereco(&env, &Chave::Rfb) == rfb~~ligado sem conferir a Receita
R~racha~            && endereco(&env, &Chave::Cgibs) == cgibs~~ligado sem conferir o Comitê Gestor
A~apuracao~        Self::admin(env.clone()).require_auth();\n        let chave = Chave::Psp(psp.clone());~        let chave = Chave::Psp(psp.clone());~autorizar PSP sem o fisco
A~apuracao~        psp.require_auth();~~extinguir sem a assinatura do PSP
A~apuracao~        if !Self::e_psp(env.clone(), psp.clone()) {~        if false {~PSP não autorizado lança crédito
A~apuracao~        if cbs < 0 || ibs < 0 {~        if cbs < 0 {~aceita IBS negativo
A~apuracao~        if fornecedor == comprador {~        if false {~aceita a mesma empresa nos dois lados
A~apuracao~ibs: do_fornecedor.ibs.min(ibs) };~ibs: do_fornecedor.ibs.min(cbs) };~IBS compensado pelo valor da CBS
A~apuracao~        if cbs > 0 || ibs > 0 {~        if true {~grava crédito zerado
A~apuracao~            do_comprador.cbs += cbs;~            do_comprador.cbs += cbs / 2;~comprador com metade do crédito
A~apuracao~        env.storage().persistent().remove(&Chave::Psp(psp.clone()));~~revogar não revoga
A~apuracao~        env.storage().persistent().extend_ttl(&Chave::Psp(psp), RENOVAR_ABAIXO_DE, RENOVAR_ATE);~~autorização do PSP sem renovação
A~apuracao~        novo.require_auth();~~troca de admin sem o novo
A~apuracao~        // A autorização do PSP vive enquanto ele opera.~        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~liquidação volta a renovar a apuração
A~apuracao~    pub fn renovar(env: Env) {\n        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~    pub fn renovar(env: Env) {\n        let _ = env;~renovar não renova a apuração
G~regras~            Categoria::Reduzida60 => Aliquotas { cbs_ppm: CHEIA.cbs_ppm * 40 / 100, ibs_ppm: CHEIA.ibs_ppm * 40 / 100 },~            Categoria::Reduzida60 => Aliquotas { cbs_ppm: CHEIA.cbs_ppm * 60 / 100, ibs_ppm: CHEIA.ibs_ppm * 40 / 100 },~redução de 40% em vez de 60%
G~regras~            Categoria::Zero => Aliquotas { cbs_ppm: 0, ibs_ppm: 0 },~            Categoria::Zero => CHEIA,~cesta básica com alíquota cheia
G~regras~const CHEIA: Aliquotas = Aliquotas { cbs_ppm: 9_000, ibs_ppm: 1_000 };~const CHEIA: Aliquotas = Aliquotas { cbs_ppm: 9_100, ibs_ppm: 1_000 };~CBS de 2026 errada
G~regras~        env.deployer().extend_ttl_for_code(env.current_contract_address(), RENOVAR_ABAIXO_DE, RENOVAR_ATE);~~upgrade sem renovar o código novo
G~regras~        novo.require_auth();~~troca de admin sem o novo
G~regras~    pub fn aliquotas(_env: Env, categoria: Categoria) -> Aliquotas {~    pub fn aliquotas(env: Env, categoria: Categoria) -> Aliquotas {\n        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~consulta de alíquota volta a renovar as regras
G~regras~    pub fn renovar(env: Env) {\n        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~    pub fn renovar(env: Env) {\n        let _ = env;~renovar não renova as regras
FIM
)

# muta <arquivo> <original> <mutado>: troca o trecho, que tem de aparecer uma vez só.
muta() {
  local arq=$1 de=$2 para=$3 texto resto n=0
  texto=$(cat "$arq")
  resto=$texto
  while [[ $resto == *"$de"* ]]; do
    n=$((n + 1))
    resto=${resto#*"$de"}
  done
  [[ $n == 1 ]] || { echo "  ✗ o trecho aparece $n vezes em $arq: $de" >&2; return 1; }
  # Antes e depois do trecho, sem ${texto/de/para}: o & do código Rust é especial nessa troca no bash 5.2.
  printf '%s%s%s\n' "${texto%%"$de"*}" "$para" "${texto#*"$de"}" >"$arq"
}

{
  echo "# Testes de mutação ($(date -u +%Y-%m-%dT%H:%MZ), commit $(git log --format=%h -1))"
  pegas=0
  total=0
  while IFS='~' read -r letra pacote de para quebra; do
    [[ -n $letra ]] || continue
    case $letra in R) arq=$R ;; A) arq=$A ;; G) arq=$G ;; esac
    de=${de//\\n/$'\n'}
    para=${para//\\n/$'\n'}
    cp "$arq" "$arq.orig"
    muta "$arq" "$de" "$para"
    total=$((total + 1))
    # Os testes das regras usam também as versões compiladas (target/versions): recompila.
    if [[ $letra == G ]]; then quieto bash scripts/build-versions.sh; fi
    if cargo test -q -p "$pacote" >/dev/null 2>&1; then
      echo "SOBREVIVEU  $pacote: $quebra"
    else
      echo "pega        $pacote: $quebra"
      pegas=$((pegas + 1))
    fi
    mv "$arq.orig" "$arq"
    if [[ $letra == G ]]; then quieto bash scripts/build-versions.sh; fi
  done <<<"$LISTA"
  echo "$pegas de $total mutações pegas pelos testes"
} | tee "$SAIDA"
if grep -q "SOBREVIVEU" "$SAIDA"; then exit 1; fi
