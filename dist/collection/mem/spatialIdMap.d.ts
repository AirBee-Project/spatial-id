import type { FlexId } from "../../spatial-id/flexId.js";
import type { RangeId } from "../../spatial-id/rangeId.js";
import type { SpatialId } from "../../spatial-id/spatialId.js";
import { SpatialIdIter } from "../iter.js";
import { type SpatialIdJson } from "./json.js";
import type { SpatialIdSet } from "./spatialIdSet.js";
/**
 * {@link SpatialIdMap} と {@link query!Query} の値として持てる型。
 *
 * Rust 版の DiskValue のうち、JS のプリミティブで表せるものに限る。
 * `number` は安全な整数（`Number.isSafeInteger`）だけを持て、`undefined` は Rust の `()` にあたる。
 */
export type SpatialIdValue = number | string | boolean | undefined;
/**
 * 時空間 ID の場所ごとに値を持つマップ。
 *
 * 値には {@link SpatialIdValue}（安全な整数の `number`・`string`・`boolean`・`undefined`）を入れられる。
 * 値は `===` で比べ、同じ値を持つ隣り合った場所は1つにまとめて持つ。
 */
export declare class SpatialIdMap<V extends SpatialIdValue = SpatialIdValue> implements Iterable<[RangeId, V]>, Disposable {
    private owner;
    /**
     * 空のマップを作る。`entries` を渡すと、先頭から順に挿入したマップを作る。
     *
     * @throws `TypeError` 値に {@link SpatialIdValue} 以外が含まれるとき
     */
    constructor(entries?: Iterable<readonly [SpatialId, V]>);
    /** {@link SpatialIdMap} を作る。`new SpatialIdMap(entries)` と同じ。 */
    static create<V extends SpatialIdValue>(entries?: Iterable<readonly [SpatialId, V]>): SpatialIdMap<V>;
    /** `set` の各場所に `undefined` を入れたマップを作る。`set` は変わらない。 */
    static from(set: SpatialIdSet): SpatialIdMap<undefined>;
    /**
     * {@link SpatialIdJson} からマップを作る。`data` はちょうど1件で、各 ID は `ref` で値を指さなければならない。
     *
     * ```ts
     * const map = SpatialIdMap.fromJSON<number>(JSON.parse(text));
     * ```
     *
     * @throws {@link spatial-id!SpatialIdError} ID の値が範囲外のとき
     * @throws `TypeError` スキーマに沿っていないか、値に {@link SpatialIdValue} 以外が含まれるとき
     */
    static fromJSON<V extends SpatialIdValue>(json: SpatialIdJson<V>): SpatialIdMap<V>;
    private static wrap;
    /**
     * `id` が占める場所に `value` を入れる。すでに値がある場所は上書きする。
     *
     * @throws `TypeError` `value` が {@link SpatialIdValue} でないとき
     */
    insert(id: SpatialId, value: V): void;
    /** `id` と重なる部分を `id` で切り取り、値と組にして返す。 */
    get(id: SpatialId): SpatialIdIter<[FlexId, V]>;
    /** `id` と重なる部分を取り除き、取り除いた部分を値と組にして返す。 */
    remove(id: SpatialId): SpatialIdIter<[FlexId, V]>;
    /** {@link SpatialIdMap.get} と異なり切り取らず、`id` と重なる ID をそのまま値と組にして返す。 */
    getOverlapping(id: SpatialId): SpatialIdIter<[FlexId, V]>;
    /** {@link SpatialIdMap.remove} と異なり切り取らず、`id` と重なる ID をそのまま取り除き、値と組にして返す。 */
    removeOverlapping(id: SpatialId): SpatialIdIter<[FlexId, V]>;
    /** `id` と面で接している ID を、重複なく値と組にして返す。`id` 自身と重なる ID は除く。 */
    spatialFaceNeighbors(id: SpatialId): SpatialIdIter<[FlexId, V]>;
    /**
     * `for...of` で取り出せる組の数。
     *
     * 内部では同じ値を持つ隣り合った場所をまとめて持つので、挿入した回数とは一致しない。
     */
    count(): number;
    /** 空かどうかを判定する。 */
    isEmpty(): boolean;
    /** すべての値を取り除く。 */
    clear(): void;
    /**
     * マップの中身を返す。{@link SpatialIdIter.flexIds} で、内部で持つ {@link FlexId} のまま受け取れる。
     * {@link SpatialIdIter.timeInterval} で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
     */
    iter(): SpatialIdIter<[FlexId, V], true>;
    /** マップの中身を {@link RangeId} と値の組で返す。最初の組を取り出した時点の中身を返す。 */
    [Symbol.iterator](): Generator<[RangeId, V]>;
    /**
     * {@link SpatialIdJson} に変換する。`JSON.stringify(map)` で JSON 文字列にできる。
     *
     * 値は重複を除いて `value` に並べ、各 ID は `ref` でその添字を指す。値は `===` で比べる。
     * 時間方向に隣り合う ID は、{@link time!AllowedIntervals.calendar} の単位でつなげて書き出す。
     */
    toJSON(): SpatialIdJson<V>;
    /**
     * Wasm のメモリをすぐに解放する。呼ばなくても、GC で回収されたときに解放される。
     *
     * `using` で宣言すると、スコープを抜けたときに自動で呼ばれる。
     *
     * ```ts
     * {
     *   using map = SpatialIdMap.create(entries);
     *   console.log(map.count());
     * } // ここで解放される
     * ```
     *
     * `using` を使えないときは、`map[Symbol.dispose]()` で直接呼ぶ。
     * 解放したあとにほかのメソッドを呼んだり、演算に渡したりすると例外を投げる。2回目以降の呼び出しは何もしない。
     */
    [Symbol.dispose](): void;
}
