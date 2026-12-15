import { SpatialIdMap as HttpSpatialIdMap } from "../collection/http/spatialIdMap.js";
import { SpatialIdIter } from "../collection/iter.js";
import { SpatialIdMap, type SpatialIdValue } from "../collection/mem/spatialIdMap.js";
import { SpatialIdSet } from "../collection/mem/spatialIdSet.js";
import type { FlexId } from "../spatial-id/flexId.js";
import type { SpatialId } from "../spatial-id/spatialId.js";
/**
 * 同じ場所に複数の値が重なったときに、1つにまとめる規則。
 *
 * - `overwrite`: 後から来た値を採る
 * - `keepExisting`: 先にあった値を採る
 * - `sum`: 和を採る
 * - `max`: 大きい方を採る
 * - `min`: 小さい方を採る
 * - `average`: 平均を採る。整数で割り、端数は切り捨てる
 * - `saturatingSub`: 先にあった値から後から来た値を引く。0 を下回るときは 0 にする
 *
 * `overwrite` と `keepExisting` のほかは、値が数値の {@link Query} でだけ使える。
 */
export type MergePolicy = "overwrite" | "keepExisting" | "sum" | "max" | "min" | "average" | "saturatingSub";
/**
 * 減衰で、距離 `d` に応じて値を減らす割合。半径を `r` とする。
 *
 * - `linear`: `(r - d) / r`。距離に比例して減る
 * - `quadraticIn`: `1 - (d / r)²`。近くではゆっくり、遠くで急に減る
 * - `quadraticOut`: `((r - d) / r)²`。近くで急に、遠くではゆっくり減る
 */
export type FalloffPattern = "linear" | "quadraticIn" | "quadraticOut";
/**
 * 値が数値なら {@link MergePolicy} のすべて、そうでなければ値の型を問わない規則だけを受け付ける。
 *
 * @inline
 */
type PolicyFor<V> = [V] extends [number] ? MergePolicy : "overwrite" | "keepExisting";
/**
 * メモリ上のコレクションだけを入力にした {@link Query} の読み方。評価の結果をそのまま返す。
 */
export interface ReadSync {
    /** 読み方を型で区別するためだけにあり、値は持たない。 */
    readonly sync: true;
}
/**
 * HTTP のコレクションを入力に含む {@link Query} の読み方。評価の結果を Promise で返す。
 */
export interface ReadAsync {
    /** 読み方を型で区別するためだけにあり、値は持たない。 */
    readonly async: true;
}
/** {@link Query} の読み方。{@link ReadSync} か {@link ReadAsync}。 */
export type ReadMode = ReadSync | ReadAsync;
/**
 * 2つの読み方を組み合わせた読み方。どちらかが {@link ReadAsync} なら {@link ReadAsync}。
 *
 * @inline
 */
type Join<A extends ReadMode, B extends ReadMode> = [A | B] extends [ReadSync] ? ReadSync : ReadAsync;
/**
 * 読み方 `M` の Query を評価した結果。{@link ReadAsync} なら Promise で返す。
 *
 * @inline
 */
type Output<M extends ReadMode, T> = M extends ReadAsync ? Promise<T> : T;
/**
 * 値の型を問わない HTTP のマップ。
 *
 * @inline
 */
type AnyHttpMap = HttpSpatialIdMap<SpatialIdValue>;
/**
 * 二項演算の相手。{@link Query} か、そのまま {@link Query} の入力にできるコレクション。
 *
 * @inline
 */
type Source<V extends SpatialIdValue> = Query<V, ReadMode> | SpatialIdMap<V> | HttpSpatialIdMap<V>;
/**
 * 二項演算の相手 `S` の読み方。
 *
 * @inline
 */
type ModeOf<S> = S extends Query<infer _, infer M> ? M : S extends AnyHttpMap ? ReadAsync : ReadSync;
/**
 * 評価のオプション。
 *
 * @inline
 */
