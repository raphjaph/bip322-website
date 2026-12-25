import React, { useState } from "react";
import FormWrapper from "@/components/FormWrapper";
import { BaseInput } from "@/components/ui/base-input";
import { BaseButton } from "@/components/ui/base-button";
import { cn } from "@/lib/utils";
import type {
  VerificationResultState,
  VerifyFormState,
} from "@/hooks/useVerifyMessage";
import { BaseTextarea } from "./ui/base-textarea";

interface VerifyFormProps {
  formData: VerifyFormState;
  verificationResult: VerificationResultState | null;
  isWasmInitialized: boolean;
  onSubmit: (e: React.FormEvent) => void;
  onInputChange: (
    e: React.ChangeEvent<HTMLInputElement | HTMLTextAreaElement>
  ) => void;
  onReset: () => void;
}

const VerifyForm = ({
  formData,
  verificationResult,
  isWasmInitialized,
  onSubmit,
  onInputChange,
  onReset,
}: VerifyFormProps) => {
  const [isVisible, setIsVisible] = useState(false);

  if (!isVisible) {
    return (
      <BaseButton variant="large" onClick={() => setIsVisible(true)}>
        verify
      </BaseButton>
    );
  }

  return (
    <div className="w-full transition-all duration-300 ease-in-out">
      <div className="w-full backdrop-blur rounded-xl animate-in fade-in slide-in-from-bottom-4">
        <FormWrapper
          title="verify message"
          onBack={!verificationResult ? () => setIsVisible(false) : undefined}
          onReset={verificationResult ? onReset : undefined}
        >
          <form
            onSubmit={onSubmit}
            className="flex flex-col gap-[calc(var(--size)*0.06)] h-full"
          >
            <BaseInput
              type="text"
              id="address"
              placeholder="address"
              value={formData.address}
              onChange={onInputChange}
              data-default={formData.address}
              required
              tooltipLabel="address"
            />

            <BaseTextarea
              id="message"
              placeholder="message"
              value={formData.message}
              onChange={onInputChange}
              data-default={formData.message}
              required
              tooltipLabel="message"
              variant="two-lines"
            />

            <BaseInput
              type="text"
              id="signature"
              placeholder="signature"
              value={formData.signature}
              onChange={onInputChange}
              data-default={formData.signature}
              required
              tooltipLabel="signature"
            />

            {verificationResult === null ? (
              <BaseButton
                variant="default"
                type="submit"
                disabled={!isWasmInitialized}
              >
                verify
              </BaseButton>
            ) : (
              <div className="flex flex-col gap-[calc(var(--size)*0.04)]">
                <BaseInput
                  type="text"
                  id="verification-result"
                  value={verificationResult.status}
                  variant="verification"
                  verificationResult={verificationResult.status}
                  readOnly
                />
                {verificationResult.detail && (
                  <div
                    id="verification-detail"
                    role="status"
                    className={cn(
                      "common-component verification-detail",
                      verificationResult.status === "inconclusive"
                        ? "verification-detail-inconclusive"
                        : "verification-detail-error"
                    )}
                  >
                    {verificationResult.detail}
                  </div>
                )}
              </div>
            )}
          </form>
        </FormWrapper>
      </div>
    </div>
  );
};

export default VerifyForm;
