import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDNKG7Y2AA2T2DZIVWLMHZZWZ3L2ZR3NMHZRDP424UXJUWFQB57VH527",
  },
} as const;