import { defineConfig } from "@caatinga/core";

const wasm = (nome: string) => `./target/wasm32v1-none/release/${nome}.wasm`;

export default defineConfig({
  project: "racha",
  defaultNetwork: "testnet",
  contracts: {
    regras: { path: "./contracts/regras", wasm: wasm("regras") },
    apuracao: { path: "./contracts/apuracao", wasm: wasm("apuracao") },
    racha: { path: "./contracts/racha", wasm: wasm("racha"), dependsOn: ["regras", "apuracao"] },
  },
  networks: {
    testnet: {
      rpcUrl: "https://soroban-testnet.stellar.org",
      networkPassphrase: "Test SDF Network ; September 2015",
    },
  },
});
