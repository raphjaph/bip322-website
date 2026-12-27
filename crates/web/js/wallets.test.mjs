import assert from "node:assert/strict";
import { beforeEach, describe, it } from "node:test";

import {
  connectWallet,
  isWalletInstalled,
  signWalletMessage,
  signWalletPsbt,
} from "./wallets.mjs";

beforeEach(() => {
  globalThis.window = {};
});

describe("isWalletInstalled", () => {
  it("returns false when no providers are injected", () => {
    assert.equal(isWalletInstalled("xverse"), false);
    assert.equal(isWalletInstalled("sparrow"), false);
  });

  it("rejects partial or non-callable provider stubs", () => {
    globalThis.window = {
      XverseProviders: { BitcoinProvider: {} },
    };
    assert.equal(isWalletInstalled("xverse"), false);
  });

  it("detects a valid Xverse provider", () => {
    globalThis.window = {
      XverseProviders: { BitcoinProvider: { request() {} } },
    };
    assert.equal(isWalletInstalled("xverse"), true);
  });
});

describe("Xverse adapter", () => {
  it("returns all deduplicated accounts from getAccounts", async () => {
    globalThis.window.XverseProviders = {
      BitcoinProvider: {
        async request(method) {
          assert.equal(method, "getAccounts");
          return {
            jsonrpc: "2.0",
            result: [
              { address: "3PayAddr", publicKey: "02pay", purpose: "payment", addressType: "p2sh" },
              { address: "bc1pOrdAddr", publicKey: "02ord", purpose: "ordinals", addressType: "p2tr" },
              { address: "3PayAddr", publicKey: "02pay", purpose: "payment", addressType: "p2sh" },
            ],
          };
        },
      },
    };
    const accounts = await connectWallet("xverse");
    assert.equal(accounts.length, 2);
    assert.deepEqual(accounts[0], {
      address: "3PayAddr",
      publicKey: "02pay",
      addressType: "p2sh",
      purpose: "payment",
    });
    assert.deepEqual(accounts[1], {
      address: "bc1pOrdAddr",
      publicKey: "02ord",
      addressType: "p2tr",
      purpose: "ordinals",
    });
  });

  it("falls back to getAddresses on JSON-RPC -32601", async () => {
    const calls = [];
    globalThis.window.XverseProviders = {
      BitcoinProvider: {
        async request(method) {
          calls.push(method);
          if (method === "getAccounts") {
            return { jsonrpc: "2.0", error: { code: -32601, message: "METHOD_NOT_FOUND" } };
          }
          return {
            jsonrpc: "2.0",
            result: {
              addresses: [{ address: "bc1qlegacy", purpose: "payment", addressType: "p2wpkh" }],
            },
          };
        },
      },
    };
    const accounts = await connectWallet("xverse");
    assert.deepEqual(calls, ["getAccounts", "getAddresses"]);
    assert.equal(accounts.length, 1);
    assert.equal(accounts[0].address, "bc1qlegacy");
  });

  it("maps user rejection codes to a clean message", async () => {
    for (const code of [-32000, 4001]) {
      globalThis.window.XverseProviders = {
        BitcoinProvider: {
          async request() {
            return { jsonrpc: "2.0", error: { code, message: "denied" } };
          },
        },
      };
      await assert.rejects(connectWallet("xverse"), /User rejected the request/);
    }
  });

  it("signs messages with default, BIP322, or ECDSA and signs PSBTs", async () => {
    const seen = [];
    globalThis.window.XverseProviders = {
      BitcoinProvider: {
        async request(method, params) {
          seen.push({ method, params });
          if (method === "signMessage") return { result: { signature: "sig123" } };
          if (method === "signPsbt") return { result: { psbt: "signed-psbt" } };
          return { error: { code: -32601, message: "unknown" } };
        },
      },
    };

    const defaultSig = await signWalletMessage("xverse", "3PayAddr", "hello", undefined);
    assert.equal(defaultSig, "sig123");
    assert.deepEqual(seen[0], {
      method: "signMessage",
      params: { address: "3PayAddr", message: "hello" },
    });

    const sig = await signWalletMessage("xverse", "bc1pord", "hello", "BIP322");
    assert.equal(sig, "sig123");
    assert.deepEqual(seen[1], {
      method: "signMessage",
      params: { address: "bc1pord", message: "hello", protocol: "BIP322" },
    });

    const ecdsaSig = await signWalletMessage("xverse", "3PayAddr", "hello", "ECDSA");
    assert.equal(ecdsaSig, "sig123");
    assert.deepEqual(seen[2], {
      method: "signMessage",
      params: { address: "3PayAddr", message: "hello", protocol: "ECDSA" },
    });

    const psbt = await signWalletPsbt("xverse", "cHNidP8=", '{"bc1pord":[0]}');
    assert.equal(psbt, "signed-psbt");
    assert.deepEqual(seen[3], {
      method: "signPsbt",
      params: { psbt: "cHNidP8=", broadcast: false, signInputs: { bc1pord: [0] } },
    });
  });

  it("rejects empty accounts, malformed responses, and missing provider", async () => {
    await assert.rejects(connectWallet("xverse"), /Xverse wallet is not installed/);

    globalThis.window.XverseProviders = {
      BitcoinProvider: {
        async request() {
          return { result: [] };
        },
      },
    };
    await assert.rejects(connectWallet("xverse"), /No Bitcoin accounts returned/);

    globalThis.window.XverseProviders = {
      BitcoinProvider: {
        async request(method) {
          if (method === "getAccounts") return {};
          if (method === "signMessage") return { result: {} };
          if (method === "signPsbt") return { result: {} };
          return {};
        },
      },
    };
    await assert.rejects(connectWallet("xverse"), /Unexpected response from Xverse/);
    await assert.rejects(signWalletMessage("xverse", "bc1p", "hi"), /did not return a signature/);
    await assert.rejects(signWalletPsbt("xverse", "cHNidA=="), /did not return a signed PSBT/);
  });
});

describe("unsupported wallets", () => {
  it("rejects unknown wallet IDs", async () => {
    await assert.rejects(connectWallet("unknown"), /Unsupported browser wallet/);
    await assert.rejects(signWalletMessage("unknown", "a", "m"), /Unsupported browser wallet/);
    await assert.rejects(signWalletPsbt("unknown", "cHNidA=="), /Unsupported browser wallet/);
  });
});
