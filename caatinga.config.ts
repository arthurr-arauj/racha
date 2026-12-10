import { readFileSync } from "node:fs";
import { defineConfig } from "@caatinga/core";

// Grafo do Racha. O roteador (racha) depende das regras e da apuração, que recebe no
// construtor; os três administram papéis diferentes: as regras e a apuração são do fisco, e
// o roteador é o sistema do PSP. O TREAL não é um contrato do grafo: é um ativo da Stellar,
// criado por scripts/ativo.sh, que grava o endereço do SAC e as contas públicas em
// racha.testnet.json. O Caatinga não cria SAC (FRICTION_LOG.md, item 2).
const rede = JSON.parse(readFileSync(new URL("./racha.testnet.json", import.meta.url), "utf8")) as {
  ativo: string;
  fisco: string;
  rfb: string;
  cgibs: string;
};

// Ano das alíquotas do contrato de regras: a v2 (2027) é a feature "v2" do mesmo crate. O
// grafo na testnet já virou para 2027 (`ctg upgrade regras`). O scripts/implantar.sh escolhe:
// num grafo novo, 2026 (a demonstração vira para 2027); sobre um grafo existente, a vigência
// lida na rede, para comparar o mesmo código.
const VIGENCIA = process.env.RACHA_VIGENCIA ?? "2027";

// Vigência que o smoke espera: a de RACHA_VIGENCIA, quando um script a define; sem ela (no CI, ou
// num smoke avulso), 2026 ou 2027, porque a demonstração vira as regras para 2027 e, ao rodar de
// novo, as traz de volta a 2026 antes de virar outra vez.
const vigenciaEsperada = process.env.RACHA_VIGENCIA ?? { matcher: "matches" as const, value: "^(2026|2027)$" };

const wasm = (nome: string) => `./target/wasm32v1-none/release/${nome}.wasm`;
const id = (nome: string) => "${contracts." + nome + ".contractId}";

// O Caatinga trata um texto só de letras e números (um "C..." de contrato, por exemplo) como
// apelido de conta e tenta trocá-lo por um endereço. A barra invertida na frente evita isso e
// some na troca: os passos do wire passam por ela uma vez; as leituras, duas (no passo e no
// ctg read). Um G... de conta passa direto. Ver FRICTION_LOG.md.
const gravar = (texto: string) => "\\" + texto;
const ler = (texto: string) => "\\\\" + texto;

// Uma leitura para cada ligação: se um contrato for reimplantado e o resto apontar para o
// antigo, o smoke fica vermelho.
const leituras = [
  { contract: "apuracao", method: "e_psp", args: { psp: ler(id("racha")) }, expect: "true" },
  {
    contract: "racha",
    method: "ligado",
    args: { ativo: ler(rede.ativo), regras: ler(id("regras")), apuracao: ler(id("apuracao")), rfb: rede.rfb, cgibs: rede.cgibs },
    expect: "true",
  },
  { contract: "regras", method: "admin", expect: { matcher: "contains", value: rede.fisco } },
  { contract: "apuracao", method: "admin", expect: { matcher: "contains", value: rede.fisco } },
];

// As alíquotas, conferidas na rede: as de 2026, que as duas versões têm, e as de 2027 quando a
// vigência esperada é 2027 (no CI, RACHA_VIGENCIA=2027, a do grafo do README). Uma atualização
// por engano para outra tabela (a v2 antiga, com CBS de 11,2%, também responde 2027) fica vermelha.
const aliquotas = (ano: string, cbs: number, ibsUf: number, ibsMun: number) => ({
  contract: "regras",
  method: "aliquotas",
  args: { categoria: ler("Padrao"), ano: ler(ano) },
  expect: { matcher: "contains" as const, value: `{"cbs_ppm":${cbs},"ibs_mun_ppm":${ibsMun},"ibs_uf_ppm":${ibsUf}}` },
});
const tabela = [
  aliquotas("2026", 9_000, 1_000, 0),
  ...(process.env.RACHA_VIGENCIA === "2027" ? [aliquotas("2027", 104_000, 500, 500)] : []),
];

export default defineConfig({
  project: "racha",
  defaultNetwork: "testnet",
  contracts: {
    regras: {
      path: "./contracts/regras",
      wasm: wasm("regras"),
      ...(VIGENCIA === "2027" ? { buildFeatures: ["--features", "v2"] } : {}),
      deployArgs: { admin: rede.fisco },
    },
    apuracao: { path: "./contracts/apuracao", wasm: wasm("apuracao"), deployArgs: { admin: rede.fisco } },
    racha: {
      path: "./contracts/racha",
      wasm: wasm("racha"),
      dependsOn: ["regras", "apuracao"],
      deployArgs: {
        ativo: rede.ativo,
        regras: id("regras"),
        apuracao: id("apuracao"),
        rfb: rede.rfb,
        cgibs: rede.cgibs,
      },
    },
  },
  frontend: { bindingsOutput: "./bindings" },
  // O fisco autoriza o roteador na apuração: `ctg wire --source fisco`, depois do deploy.
  postDeploy: [{ contract: "apuracao", method: "autorizar_psp", args: { psp: gravar(id("racha")) } }],
  postDeployRead: leituras,
  smoke: {
    useFreshSymbol: false,
    reads: [...leituras, { contract: "regras", method: "vigencia", expect: vigenciaEsperada }, ...tabela],
  },
  networks: {
    testnet: {
      rpcUrl: "https://soroban-testnet.stellar.org",
      networkPassphrase: "Test SDF Network ; September 2015",
    },
  },
});
