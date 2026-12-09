import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDFMFS6B2XP67GU3WS3E57VLVYNGLXI67H2WONEOYTOX7TSFTPVOYPNE",
  },
} as const;