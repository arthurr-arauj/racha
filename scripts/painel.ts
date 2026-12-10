// Painel do PSP: lê o grafo implantado pelos bindings que o Caatinga gera (ctg generate, em
// bindings/), sem o ctg nem o Stellar CLI. Lista as cobranças do roteador e os créditos de cada
// empresa na apuração, e confere quatro coisas:
//   1. as ligações do roteador são as do racha.testnet.json;
//   2. o saldo do roteador no TREAL é o que as cobranças vivas (abertas, parciais e quitadas)
//      receberam, o invariante dos testes, agora na rede;
//   3. nenhuma cobrança está quitada há mais de 7 dias sem liquidação;
//   4. nada do que o Racha usa na rede tem menos de 14 dias de vida: a instância e o código de
//      cada contrato, a instância do SAC, o saldo do roteador nele e as cobranças vivas, com a nota
//      de cada uma. O Caatinga não mostra o prazo de vida (FRICTION_LOG.md, item 14); quem o
//      renova é o scripts/renovar.sh.
// Lê todas as cobranças, em lotes paralelos: qualquer conta pode emitir cobranças, e uma janela
// das mais recentes deixaria uma quitada antiga fora da conferência. Só simula leituras.
//
// Uso: npx tsx scripts/painel.ts
import { readFileSync } from "node:fs";
import { Address, nativeToScVal, rpc, scValToNative, xdr } from "@stellar/stellar-sdk";
import { Client as Racha, networks as redeRacha } from "../bindings/racha/src/index.ts";
import { Client as Apuracao, networks as redeApuracao } from "../bindings/apuracao/src/index.ts";
import { networks as redeRegras } from "../bindings/regras/src/index.ts";

const rpcUrl = "https://soroban-testnet.stellar.org";
const racha = new Racha({ ...redeRacha.testnet, rpcUrl });
const apuracao = new Apuracao({ ...redeApuracao.testnet, rpcUrl });
const servidor = new rpc.Server(rpcUrl);
const contas = JSON.parse(readFileSync(new URL("../racha.testnet.json", import.meta.url), "utf8")) as {
  ativo: string;
  rfb: string;
  cgibs: string;
};
const roteador = redeRacha.testnet.contractId;
const treal = (v: bigint) => (Number(v) / 1e7).toFixed(2);
const problemas: string[] = [];

// 1. Ligações.
const ligado = await racha.ligado({
  ativo: contas.ativo,
  regras: redeRegras.testnet.contractId,
  apuracao: redeApuracao.testnet.contractId,
  rfb: contas.rfb,
  cgibs: contas.cgibs,
});
console.log(`roteador ${roteador}: ligado às regras, à apuração e ao TREAL? ${ligado.result}`);
if (!ligado.result) problemas.push("o roteador não está ligado ao grafo");

// Todas as cobranças. Uma que não se lê (arquivada depois de 60 dias sem renovação) entra na
// contagem e impede a conferência do saldo.
const LOTE = 25;
const ultima = (await racha.ultima()).result;
const cobrancas = [];
const ilegiveis: bigint[] = [];
for (let inicio = 1n; inicio <= ultima; inicio += BigInt(LOTE)) {
  const ids = [];
  for (let id = inicio; id <= ultima && id < inicio + BigInt(LOTE); id++) ids.push(id);
  const lidas = await Promise.all(ids.map((id) => racha.cobranca({ id }).then((r) => r.result, () => undefined)));
  lidas.forEach((c, i) => (c ? cobrancas.push({ id: ids[i], ...c }) : ilegiveis.push(ids[i])));
}
const vivas = cobrancas.filter((c) => ["Aberta", "Parcial", "Quitada"].includes(c.estado.tag));
const contagem: Record<string, number> = {};
for (const c of cobrancas) contagem[c.estado.tag] = (contagem[c.estado.tag] ?? 0) + 1;
console.log(
  `cobranças 1 a ${ultima}: ${Object.entries(contagem).map(([e, n]) => `${n} ${e}`).join(", ") || "nenhuma"}` +
    (ilegiveis.length > 0 ? `; ${ilegiveis.length} não lidas (arquivadas?): ${ilegiveis.join(", ")}` : ""),
);
if (ilegiveis.length > 0) problemas.push(`cobranças que não se leem: ${ilegiveis.join(", ")}`);
// Na tabela, as vivas e as 20 mais recentes.
const MOSTRAR = 20;
console.table(
  cobrancas
    .filter((c, i) => vivas.includes(c) || i >= cobrancas.length - MOSTRAR)
    .map((c) => ({
      id: Number(c.id),
      estado: c.estado.tag,
      ano: c.vigencia,
      valor: treal(c.valor),
      CBS: treal(c.cbs),
      IBS: treal(c.ibs),
      total: treal(c.total),
      pago: treal(c.pago),
    })),
);

