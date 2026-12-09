import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDW2DMJ4C6KS7HE637QBVA2NSW2KKLB4G5U4L67A62CZYIEKQ4RTTJFI",
  },
} as const;