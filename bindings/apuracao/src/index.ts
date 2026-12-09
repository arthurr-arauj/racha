import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CCT34LJTHHCLYLQZS4DK3BJQNMF5H3WRDCLOKVRNFN6UOWAMRYE4NQGW",
  },
} as const;