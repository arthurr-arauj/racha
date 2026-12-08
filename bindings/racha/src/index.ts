import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CC5MSH37VFX3ZNPHX7VCYSMPM5KI5RIQR657UY35XIHKP6AH5I3JFPUQ",
  },
} as const;