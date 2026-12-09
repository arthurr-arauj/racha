import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDAFUGURKILATFJXQ3DEEJHBNUHXBCP7ZILQP2YQ32JUP7Y6PUXGTWGR",
  },
} as const;