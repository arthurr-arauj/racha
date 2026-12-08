import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBJXHJT5BHUJDXNK5L5LSLAW7WK6TGEYHOAR4FTRUPBUXNIPNEP7VDRK",
  },
} as const;