const empresas = [...new Set(cobrancas.flatMap((c) => [c.fornecedor, c.comprador]))];
for (const empresa of empresas) {
  const t = (await apuracao.creditos({ empresa })).result;
  console.log(`crédito de ${empresa.slice(0, 6)}…${empresa.slice(-4)}: CBS ${treal(t.cbs)} e IBS ${treal(t.ibs)}`);
}

// Entradas da rede, com o prazo de vida, lidas direto do RPC (getLedgerEntries, até 200 por vez).
const persistente = xdr.ContractDataDurability.fromName("persistent");
const dado = (contrato: string, chave: xdr.ScVal) =>
  xdr.LedgerKey.contractData(
    new xdr.LedgerKeyContractData({ contract: new Address(contrato).toScAddress(), key: chave, durability: persistente }),
  );
const instancia = (contrato: string) => dado(contrato, xdr.ScVal.scvLedgerKeyContractInstance());
const vetor = (...v: xdr.ScVal[]) => xdr.ScVal.scvVec(v);
const simbolo = (s: string) => xdr.ScVal.scvSymbol(s);
async function ler(chaves: xdr.LedgerKey[]) {
  const lidas = new Map<string, rpc.Api.LedgerEntryResult>();
  let ultimoLedger = 0;
  for (let i = 0; i < chaves.length; i += 200) {
    const r = await servidor.getLedgerEntries(...chaves.slice(i, i + 200));
    ultimoLedger = Math.max(ultimoLedger, r.latestLedger);
    for (const e of r.entries) lidas.set(e.key.toXDR("base64"), e);
  }
  return { lidas, ultimoLedger };
}

const contratos: [string, string][] = [
  ["regras", redeRegras.testnet.contractId],
  ["apuracao", redeApuracao.testnet.contractId],
  ["racha", roteador],
];
const saldo = dado(contas.ativo, vetor(simbolo("Balance"), new Address(roteador).toScVal()));
const entradas: [string, xdr.LedgerKey][] = [
  ...contratos.map(([nome, id]): [string, xdr.LedgerKey] => [`instância de ${nome}`, instancia(id)]),
  ["instância do SAC (TREAL)", instancia(contas.ativo)],
  ["saldo do roteador no SAC", saldo],
  ...vivas.flatMap((c): [string, xdr.LedgerKey][] => [
    [`cobrança ${c.id} (${c.estado.tag})`, dado(roteador, vetor(simbolo("Cobranca"), nativeToScVal(c.id, { type: "u64" })))],
    [
      `nota da cobrança ${c.id}`,
      dado(roteador, vetor(simbolo("Nfe"), new Address(c.fornecedor).toScVal(), xdr.ScVal.scvBytes(Buffer.from(c.nfe)))),
    ],
  ]),
];
let { lidas, ultimoLedger } = await ler(entradas.map(([, k]) => k));
// O código de cada contrato, pelo hash que a instância aponta. (A @stellar/stellar-sdk 17 entrega
// os valores lidos como objetos com propriedades, não com os métodos das versões anteriores.)
const codigos: [string, xdr.LedgerKey][] = [];
for (const [nome, id] of contratos) {
  const e = lidas.get(instancia(id).toXDR("base64"));
  if (!e) continue;
  const hash = Buffer.from((e.val as any).contractData.val.instance.executable.wasmHash.value);
  codigos.push([`código de ${nome}`, xdr.LedgerKey.contractCode(new xdr.LedgerKeyContractCode({ hash }))]);
}
const deCodigo = await ler(codigos.map(([, k]) => k));
deCodigo.lidas.forEach((e, k) => lidas.set(k, e));
ultimoLedger = Math.max(ultimoLedger, deCodigo.ultimoLedger);

