import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDVRLKDHJ4JV3UFLRTJL7RJ3SIWVYW746RWCH4M42FOKDNIN6QPWJY4L",
  },
} as const;