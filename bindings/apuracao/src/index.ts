import "./caatinga-polyfills.js";
export { Client } from "./client.js";
export * from "./types.js";

export const networks = {
  testnet: {
    networkPassphrase: "Test SDF Network ; September 2015",
    contractId: "CDLFE25UPJWP3ILEORGP7JRPIZ4SEHYTI65RCOACPGLWVI24SPLQE54M",
  },
} as const;