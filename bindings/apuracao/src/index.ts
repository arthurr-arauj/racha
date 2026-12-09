import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CB647FNVNNEYKUMX2GSZXPRXV5BWP55TTU6LRH3HAGV4SYENWBSF55ZR",
  },
} as const;