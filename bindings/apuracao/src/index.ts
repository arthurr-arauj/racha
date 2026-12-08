import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CA5PGTCLHMJXK2QEFOWJHNGJ7KSIIL5FYHENWB7R2OTQAVHYRR4J4SFX",
  },
} as const;