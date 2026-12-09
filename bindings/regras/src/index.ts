import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCEXKWOTHJ7AIHMCKSGZF2GNLX3KV3RTKNFWPG7JFBBNXEIQMA7YTTJC",
  },
} as const;