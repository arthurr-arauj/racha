import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBPQCWSB6S7RW2DXG3DPZQC4TOIUIHOSB2NIA2YC224A6QRKDYZUSMC7",
  },
} as const;