// 2. O saldo do roteador no TREAL é o que as cobranças vivas guardam.
const guardado = vivas.reduce((soma, c) => soma + c.pago, 0n);
const entradaDoSaldo = lidas.get(saldo.toXDR("base64"));
const saldoDoRoteador = entradaDoSaldo
  ? (scValToNative((entradaDoSaldo.val as any).contractData.val) as { amount: bigint }).amount
  : 0n;
console.log(`saldo do roteador no TREAL: ${treal(saldoDoRoteador)}; guardado nas cobranças vivas: ${treal(guardado)}`);
if (ilegiveis.length === 0 && saldoDoRoteador !== guardado) {
  problemas.push(`o saldo do roteador (${treal(saldoDoRoteador)}) não é o que as cobranças vivas guardam (${treal(guardado)})`);
}

// 3. Uma cobrança quitada espera a liquidação normalmente por até 7 dias (o prazo em que o
// comprador não pode desfazê-la, por exemplo enquanto o emissor não autoriza o fornecedor); só a
// que passou disso é uma pendência do PSP. O relógio é o da máquina, e a quitação, o do ledger.
const PRAZO_DE_LIQUIDACAO = 7n * 86_400n;
const agora = BigInt(Math.floor(Date.now() / 1000));
const quitadas = vivas.filter((c) => c.estado.tag === "Quitada");
const paradas = quitadas.filter((c) => agora - c.quitada_em > PRAZO_DE_LIQUIDACAO);
if (quitadas.length > paradas.length) {
  console.log(`quitadas no prazo de liquidação (7 dias): ${quitadas.filter((c) => !paradas.includes(c)).map((c) => c.id).join(", ")}`);
}
if (paradas.length > 0) problemas.push(`cobranças quitadas há mais de 7 dias sem liquidação: ${paradas.map((c) => c.id).join(", ")}`);

// 4. Prazo de vida (ledgers de 5 segundos).
const MINIMO_DIAS = 14;
const prazos = [...entradas, ...codigos].map(([nome, k]) => {
  const e = lidas.get(k.toXDR("base64"));
  const dias = e?.liveUntilLedgerSeq ? ((e.liveUntilLedgerSeq - ultimoLedger) * 5) / 86_400 : undefined;
  return { entrada: nome, "vive até o ledger": e?.liveUntilLedgerSeq ?? "não encontrada", dias: dias?.toFixed(1) ?? "-", dias_: dias };
});
console.log(`prazo de vida no ledger ${ultimoLedger}:`);
console.table(prazos.map(({ dias_, ...p }) => p));
const curtas = prazos.filter((p) => p.dias_ === undefined || p.dias_ < MINIMO_DIAS);
if (curtas.length > 0) {
  problemas.push(`menos de ${MINIMO_DIAS} dias de vida (rode scripts/renovar.sh): ${curtas.map((p) => p.entrada).join(", ")}`);
}

if (problemas.length > 0) {
  for (const p of problemas) console.error(`✗ ${p}`);
  process.exit(1);
}
console.log(
  `✓ ligações conferidas, saldo do roteador igual ao guardado, nenhuma quitada há mais de 7 dias sem liquidação e tudo com ${MINIMO_DIAS} dias de vida ou mais`,
);
