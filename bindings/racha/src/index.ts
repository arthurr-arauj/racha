import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDCNXLJ4A5XXY6BZIODSXJQFOLGM72W6VIYJKDMLGLHD4HVPQBBWMQEB",
  },
} as const;