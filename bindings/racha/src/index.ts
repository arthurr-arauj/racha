import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CB6JHHWNHBTTYKDIGDGULFEB6APWFZOK6FLCI5JF3HQGA6FBPH3IU2XY",
  },
} as const;