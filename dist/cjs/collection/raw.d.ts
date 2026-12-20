import { FlexId } from "../spatial-id/flexId.js";
import { RangeId } from "../spatial-id/rangeId.js";
import type { SpatialId } from "../spatial-id/spatialId.js";
import type { AllowedIntervals } from "../time/allowedIntervals.js";
export { decodeIds, type RawHttpMap, type RawMap, type RawQuery, type RawSet, wasm, } from "../wasm/runtime.js";
/** Wasm の値を持ち、その解放を受け持つ。 */
export declare class RawOwner<R extends {
    free(): void;
}> {
    private current;
    constructor(raw: R);
    /** 解放済みの値を Wasm に渡すと、受け取った側の借用が戻らずに使えなくなるので、渡す前に例外を投げる。 */
    get raw(): R;
    dispose(): void;
}
export declare function encodeId(id: SpatialId): Float64Array;
/** `values` の `n` 番目の {@link FlexId} だけを直す。全体を直さずに、取り出すときに1つずつ直すために使う。 */
export declare function decodeFlexIdAt(values: Float64Array, n: number): FlexId;
/** `values` の `n` 番目の {@link RangeId} だけを直す。 */
export declare function decodeRangeIdAt(values: Float64Array, n: number): RangeId;
/** {@link AllowedIntervals} は候補の秒数の列で渡す。 */
export declare function encodeIntervals(intervals: AllowedIntervals): Float64Array;
/** Wasm 側は相対 URL を解決できないので、ブラウザではページの URL を基準に絶対 URL にしてから渡す。 */
export declare function resolveUrl(url: string | URL): string;
