import { useState } from 'react';
import { verify, VerificationStatus } from "@/bip322.js";
import type { VerificationOutcome } from "@/components/ui/base-input";

export type { VerificationOutcome };

export interface VerificationResultState {
  status: VerificationOutcome;
  detail: string | null;
}

export interface VerifyFormState {
  address: string;
  message: string;
  signature: string;
  verificationResult: VerificationResultState | null;
}

interface VerifyMessageActions {
  handleChange: (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => void;
  handleVerify: (e: React.FormEvent) => void;
  reset: () => void;
}

export const useVerifyMessage = (): [VerifyFormState, VerifyMessageActions] => {
  const [state, setState] = useState<VerifyFormState>({
    address: "",
    message: "",
    signature: "",
    verificationResult: null,
  });

  const handleChange = (e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    setState(prev => ({
      ...prev,
      [e.target.id]: e.target.value,
      verificationResult: null,
    }));
  };

  const handleVerify = (e: React.FormEvent) => {
    e.preventDefault();

    try {
      const result = verify(state.address, state.message, state.signature);
      let verificationResult: VerificationResultState;
      try {
        switch (result.status) {
          case VerificationStatus.Valid:
            verificationResult = {
              status: "valid",
              detail: null,
            };
            break;
          case VerificationStatus.Inconclusive:
            verificationResult = {
              status: "inconclusive",
              detail:
                "Validator could not establish full consensus validity; proof is neither accepted nor rejected.",
            };
            break;
          case VerificationStatus.Invalid:
            verificationResult = {
              status: "invalid",
              detail: result.error ?? "Proof failed verification.",
            };
            break;
        }
      } finally {
        result.free();
      }

      setState(prev => ({
        ...prev,
        verificationResult,
      }));
    } catch (error) {
      console.error("Verification failed:", error);
      setState(prev => ({
        ...prev,
        verificationResult: {
          status: "error",
          detail: error instanceof Error ? error.message : "Verification failed",
        },
      }));
    }
  };

  const reset = () => {
    setState({
      address: "",
      message: "",
      signature: "",
      verificationResult: null,
    });
  };

  return [
    state,
    { handleChange, handleVerify, reset }
  ];
};