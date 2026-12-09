import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC7X2Z7NTDZ2BS7JUTUQPTA2Z64QUY2ALRGIFN6NEYJI5I4Y4M7PZA4G",
  },
} as const;