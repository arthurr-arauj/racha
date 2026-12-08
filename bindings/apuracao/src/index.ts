import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCNIR54DQRRNTRCOSURNFLTWYSNILQJCNQNEQEA5QU7SU3O6JXVPKV3M",
  },
} as const;