import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CB2XOHMY4WSVVKADUQ6T4LYZEMWLOKVIR5PQZUO2DND3BTDUO5COGPEZ",
  },
} as const;