interface EvaluateOptions {
    /**
     * 評価を中断するシグナル。中断されると `signal.reason` で失敗する。
     * {@link ReadSync} の Query は評価を始める前にだけ確かめる。
     */
    signal?: AbortSignal;
}
/**
 * {@link SpatialIdMap} を入力に、演算を組み合わせて変換するクエリ。
 *
 * コレクションの `query()` か {@link Query.from} で作り、演算のメソッドをつなげて組み立てる。
 * 演算のメソッドは新しい {@link Query} を返し、元の {@link Query} は変わらない。
 * {@link Query.get} や {@link Query.toMap} を呼んだときに評価し、入力のコレクションはその時点の中身を使う。
 *
 * ```ts
 * const risk = obstacles
 *   .query()
 *   .falloffX(20, 5, "max")
 *   .merge(weather, "sum")
 *   .toMap();
 * ```
 *
 * 数値の演算（{@link Query.falloffX} など）と、数値の規則（`sum` など）は、値が `number` のときだけ使える。
 * 評価の途中で `number` でない値に出会うと、`TypeError` を投げる。
 * 結果が安全な整数（`Number.isSafeInteger`）の範囲を超えたときは、`RangeError` を投げる。
 *
 * @typeParam V 値の型。
 * @typeParam M 読み方。HTTP のコレクションを入力に含むと {@link ReadAsync} になり、評価の結果を Promise で返す。
 */
