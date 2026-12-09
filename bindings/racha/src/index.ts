import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBI4P2B2SPAQH3DLV6RQJZDWXO64MR3X7PPB3J4NVCTPNXU3WGZVUGVR",
  },
} as const;