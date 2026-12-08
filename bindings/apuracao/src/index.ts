import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC54BYMYJCBFYSZXKZRUI5TWJWFQI4AAMNX4MYYKMUUEVMOTZNFTJH7P",
  },
} as const;