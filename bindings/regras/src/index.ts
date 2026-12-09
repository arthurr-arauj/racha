import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CASUHMLRREM5EWOMD3P444QEOEACNWIYA6JOJ5M3XMSBIW6WOIQ66ACV",
  },
} as const;