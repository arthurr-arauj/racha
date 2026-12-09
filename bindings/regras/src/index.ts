import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDD36PCU3RAI56TO7OEMLIMS5HDFJMZAMHBY3XCPVFHB4EJLHBAZ5S5S",
  },
} as const;