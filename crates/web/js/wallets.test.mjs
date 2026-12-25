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
    assert.equal(isWalletInstalled("phantom"), false);
    assert.equal(isWalletInstalled("sparrow"), false);
  });

  it("rejects partial or non-callable provider stubs", () => {
    globalThis.window = {
      XverseProviders: { BitcoinProvider: {} },
      phantom: { bitcoin: {} },
    };
    assert.equal(isWalletInstalled("xverse"), false);
    assert.equal(isWalletInstalled("phantom"), false);
  });

  it("detects valid Xverse and Phantom providers", () => {
    globalThis.window = {
      XverseProviders: { BitcoinProvider: { request() {} } },
      phantom: { bitcoin: { requestAccounts() {} } },
    };
    assert.equal(isWalletInstalled("xverse"), true);
    assert.equal(isWalletInstalled("phantom"), true);
  });
});

describe("Xverse adapter", () => {
  it("prefers ordinals account and falls back to payment", async () => {
    globalThis.window.XverseProviders = {
      BitcoinProvider: {
        async request(method) {
          assert.equal(method, "getAccounts");
          return {
            jsonrpc: "2.0",
            result: [
              { address: "bc1qpay", publicKey: "02pay", purpose: "payment", addressType: "p2wpkh" },
              { address: "bc1pord", publicKey: "02ord", purpose: "ordinals", addressType: "p2tr" },
            ],
          };
        },
      },
    };
    const acct = await connectWallet("xverse");
    assert.equal(acct.address, "bc1pord");
    assert.equal(acct.purpose, "ordinals");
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
              addresses: [{ address: "bc1qlegacy", purpose: "payment" }],
            },
          };
        },
      },
    };
    const acct = await connectWallet("xverse");
    assert.deepEqual(calls, ["getAccounts", "getAddresses"]);
    assert.equal(acct.address, "bc1qlegacy");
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

  it("signs messages and PSBTs with expected params", async () => {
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

    const sig = await signWalletMessage("xverse", "bc1pord", "hello", "BIP322");
    assert.equal(sig, "sig123");
    assert.deepEqual(seen[0], {
      method: "signMessage",
      params: { address: "bc1pord", message: "hello", protocol: "BIP322" },
    });

    const psbt = await signWalletPsbt("xverse", "cHNidP8=", '{"bc1pord":[0]}');
    assert.equal(psbt, "signed-psbt");
    assert.deepEqual(seen[1], {
      method: "signPsbt",
      params: { psbt: "cHNidP8=", broadcast: false, signInputs: { bc1pord: [0] } },
    });
  });

  it("rejects malformed responses and missing provider", async () => {
    await assert.rejects(connectWallet("xverse"), /Xverse wallet is not installed/);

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

describe("Phantom adapter", () => {
  it("connects and encodes Uint8Array signatures to base64", async () => {
    let signedArgs;
    globalThis.window.phantom = {
      bitcoin: {
        async requestAccounts() {
          return [{ address: "bc1pphantom", publicKey: "02ph", purpose: "ordinals", addressType: "p2tr" }];
        },
        async signMessage(address, bytes) {
          signedArgs = { address, bytes };
          return { signature: new Uint8Array([1, 2, 3, 4]) };
        },
      },
    };

    const acct = await connectWallet("phantom");
    assert.equal(acct.address, "bc1pphantom");

    const sig = await signWalletMessage("phantom", acct.address, "hello ₿");
    assert.equal(signedArgs.address, "bc1pphantom");
    assert.equal(new TextDecoder().decode(signedArgs.bytes), "hello ₿");
    assert.equal(sig, btoa(String.fromCharCode(1, 2, 3, 4)));
  });

  it("passes through string signatures and roundtrips PSBT bytes", async () => {
    let psbtInput;
    globalThis.window.phantom = {
      bitcoin: {
        async requestAccounts() {
          return [];
        },
        async signMessage() {
          return { signature: "already-base64" };
        },
        async signPSBT(bytes, options) {
          psbtInput = { bytes, options };
          return new Uint8Array([9, 8, 7]);
        },
      },
    };

    const sig = await signWalletMessage("phantom", "bc1p", "hi");
    assert.equal(sig, "already-base64");

    const inputB64 = btoa(String.fromCharCode(0x70, 0x73, 0x62, 0x74));
    const signedB64 = await signWalletPsbt("phantom", inputB64, '[{"address":"bc1p","signingIndexes":[0]}]');
    assert.deepEqual([...psbtInput.bytes], [0x70, 0x73, 0x62, 0x74]);
    assert.deepEqual(psbtInput.options, { inputsToSign: [{ address: "bc1p", signingIndexes: [0] }] });
    assert.equal(signedB64, btoa(String.fromCharCode(9, 8, 7)));
  });

  it("rejects missing provider and empty accounts", async () => {
    await assert.rejects(connectWallet("phantom"), /Phantom Bitcoin provider is not available/);

    globalThis.window.phantom = {
      bitcoin: {
        async requestAccounts() {
          return [];
        },
      },
    };
    await assert.rejects(connectWallet("phantom"), /No Bitcoin accounts returned/);
  });
});

describe("unsupported wallets", () => {
  it("rejects unknown wallet IDs", async () => {
    await assert.rejects(connectWallet("unknown"), /Unsupported browser wallet/);
    await assert.rejects(signWalletMessage("unknown", "a", "m"), /Unsupported browser wallet/);
    await assert.rejects(signWalletPsbt("unknown", "cHNidA=="), /Unsupported browser wallet/);
  });
});
