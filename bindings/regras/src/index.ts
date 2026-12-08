import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBZX5JEYBX4ZB3VPEI6QWYGPPH2QEJ7PAJSOUQJQ7N4ONNCWQ577HWZ4",
  },
} as const;