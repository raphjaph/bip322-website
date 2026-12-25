function getXverseProvider() {
  const provider = window.XverseProviders?.BitcoinProvider;
  return provider && typeof provider.request === "function" ? provider : null;
}

function getPhantomProvider() {
  const provider = window.phantom?.bitcoin;
  return provider && typeof provider.requestAccounts === "function"
    ? provider
    : null;
}

function bytesToBase64(bytes) {
  let binary = "";
  const chunkSize = 0x8000;
  for (let i = 0; i < bytes.length; i += chunkSize) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunkSize));
  }
  return btoa(binary);
}

function base64ToBytes(b64) {
  const binary = atob(b64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes;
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

function pickPreferredAccount(accounts) {
  if (!Array.isArray(accounts) || accounts.length === 0) {
    throw new Error("No Bitcoin accounts returned by wallet");
  }
  return (
    accounts.find((a) => a.purpose === "ordinals") ||
    accounts.find((a) => a.purpose === "payment") ||
    accounts[0]
  );
}

export function isWalletInstalled(walletId) {
  switch (walletId) {
    case "xverse":
      return getXverseProvider() !== null;
    case "phantom":
      return getPhantomProvider() !== null;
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
      const account = pickPreferredAccount(accounts);
      return {
        address: account.address,
        publicKey: account.publicKey || "",
        addressType: account.addressType || "",
        purpose: account.purpose || "",
      };
    }

    case "phantom": {
      const provider = getPhantomProvider();
      if (!provider) throw new Error("Phantom Bitcoin provider is not available");
      const accounts = await provider.requestAccounts();
      const account = pickPreferredAccount(accounts);
      return {
        address: account.address,
        publicKey: account.publicKey || "",
        addressType: account.addressType || "",
        purpose: account.purpose || "",
      };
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
      const result = await xverseRequest(provider, "signMessage", {
        address,
        message,
        protocol: protocol || "BIP322",
      });
      if (!result?.signature) {
        throw new Error("Xverse did not return a signature");
      }
      return result.signature;
    }

    case "phantom": {
      const provider = getPhantomProvider();
      if (!provider) throw new Error("Phantom Bitcoin provider is not available");
      const bytes = new TextEncoder().encode(message);
      const result = await provider.signMessage(address, bytes);
      if (!result?.signature) {
        throw new Error("Phantom did not return a signature");
      }
      if (typeof result.signature === "string") {
        return result.signature;
      }
      return bytesToBase64(new Uint8Array(result.signature));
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

    case "phantom": {
      const provider = getPhantomProvider();
      if (!provider) throw new Error("Phantom Bitcoin provider is not available");
      const bytes = base64ToBytes(psbtBase64);
      const options = signInputsJson
        ? { inputsToSign: JSON.parse(signInputsJson) }
        : {};
      const signed = await provider.signPSBT(bytes, options);
      return bytesToBase64(new Uint8Array(signed));
    }

    default:
      throw new Error(`Unsupported browser wallet: ${walletId}`);
  }
}
