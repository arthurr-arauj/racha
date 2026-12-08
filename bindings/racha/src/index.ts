import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCJZXZE6UGQPKRAYXUXRNB7ZNMWTT7VS6KYUOYANNUZV37253OQN2JGL",
  },
} as const;