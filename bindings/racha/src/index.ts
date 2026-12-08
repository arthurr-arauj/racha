import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBYDIYBIZYO4VE7V7SYTT7NRBQAPX4P3ITCQZ4EFODF5TUEYKSGOMBNV",
  },
} as const;