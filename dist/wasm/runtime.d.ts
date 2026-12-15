import { RangeId } from "../spatial-id/rangeId.js";
import { SingleId } from "../spatial-id/singleId.js";
export interface RawMap {
    free(): void;
    insert(id: Float64Array, value: unknown): void;
    get(id: Float64Array): [Float64Array, unknown[]];
    remove(id: Float64Array): [Float64Array, unknown[]];
    getOverlapping(id: Float64Array): [Float64Array, unknown[]];
    removeOverlapping(id: Float64Array): [Float64Array, unknown[]];
    spatialFaceNeighbors(id: Float64Array): [Float64Array, unknown[]];
    timeInterval(allowedIntervals: Float64Array): [Float64Array, unknown[]];
    count(): number;
    isEmpty(): boolean;
    clear(): void;
    entries(): [Float64Array, unknown[]];
}
export interface RawSet {
    free(): void;
    insert(id: Float64Array): void;
    get(id: Float64Array): Float64Array;
    remove(id: Float64Array): Float64Array;
    getOverlapping(id: Float64Array): Float64Array;
    removeOverlapping(id: Float64Array): Float64Array;
    spatialFaceNeighbors(id: Float64Array): Float64Array;
    timeInterval(allowedIntervals: Float64Array): Float64Array;
    union(other: RawSet): RawSet;
    intersection(other: RawSet): RawSet;
    difference(other: RawSet): RawSet;
    count(): number;
    isEmpty(): boolean;
    clear(): void;
    ids(): Float64Array;
}
export interface RawHttpMap {
    free(): void;
    get(id: Float64Array): Promise<[Float64Array, unknown[]]>;
    getOverlapping(id: Float64Array): Promise<[Float64Array, unknown[]]>;
    iter(): RawHttpIter;
    timeInterval(allowedIntervals: Float64Array): RawHttpIter;
    count(): Promise<number>;
    isEmpty(): boolean;
}
export interface RawHttpIter {
    free(): void;
    next(): Promise<[Float64Array, unknown[]] | undefined>;
}
export interface RawQuery {
    free(): void;
    bindMap(name: string, map: RawMap): void;
    bindHttpMap(name: string, map: RawHttpMap): void;
    validate(): void;
    get(targets: Float64Array | undefined, overlapping: boolean): [Float64Array, unknown[]];
    toMap(): RawMap;
    toSet(): RawSet;
    getAsync(targets: Float64Array | undefined, overlapping: boolean, signal: AbortSignal | undefined): Promise<[Float64Array, unknown[]]>;
    toMapAsync(signal: AbortSignal | undefined): Promise<RawMap>;
    toSetAsync(signal: AbortSignal | undefined): Promise<RawSet>;
}
export interface WasmBackend {
    readonly Query: new (planJson: string) => RawQuery;
    readonly SpatialIdMap: (new () => RawMap) & {
        fromSet(set: RawSet): RawMap;
    };
    readonly SpatialIdSet: (new () => RawSet) & {
        fromMap(map: RawMap): RawSet;
    };
    readonly HttpSpatialIdMap: {
        open(url: string, valueType: string): Promise<RawHttpMap>;
        openEnum(url: string, variants: string[]): Promise<RawHttpMap>;
        valueType(url: string): Promise<unknown>;
    };
    readonly geometryLineCoverSingleIds: (coords: Float64Array, z: number) => Float64Array;
    readonly geometryTriangleArea: (coords: Float64Array) => number;
    readonly geometryTriangleCoverSingleIds: (coords: Float64Array, z: number) => Float64Array;
    readonly geometryPolygonCreate: (coords: Float64Array, epsilonM: number) => Float64Array;
    readonly geometryPolygonExpandTriangles: (coords: Float64Array) => Float64Array;
    readonly geometryPolygonCoverSingleIds: (coords: Float64Array, z: number) => Float64Array;
    readonly geometrySolidValidate: (coords: Float64Array, ringLens: Uint32Array, epsilonM: number) => void;
    readonly geometrySolidCoverSingleIds: (coords: Float64Array, ringLens: Uint32Array, epsilonM: number, z: number) => Float64Array;
    readonly geometrySolidCoverRangeIds: (coords: Float64Array, ringLens: Uint32Array, epsilonM: number, z: number) => Float64Array;
    readonly geometrySphereCoverSingleIds: (lat: number, lon: number, alt: number, radiusM: number, z: number) => Float64Array;
    readonly geometryCylinderRoughSurfacesWithZ: (coords: Float64Array, radiusM: number, z: number) => [Float64Array, Uint32Array];
    readonly geometryCylinderCoverSingleIds: (coords: Float64Array, radiusM: number, z: number) => Float64Array;
    readonly geometryCylinderCoverRangeIds: (coords: Float64Array, radiusM: number, z: number) => Float64Array;
    readonly geometryTubeCoverSingleIds: (coords: Float64Array, radiusM: number, z: number) => Float64Array;
}
/**
 * 初期化済みの Wasm バックエンドを返す（未初期化なら単一スレッド版を同期で読み込む）。
 */
export declare function wasm(): WasmBackend;
/**
 * Wasm の並列実行を有効にし、ワーカースレッドプールを準備する。
 *
 * 使う場合は、最初にコレクション、{@link query!Query}、または {@link geometry!} の図形変換を使う前に `await` する。
 * 単一スレッド版がすでに読み込まれている状態で呼ぶと例外を投げる。
 * `SharedArrayBuffer` やワーカーが使えない環境では単一スレッド版のまま `false` を返す。
 * 2回目以降の呼び出しでは初回の結果をそのまま返す。
 *
 * @param threads 使うワーカー数。省くと環境に応じた値（既定の上限 32）を使う。
 * @returns 並列実行が有効になれば `true`、単一スレッドのままなら `false`。
 * @throws `RangeError` `threads` が 1 以上の整数でないとき
 * @throws `Error` すでに単一スレッド版の Wasm が初期化されているとき
 */
export declare function enableParallel(threads?: number): Promise<boolean>;
/**
 * Wasm とやりとりする数値列を、1つの ID が占める要素数ごとに区切って `decode` で直す。
 *
 * - {@link RangeId}: `[z, f0, f1, x0, x1, y0, y1, i, t0, t1]`
 * - {@link FlexId}: `[fz, f, xz, x, yz, y, tz, t]`
 * - {@link SingleId}: `[z, f, x, y, i, t]`
 */
export declare function decodeAll<T>(values: Float64Array, fields: number, decode: (at: (k: number) => number) => T): T[];
export declare function decodeIds(values: Float64Array): RangeId[];
export declare function decodeSingleIds(values: Float64Array): SingleId[];
