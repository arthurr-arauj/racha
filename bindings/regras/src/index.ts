import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDMQGHOMGYSV5SD3L63HOYOG5GPBAC3WRO3DP4JNB46JKXC2LEL6CSQD",
  },
} as const;