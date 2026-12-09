// Painel do PSP: lê o grafo implantado pelos bindings que o Caatinga gera (ctg generate, em
// bindings/), sem o ctg nem o Stellar CLI. Lista as cobranças do roteador e os créditos de cada
// empresa na apuração, e confere duas coisas: que as ligações do roteador são as do
// racha.testnet.json e que nenhuma das cobranças mais recentes (até 500) ficou quitada sem
// liquidação. Só simula leituras.
//
// Uso: npx tsx scripts/painel.ts
import { readFileSync } from "node:fs";
import { Client as Racha, networks as redeRacha } from "../bindings/racha/src/index.ts";
import { Client as Apuracao, networks as redeApuracao } from "../bindings/apuracao/src/index.ts";
import { networks as redeRegras } from "../bindings/regras/src/index.ts";

const rpcUrl = "https://soroban-testnet.stellar.org";
const racha = new Racha({ ...redeRacha.testnet, rpcUrl });
const apuracao = new Apuracao({ ...redeApuracao.testnet, rpcUrl });
const contas = JSON.parse(readFileSync(new URL("../racha.testnet.json", import.meta.url), "utf8")) as {
  ativo: string;
  rfb: string;
  cgibs: string;
};

const treal = (v: bigint) => (Number(v) / 1e7).toFixed(2);

const ligado = await racha.ligado({
  ativo: contas.ativo,
  regras: redeRegras.testnet.contractId,
  apuracao: redeApuracao.testnet.contractId,
  rfb: contas.rfb,
  cgibs: contas.cgibs,
});
console.log(`roteador ${redeRacha.testnet.contractId}: ligado às regras, à apuração e ao TREAL? ${ligado.result}`);

// As cobranças mais recentes (no máximo JANELA), lidas em lotes paralelos: qualquer conta pode
// emitir cobranças, e uma lista longa não pode travar o painel. Uma cobrança que não se lê (por
// exemplo, arquivada depois de 60 dias sem movimento) entra na contagem, não na tabela.
const JANELA = 500;
const LOTE = 25;
const ultima = (await racha.ultima()).result;
const primeira = ultima > BigInt(JANELA) ? ultima - BigInt(JANELA) + 1n : 1n;
const cobrancas = [];
let ilegiveis = 0;
for (let inicio = primeira; inicio <= ultima; inicio += BigInt(LOTE)) {
  const ids = [];
  for (let id = inicio; id <= ultima && id < inicio + BigInt(LOTE); id++) ids.push(id);
  const lidas = await Promise.all(ids.map((id) => racha.cobranca({ id }).then((r) => r.result, () => undefined)));
  lidas.forEach((c, i) => (c ? cobrancas.push({ id: ids[i], ...c }) : ilegiveis++));
}
console.log(
  `cobranças ${primeira} a ${ultima} de ${ultima} (as ${JANELA} mais recentes, no máximo)` +
    (ilegiveis > 0 ? `; ${ilegiveis} não lidas (arquivadas)` : ""),
);
console.table(
  cobrancas.map((c) => ({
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

const guardado = cobrancas
  .filter((c) => ["Aberta", "Parcial", "Quitada"].includes(c.estado.tag))
  .reduce((soma, c) => soma + c.pago, 0n);
// Uma cobrança quitada espera a liquidação normalmente por até 7 dias (o prazo em que o comprador
// não pode desfazê-la, por exemplo enquanto o emissor não autoriza o fornecedor); só a que passou
// disso é uma pendência do PSP. O relógio é o da máquina, e a quitação, o do ledger.
const PRAZO_DE_LIQUIDACAO = 7n * 86_400n;
const agora = BigInt(Math.floor(Date.now() / 1000));
const quitadas = cobrancas.filter((c) => c.estado.tag === "Quitada");
const paradas = quitadas.filter((c) => agora - c.quitada_em > PRAZO_DE_LIQUIDACAO);
console.log(`guardado nas cobranças abertas, parciais e quitadas: ${treal(guardado)} TREAL`);
if (quitadas.length > paradas.length) {
  console.log(`quitadas no prazo de liquidação (7 dias): ${quitadas.filter((c) => !paradas.includes(c)).map((c) => c.id).join(", ")}`);
}
if (!ligado.result || paradas.length > 0) {
  console.error(`✗ ${!ligado.result ? "o roteador não está ligado ao grafo" : `cobranças quitadas há mais de 7 dias sem liquidação: ${paradas.map((c) => c.id).join(", ")}`}`);
  process.exit(1);
}
console.log("✓ ligações conferidas e nenhuma cobrança quitada há mais de 7 dias sem liquidação");
