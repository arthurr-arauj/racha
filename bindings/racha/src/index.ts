import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CD47S3JX3DN6BKXTURSHWFMPKMZYNRYH6SHF3I3HPO5A6XZQPPFIN5ER",
  },
} as const;