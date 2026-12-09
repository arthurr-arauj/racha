import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CAGVM4NFQNA2UFOKLBTG54OEH2YBBQ3X655ADWYRWYTJWDEFA42CPQRA",
  },
} as const;