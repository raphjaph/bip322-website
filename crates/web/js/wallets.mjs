function getXverseProvider() {
  const provider = window.XverseProviders?.BitcoinProvider;
  return provider && typeof provider.request === "function" ? provider : null;
}

async function xverseRequest(provider, method, params) {
  const resp = await provider.request(method, params);
  if (resp?.error) {
    const code = resp.error.code;
    const err = new Error(
      code === -32000 || code === 4001
        ? "User rejected the request"
        : resp.error.message || `Xverse error (${method})`
    );
    err.code = code;
    throw err;
  }
  if (resp && resp.result !== undefined) {
    return resp.result;
  }
  throw new Error(`Unexpected response from Xverse (${method})`);
}

function normalizeAccounts(accounts) {
  if (!Array.isArray(accounts)) {
    throw new Error("No Bitcoin accounts returned by wallet");
  }
  const seen = new Set();
  const normalized = [];
  for (const a of accounts) {
    if (!a || typeof a.address !== "string" || !a.address || seen.has(a.address)) {
      continue;
    }
    seen.add(a.address);
    normalized.push({
      address: a.address,
      publicKey: a.publicKey || "",
      addressType: a.addressType || "",
      purpose: a.purpose || "",
    });
  }
  if (normalized.length === 0) {
    throw new Error("No Bitcoin accounts returned by wallet");
  }
  return normalized;
}

export function isWalletInstalled(walletId) {
  switch (walletId) {
    case "xverse":
      return getXverseProvider() !== null;
    default:
      return false;
  }
}

export async function connectWallet(walletId) {
  switch (walletId) {
    case "xverse": {
      const provider = getXverseProvider();
      if (!provider) throw new Error("Xverse wallet is not installed");
      let accounts;
      try {
        accounts = await xverseRequest(provider, "getAccounts", {
          purposes: ["ordinals", "payment"],
          message: "Connect to bip322.rs",
        });
      } catch (err) {
        // Fallback for older Xverse versions exposing getAddresses
        if (
          err?.code === -32601 ||
          /not found/i.test(String(err?.message || ""))
        ) {
          const res = await xverseRequest(provider, "getAddresses", {
            purposes: ["ordinals", "payment"],
            message: "Connect to bip322.rs",
          });
          accounts = res?.addresses || res;
        } else {
          throw err;
        }
      }
      return normalizeAccounts(accounts);
    }

    default:
      throw new Error(`Unsupported browser wallet: ${walletId}`);
  }
}

export async function signWalletMessage(walletId, address, message, protocol) {
  switch (walletId) {
    case "xverse": {
      const provider = getXverseProvider();
      if (!provider) throw new Error("Xverse wallet is not installed");
      const params = { address, message };
      if (protocol) {
        params.protocol = protocol;
      }
      const result = await xverseRequest(provider, "signMessage", params);
      if (!result?.signature) {
        throw new Error("Xverse did not return a signature");
      }
      return result.signature;
    }

    default:
      throw new Error(`Unsupported browser wallet: ${walletId}`);
  }
}

export async function signWalletPsbt(walletId, psbtBase64, signInputsJson) {
  switch (walletId) {
    case "xverse": {
      const provider = getXverseProvider();
      if (!provider) throw new Error("Xverse wallet is not installed");
      const params = { psbt: psbtBase64, broadcast: false };
      if (signInputsJson) {
        params.signInputs = JSON.parse(signInputsJson);
      }
      const result = await xverseRequest(provider, "signPsbt", params);
      if (!result?.psbt) {
        throw new Error("Xverse did not return a signed PSBT");
      }
      return result.psbt;
    }

    default:
      throw new Error(`Unsupported browser wallet: ${walletId}`);
  }
}
