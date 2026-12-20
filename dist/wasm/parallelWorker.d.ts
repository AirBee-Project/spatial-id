/** `wasm-bindgen-rayon` の `wbg_rayon_PoolBuilder` と互換な最小インターフェース。 */
export interface PoolBuilder {
    numThreads(): number;
    receiver(): number;
    build(): void;
}
/**
 * `wasm-bindgen-rayon` がプール初期化時に呼び出すワーカー起動フック。
 */
export declare function startWorkers(module: WebAssembly.Module, memory: WebAssembly.Memory, builder: PoolBuilder): Promise<void>;
