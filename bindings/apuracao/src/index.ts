import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC55LOGXQ5WCK4MVOBZJUDPKQZAIUASUMNMT4E2YJXPT2G2OM62UMR52",
  },
} as const;