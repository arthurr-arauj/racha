import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDYOA5G7BPZZ47ZDN4DRJ2JHAVAJR7C3UX6JGYDN35QYYYHKI3PRUCZY",
  },
} as const;