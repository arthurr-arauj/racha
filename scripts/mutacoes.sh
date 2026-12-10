#!/usr/bin/env bash
# Testes de mutação dos contratos: cada linha da lista abaixo estraga o código de um jeito (tira
# uma assinatura, troca um < por <=, ignora uma falha do ativo...) e os testes do contrato têm de
# falhar. Uma mutação que passa nos testes ("sobreviveu") é um teste que falta; uma que nem
# compila aparece como "NÃO COMPILA" e não conta como pega.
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
R~racha~        fornecedor.require_auth();~        fornecedor.require_auth_for_args(soroban_sdk::vec![&env]);~emitir com uma assinatura do fornecedor que não cobre os argumentos
R~racha~        if linhas.is_empty() || linhas.len() > MAX_LINHAS {~        if linhas.is_empty() {~aceita mais de 50 linhas
R~racha~            if l.valor_item == 0\n~            if false\n~aceita item de valor zero
R~racha~                || l.itens == 0\n~~aceita linha sem itens
R~racha~                || l.itens > MAX_ITENS\n~~soma de itens sem limite por linha (estoura em vez de recusar)
R~racha~                || !em_centavos(l.cbs_item)\n~~aceita CBS negativa ou fora do centavo
R~racha~                || !em_centavos(l.ibs_uf_item)\n~~aceita IBS estadual negativo ou fora do centavo
R~racha~                || !em_centavos(l.ibs_mun_item)\n~~aceita IBS municipal negativo ou fora do centavo
R~racha~    valor >= 0 && valor <= i64::MAX as i128 && valor % CENTAVO == 0~    valor >= 0 && valor <= i64::MAX as i128~aceita frações de centavo
R~racha~    valor >= 0 && valor <= i64::MAX as i128 && valor % CENTAVO == 0~    valor <= i64::MAX as i128 && valor % CENTAVO == 0~aceita imposto negativo
R~racha~    valor >= 0 && valor <= i64::MAX as i128 && valor % CENTAVO == 0~    valor >= 0 && valor % CENTAVO == 0~valor de item sem teto (estoura em vez de recusar)
R~racha~    (destacado * MILHAO - valor_item * ppm as i128).abs() <= MEIO_CENTAVO * MILHAO~    (destacado * MILHAO - valor_item * ppm as i128).abs() < MEIO_CENTAVO * MILHAO~recusa o arredondamento de meio centavo exato
R~racha~    (destacado * MILHAO - valor_item * ppm as i128).abs() <= MEIO_CENTAVO * MILHAO~    (destacado * MILHAO - valor_item * ppm as i128).abs() <= CENTAVO * MILHAO~aceita um centavo de diferença por item
R~racha~            if !confere_item(l.valor_item, a.cbs_ppm, l.cbs_item)~            if !confere_item(l.valor_item, a.ibs_uf_ppm, l.cbs_item)~CBS conferida com a alíquota do IBS
R~racha~                || !confere_item(l.valor_item, a.ibs_uf_ppm, l.ibs_uf_item)\n~~não confere o IBS estadual
R~racha~                || !confere_item(l.valor_item, a.ibs_mun_ppm, l.ibs_mun_item)\n~~não confere o IBS municipal
R~racha~            let posicao = l.categoria as usize;~            let posicao = 0;~alíquotas da primeira categoria para todas as linhas
R~racha~                    tabela[posicao] = Some(a);~                    tabela[0] = Some(a);~guarda as alíquotas na categoria errada
R~racha~            valor += l.valor_item * n;~            valor += l.valor_item;~valor da cobrança sem multiplicar pelos itens
R~racha~            cbs += l.cbs_item * n;~            cbs += l.cbs_item;~CBS da cobrança sem multiplicar pelos itens
R~racha~            ibs += (l.ibs_uf_item + l.ibs_mun_item) * n;~            ibs += l.ibs_uf_item * n;~IBS da cobrança sem a parte municipal
R~racha~        if !(FUSO_MINIMO..=FUSO_MAXIMO).contains(&fuso) {~        if false {~aceita fuso fora do Brasil
R~racha~const FUSO_MINIMO: u32 = 2;~const FUSO_MINIMO: u32 = 3;~recusa o fuso de Fernando de Noronha
R~racha~const FUSO_MAXIMO: u32 = 5;~const FUSO_MAXIMO: u32 = 4;~recusa o fuso do Acre
R~racha~        let ano = ano_da_nota(emissao, fuso);~        let ano = ano_da_nota(agora, fuso);~alíquotas do dia da cobrança, não do ano da nota
R~racha~    let dias = (instante.saturating_sub(fuso as u64 * 3_600) / 86_400) as i64 + 719_468;~    let dias = (instante.saturating_sub(3 * 3_600) / 86_400) as i64 + 719_468;~ano da nota sempre em Brasília, ignorando o fuso dela
R~racha~            Some(i) if i.emissao != emissao || i.conteudo != conteudo => return Err(Erro::NotaDiferente),~            Some(i) if i.conteudo != conteudo => return Err(Erro::NotaDiferente),~nota cancelada volta com outra data
R~racha~            Some(i) if i.emissao != emissao || i.conteudo != conteudo => return Err(Erro::NotaDiferente),~            Some(i) if i.emissao != emissao => return Err(Erro::NotaDiferente),~nota cancelada volta com outro conteúdo
R~racha~(comprador.clone(), fuso, linhas.clone())~(comprador.clone(), fuso)~conteúdo da nota sem as linhas
R~racha~(comprador.clone(), fuso, linhas.clone())~(fuso, linhas.clone())~conteúdo da nota sem o comprador
R~racha~(comprador.clone(), fuso, linhas.clone())~(comprador.clone(), linhas.clone())~conteúdo da nota sem o fuso
R~racha~            i.livre = true;~            i.livre = false;~nota cancelada não fica livre
R~racha~        env.storage().instance().get(&Chave::Contador).unwrap_or(0)~        env.storage().instance().get::<_, u64>(&Chave::Contador).unwrap_or(0) / 2~painel com o número errado da última cobrança
R~racha~        if itens > MAX_ITENS || total > i64::MAX as i128 {~        if total > i64::MAX as i128 {~aceita mais de 990 itens
R~racha~        if emissao > agora + FOLGA_RELOGIO || agora.saturating_sub(emissao) > PRAZO_EMISSAO {~        if emissao > agora + FOLGA_RELOGIO {~aceita nota de mais de 90 dias
R~racha~        if emissao > agora + FOLGA_RELOGIO || agora.saturating_sub(emissao) > PRAZO_EMISSAO {~        if emissao > agora + FOLGA_RELOGIO || agora.saturating_sub(emissao) >= PRAZO_EMISSAO {~recusa a nota no 90º dia
R~racha~        if emissao > agora + FOLGA_RELOGIO || agora.saturating_sub(emissao) > PRAZO_EMISSAO {~        if emissao > agora + 2 * FOLGA_RELOGIO || agora.saturating_sub(emissao) > PRAZO_EMISSAO {~aceita nota mais de 10 minutos no futuro
R~racha~const FOLGA_RELOGIO: u64 = 10 * 60;~const FOLGA_RELOGIO: u64 = 0;~sem folga de relógio
R~racha~    let janeiro_ou_fevereiro = mes_desde_marco >= 10;~    let janeiro_ou_fevereiro = mes_desde_marco > 10;~janeiro contado no ano anterior
R~racha~            Some(_) => {}~            Some(_) => {\n                if agora.saturating_sub(emissao) > PRAZO_EMISSAO {\n                    return Err(Erro::EmissaoForaDoPrazo);\n                }\n            }~janela de 90 dias também na nota cancelada
R~racha~const ANO_SEM_ALIQUOTA_NAS_REGRAS: u32 = 1;~const ANO_SEM_ALIQUOTA_NAS_REGRAS: u32 = 2;~recusa das regras com o erro trocado
R~racha~        Emitida { id, fornecedor, comprador, nfe, emissao, fuso, vencimento, vigencia: ano, valor, cbs, ibs, total, linhas }.publish(&env);~~emissão sem evento
R~racha~        Paga { id, quantia, pago: c.pago }.publish(&env);~~pagamento sem evento
R~racha~        Cancelada { id, devolvido }.publish(&env);~~cancelamento sem evento
R~racha~            compensado_cbs: compensado.cbs,~            compensado_cbs: 0,~evento da liquidação sem o compensado
R~racha~        if fornecedor == comprador {~        if false {~aceita fornecedor igual ao comprador
R~racha~        if vencimento <= agora {~        if vencimento < agora {~aceita vencer agora
R~racha~        if vencimento - agora > PRAZO_MAXIMO {~        if vencimento - agora >= PRAZO_MAXIMO {~recusa o vencimento no teto
R~racha~            Some(i) if !i.livre => return Err(Erro::NfeRepetida),~            Some(i) if false && !i.livre => return Err(Erro::NfeRepetida),~aceita nota repetida
R~racha~        c.comprador.require_auth();~~pagar sem a assinatura do comprador
R~racha~        c.comprador.require_auth();~        c.comprador.require_auth_for_args(soroban_sdk::vec![&env]);~pagar com uma assinatura do comprador que não cobre a cobrança, o fornecedor e a nota
R~racha~        if c.fornecedor != fornecedor || c.nfe != nfe {~        if c.nfe != nfe {~pagar sem conferir o fornecedor
R~racha~        if quantia <= 0 {~        if quantia < 0 {~aceita pagamento zero
R~racha~        if env.ledger().timestamp() > c.vencimento {~        if env.ledger().timestamp() >= c.vencimento {~recusa pagar no dia do vencimento
R~racha~.filter(|p| *p <= c.total)~.filter(|p| *p <= c.total + 1)~aceita pagar acima do total
R~racha~            return Err(Erro::PagamentoRecusado);~~segue quando o ativo recusa o pagamento
R~racha~        if c.estado != Estado::Quitada {~        if c.estado == Estado::Cancelada {~liquida cobrança não quitada
R~racha~            fornecedor: c.valor + compensado.cbs + compensado.ibs,~            fornecedor: c.valor + compensado.cbs,~fornecedor sem o IBS compensado
R~racha~            rfb: c.cbs - compensado.cbs,~            rfb: c.cbs,~Receita recebe sem descontar o crédito
R~racha~        if !(0..=c.cbs).contains(&compensado.cbs) || !(0..=c.ibs).contains(&compensado.ibs) {~        if false {~aceita compensação impossível da apuração
R~racha~        enviar(&env, &ativo, &c.fornecedor, l.fornecedor)?;~        let _ = enviar(&env, &ativo, &c.fornecedor, l.fornecedor);~liquidação ignora a falha ao pagar o fornecedor
R~racha~        enviar(&env, &ativo, &endereco(&env, &Chave::Rfb), l.rfb)?;~        let _ = enviar(&env, &ativo, &endereco(&env, &Chave::Rfb), l.rfb);~liquidação ignora a falha ao pagar a Receita
R~racha~!(0..=c.cbs).contains(&compensado.cbs)~compensado.cbs < 0~compensação de CBS sem o teto do imposto
R~racha~!(0..=c.ibs).contains(&compensado.ibs)~compensado.ibs < 0~compensação de IBS sem o teto do imposto
R~racha~IndiceNota { cobranca: id, emissao, conteudo, livre: false }~IndiceNota { cobranca: id, emissao: agora, conteudo, livre: false }~índice da nota com a data da cobrança, não a da NF-e
R~racha~Emitida { id, fornecedor, comprador, nfe, emissao, fuso, vencimento,~Emitida { id, fornecedor, comprador, nfe, emissao: 0, fuso, vencimento,~evento da emissão sem a data da nota
R~racha~            emissao,\n            fuso,\n~            emissao,\n            fuso: 3,\n~cobrança sem o fuso da nota
R~racha~        enviar(&env, &ativo, &endereco(&env, &Chave::Cgibs), l.cgibs)?;~        let _ = enviar(&env, &ativo, &endereco(&env, &Chave::Cgibs), l.cgibs);~ignora a falha da última transferência
R~racha~        quem.require_auth();~~cancelar sem assinatura
R~racha~        quem.require_auth();~        quem.require_auth_for_args(soroban_sdk::vec![&env]);~cancelar com uma assinatura que não cobre a cobrança
R~racha~                if agora <= c.quitada_em + PRAZO_LIQUIDACAO {~                if agora < c.quitada_em + PRAZO_LIQUIDACAO {~comprador desfaz no último segundo do prazo
R~racha~            } else if agora <= c.vencimento {~            } else if agora < c.vencimento {~comprador cancela no dia do vencimento
R~racha~        } else if quem != c.fornecedor {~        } else if false {~qualquer um cancela
R~racha~        let devolvido = c.pago;~        let devolvido = 0;~cancelamento sem devolução
R~racha~    s.extend_ttl(&nota, RENOVAR_ABAIXO_DE, RENOVAR_ATE);~~índice da nota sem renovação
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
A~apuracao~            Compensado { fornecedor, cbs: compensado.cbs, ibs: compensado.ibs }.publish(&env);~~compensação sem evento
A~apuracao~        novo.require_auth();~~troca de admin sem o novo
A~apuracao~        // A autorização do PSP vive enquanto ele opera.~        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~liquidação volta a renovar a apuração
A~apuracao~    pub fn renovar(env: Env) {\n        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~    pub fn renovar(env: Env) {\n        let _ = env;~renovar não renova a apuração
G~regras~        2026 => Some(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),~        2026 => Some(Aliquotas { cbs_ppm: 9_100, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),~CBS de 2026 errada
G~regras~        2026 => Some(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),~        2026 => Some(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 0, ibs_mun_ppm: 1_000 }),~IBS de 2026 no município, não no estado
G~regras~        2026 => Some(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),~        #[cfg(not(feature = "v2"))]\n        2026 => Some(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),~a v2 esquece 2026
G~regras~        2027 => Some(Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 }),~        2027 => Some(Aliquotas { cbs_ppm: 112_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 }),~CBS de 2027 com a alíquota do TCU (11,2%), e não a do Senado
G~regras~        2027 => Some(Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 }),~        2027 => Some(Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 }),~IBS de 2027 todo no estado
G~regras~                cbs_ppm: cheia.cbs_ppm * 40 / 100,~                cbs_ppm: cheia.cbs_ppm * 60 / 100,~redução de 60% aplicada como 40% na CBS
G~regras~                ibs_mun_ppm: cheia.ibs_mun_ppm * 40 / 100,~                ibs_mun_ppm: cheia.ibs_mun_ppm,~IBS municipal sem a redução
G~regras~        let cheia = cheia(ano).ok_or(Erro::AnoSemAliquota)?;~        let cheia = cheia(ano).unwrap_or(Aliquotas { cbs_ppm: 9_000, ibs_uf_ppm: 1_000, ibs_mun_ppm: 0 });~ano desconhecido com alíquota de 2026
G~regras~    pub fn aliquotas(_env: Env, categoria: Categoria, ano: u32) -> Result<Aliquotas, Erro> {~    pub fn aliquotas(env: Env, categoria: Categoria, ano: u32) -> Result<Aliquotas, Erro> {\n        env.storage().instance().extend_ttl(RENOVAR_ABAIXO_DE, RENOVAR_ATE);~consulta de alíquota volta a renovar as regras
G~regras~            Categoria::Zero => Aliquotas { cbs_ppm: 0, ibs_uf_ppm: 0, ibs_mun_ppm: 0 },~            Categoria::Zero => cheia,~cesta básica com alíquota cheia
G~regras~        env.deployer().extend_ttl_for_code(env.current_contract_address(), RENOVAR_ABAIXO_DE, RENOVAR_ATE);~~upgrade sem renovar o código novo
G~regras~        env.deployer().update_current_contract_wasm(new_wasm_hash);~        let _ = new_wasm_hash;~upgrade que não troca o código
G~regras~        2027 => Some(Aliquotas { cbs_ppm: 104_000, ibs_uf_ppm: 500, ibs_mun_ppm: 500 }),~        2027 => None,~a v2 sem a tabela de 2027
G~regras~        novo.require_auth();~~troca de admin sem o novo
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

# testa <pacote>: os testes que a mutação tem de quebrar. As regras entram compiladas nos testes da
# v2 e nos do roteador, então uma mutação nelas roda os três.
testa() {
  case $1 in
    regras) cargo test -q -p regras && cargo test -q -p regras --features v2 && cargo test -q -p racha ;;
    *) cargo test -q -p "$1" ;;
  esac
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
    # Os testes das regras usam também as versões compiladas (target/versions): recompila. Uma
    # mutação que nem compila não conta como pega: aparece como "NÃO COMPILA" (é um erro da lista).
    if [[ $letra == G ]] && ! bash scripts/build-versions.sh >/dev/null 2>&1; then
      echo "NÃO COMPILA $pacote: $quebra"
    elif ! cargo test -q --no-run -p "$pacote" >/dev/null 2>&1; then
      echo "NÃO COMPILA $pacote: $quebra"
    elif testa "$pacote" >/dev/null 2>&1; then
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
if grep -qE "SOBREVIVEU|NÃO COMPILA" "$SAIDA"; then exit 1; fi
