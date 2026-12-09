import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDXOEHUTCBE6UV5YYTUHMQIAQQHJJ4OOWJE2BWWQMUBXWV4KOHHQUSZH",
  },
} as const;