export declare class Query<V extends SpatialIdValue = SpatialIdValue, M extends ReadMode = ReadSync> {
    private readonly plan;
    private readonly sources;
    /** 型の `M` は実行時には残らないので、評価の仕方を選ぶために持つ。 */
    private readonly async;
    private readonly mode;
    private constructor();
    /**
     * `source` を入力にした {@link Query} を作る。
     *
     * 評価は {@link Query.get} などを呼んだときに行い、その時点の中身を使う。
     */
    static from<V extends SpatialIdValue>(source: SpatialIdMap<V>): Query<V, ReadSync>;
    /** HTTP のマップを入力にした {@link Query} を作る。評価は Promise で返す。 */
    static from<V extends SpatialIdValue>(source: HttpSpatialIdMap<V>): Query<V, ReadAsync>;
    private static of;
    private static encodeTargets;
    private static toJsonValue;
    private wrap;
    private shift;
    /** ズームレベル `z` のインデックスで、F 方向へ `index` 個分だけ平行移動する。 */
    shiftF(z: number, index: number): Query<V, M>;
    /** ズームレベル `z` のインデックスで、X 方向へ `index` 個分だけ平行移動する。 */
    shiftX(z: number, index: number): Query<V, M>;
    /** ズームレベル `z` のインデックスで、Y 方向へ `index` 個分だけ平行移動する。 */
    shiftY(z: number, index: number): Query<V, M>;
    /**
     * 空間3軸（F・X・Y）をズームレベル `z` まで粗くし、同じ ID にまとまる値を `policy` で1つにする。
     *
     * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
     */
    zoomOutFxy(z: number, policy: PolicyFor<V>): Query<V, M>;
    private extrude;
    /**
     * ズームレベル `z` の F の範囲 `[start, end]` へ引き延ばし、重なる値を `policy` で1つにする。
     *
     * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
     */
    extrudeF(z: number, start: number, end: number, policy: PolicyFor<V>): Query<V, M>;
    /** {@link Query.extrudeF} と同じだが、X 方向へ引き延ばす。 */
    extrudeX(z: number, start: number, end: number, policy: PolicyFor<V>): Query<V, M>;
    /** {@link Query.extrudeF} と同じだが、Y 方向へ引き延ばす。 */
    extrudeY(z: number, start: number, end: number, policy: PolicyFor<V>): Query<V, M>;
    private falloff;
    /**
     * ズームレベル `z` のインデックスで、F 方向へ値を減らしながら `radius` 個分だけ広げる。広げた値は距離 `radius` で 0 になる。
     * 重なる値は `policy` で1つにする。
     *
     * `options.pattern` で減らし方を選ぶ（既定は `linear`）。
     * `options.direction` に `upper`（座標の大きい側）か `lower`（小さい側）を渡すと、その側にだけ広げる。省くと両側に広げる。
     */
    falloffF(this: Query<number, M>, z: number, radius: number, policy: MergePolicy, options?: FalloffOptions): Query<number, M>;
    /** {@link Query.falloffF} と同じだが、X 方向へ広げる。 */
    falloffX(this: Query<number, M>, z: number, radius: number, policy: MergePolicy, options?: FalloffOptions): Query<number, M>;
    /** {@link Query.falloffF} と同じだが、Y 方向へ広げる。 */
    falloffY(this: Query<number, M>, z: number, radius: number, policy: MergePolicy, options?: FalloffOptions): Query<number, M>;
    /**
     * 対応表 `table` に従って値を変換する。`table` にない値は `defaultValue` に変換する。
     *
     * `table` には `Map` や `[変換元, 変換先]` の配列など、組を返す任意の Iterable を渡せる。
     * 同じ変換元が複数あるときは、後の値が使われる。
     */
    remapOr<W extends SpatialIdValue>(table: Iterable<readonly [V, W]>, defaultValue: W): Query<W, M>;
    /**
     * `other` と重ね合わせ、重なる部分の値を `policy` で1つにする。片側にしかない部分はそのまま残す。
     *
     * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
     * どちらかが {@link ReadAsync} なら、結果も {@link ReadAsync} になる。
     */
    merge<S extends Source<V>>(other: S, policy: PolicyFor<V>): Query<V, Join<M, ModeOf<S>>>;
    /** Wasm の Query を作ってソースを結びつける。途中で失敗したら、作った Query を解放してから投げる。 */
    private build;
    /**
     * 読み方に合わせて評価する。{@link ReadAsync} では、積む途中の失敗も Promise の失敗にする。
     *
     * Wasm の Query は評価すると解放されるので、評価のたびに作り直す。
     */
    private evaluate;
    /** 演算のパラメーターがすべて正しいかを確かめる。正しくなければ例外を投げる。読み方によらず、入力は読まない。 */
    validate(): void;
    /**
     * 評価し、`targets` の中にある部分を値と組にして返す。`targets` を省くと全体を返す。
     *
     * 結果は {@link collection!SpatialIdIter} で返す。{@link spatial-id!FlexId} や {@link spatial-id!SingleId} で受け取るには、
     * {@link collection!SpatialIdIter.flexIds} や {@link collection!SpatialIdIter.singleIds} を使う。
     * {@link ReadAsync} の Query は、評価に要る範囲だけを入力から取得し、Promise で返す。
     */
    get(targets?: SpatialId | Iterable<SpatialId>, options?: EvaluateOptions): Output<M, SpatialIdIter<[FlexId, V]>>;
    /**
     * {@link Query.get} と同じく評価するが、返す要素を `targets` で切り取らない。
     * `targets` からはみ出した、より大きな ID が返ることがある。
     */
    getOverlapping(targets?: SpatialId | Iterable<SpatialId>, options?: EvaluateOptions): Output<M, SpatialIdIter<[FlexId, V]>>;
    /** 全体を評価し、結果を {@link SpatialIdMap} にして返す。 */
    toMap(options?: EvaluateOptions): Output<M, SpatialIdMap<V>>;
    /** 全体を評価し、結果を値を持たない {@link SpatialIdSet} にして返す。 */
    toSet(options?: EvaluateOptions): Output<M, SpatialIdSet>;
}
declare module "../collection/mem/spatialIdMap.js" {
    interface SpatialIdMap<V extends SpatialIdValue> {
        /** このマップを入力にした {@link Query} を作る。{@link Query.from} と同じ。 */
        query(): Query<V, ReadSync>;
    }
}
declare module "../collection/http/spatialIdMap.js" {
    interface SpatialIdMap<V extends SpatialIdValue> {
        /** このマップを入力にした {@link Query} を作る。{@link Query.from} と同じ。 */
        query(): Query<V, ReadAsync>;
    }
}
/**
 * 減衰の演算のオプション。
 *
 * @inline
 */
interface FalloffOptions {
    /** 値の減らし方。既定は `linear`。 */
    pattern?: FalloffPattern;
    /** 広げる向き。`upper` は座標の大きい側、`lower` は小さい側。省くと両側に広げる。 */
    direction?: "upper" | "lower";
}
export {};
