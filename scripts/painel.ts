// Painel do PSP: lê o grafo implantado pelos bindings que o Caatinga gera (ctg generate, em
// bindings/), sem o ctg nem o Stellar CLI. Lista as cobranças do roteador e os créditos de cada
// empresa na apuração, e confere duas coisas: que as ligações do roteador são as do
// racha.testnet.json e que nenhuma cobrança ficou quitada sem liquidação. Só simula leituras.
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

const cobrancas = [];
for (let id = 1n; ; id++) {
  const c = (await racha.cobranca({ id })).result;
  if (!c) break;
  cobrancas.push({ id, ...c });
}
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
const paradas = cobrancas.filter((c) => c.estado.tag === "Quitada");
console.log(`guardado nas cobranças abertas, parciais e quitadas: ${treal(guardado)} TREAL`);
if (!ligado.result || paradas.length > 0) {
  console.error(`✗ ${!ligado.result ? "o roteador não está ligado ao grafo" : `cobranças quitadas sem liquidação: ${paradas.map((c) => c.id).join(", ")}`}`);
  process.exit(1);
}
console.log("✓ ligações conferidas e nenhuma cobrança quitada esperando liquidação");
