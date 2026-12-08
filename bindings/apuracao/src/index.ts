import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CBVGXXDV4PGGKPIXCA34BCW7LVHG5BUD2E2WJMZI4DEFWEA2DHQ25JWC",
  },
} as const;