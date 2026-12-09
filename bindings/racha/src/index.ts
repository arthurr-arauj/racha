import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDRNABGF5JBHT5U2EWRZ4PWV5GHPCUXCZDNEZQJZR2AGSBAZNJG7BJWQ",
  },
} as const;