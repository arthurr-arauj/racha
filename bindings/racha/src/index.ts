import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCHI764BKN66XZUISXLJOOGBNG6NA63P6Y5BP6YA5KHKNMGOTCCPOHT5",
  },
} as const;