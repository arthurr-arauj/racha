import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBZLQIZW4LU4GMNYZAKHX3KCMP4D2OSP6VROWAAQXNPMBUQGZJL7Z7OI",
  },
} as const;