import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CB3MM4ZZ4JZ3KFFTOMRNVHPG3Z7RVDL5FXCJTSFVANUOPDHXTTV4J6U6",
  },
} as const;