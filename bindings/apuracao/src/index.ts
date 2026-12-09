import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CA7GTE25XRQJ22XCWGV7KYJTGOVO426FYCURSQ6H57AWSFJQ6OTPDI6E",
  },
} as const;