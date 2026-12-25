/* tslint:disable */
/* eslint-disable */

export class VerificationResult {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    get error(): string | undefined;
    set error(value: string | null | undefined);
    status: VerificationStatus;
}

export enum VerificationStatus {
    Valid = 0,
    Inconclusive = 1,
    Invalid = 2,
}

export function verify(address: string, message: string, signature: string): VerificationResult;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_get_verificationresult_error: (a: number) => [number, number];
    readonly __wbg_get_verificationresult_status: (a: number) => number;
    readonly __wbg_set_verificationresult_error: (a: number, b: number, c: number) => void;
    readonly __wbg_set_verificationresult_status: (a: number, b: number) => void;
    readonly __wbg_verificationresult_free: (a: number, b: number) => void;
    readonly verify: (a: number, b: number, c: number, d: number, e: number, f: number) => number;
    readonly rustsecp256k1_v0_10_0_default_error_callback_fn: (a: number, b: number) => void;
    readonly rustsecp256k1_v0_10_0_default_illegal_callback_fn: (a: number, b: number) => void;
    readonly rustsecp256k1_v0_10_0_context_create: (a: number) => number;
    readonly rustsecp256k1_v0_10_0_context_destroy: (a: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
