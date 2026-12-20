import type { FlexId } from "../../spatial-id/flexId.js";
import type { RangeId } from "../../spatial-id/rangeId.js";
import type { SpatialId } from "../../spatial-id/spatialId.js";
import { SpatialIdIter } from "../iter.js";
import { type SpatialIdJson } from "./json.js";
import type { SpatialIdMap, SpatialIdValue } from "./spatialIdMap.js";
/**
 * 時空間 ID の集合。
 *
 * 重なる ID を挿入しても、同じ場所を二重には持たない。
 */
export declare class SpatialIdSet implements Iterable<RangeId>, Disposable {
    private owner;
    /** 空の集合を作る。`ids` を渡すと、それらを挿入した集合を作る。 */
    constructor(ids?: Iterable<SpatialId>);
    /** {@link SpatialIdSet} を作る。`new SpatialIdSet(ids)` と同じ。 */
    static create(ids?: Iterable<SpatialId>): SpatialIdSet;
    /** `map` の値を捨て、値がある場所だけを持つ集合を作る。`map` は変わらない。 */
    static from(map: SpatialIdMap<SpatialIdValue>): SpatialIdSet;
    /**
     * {@link SpatialIdJson} から集合を作る。`data` はちょうど1件でなければならない。
     *
     * ```ts
     * const set = SpatialIdSet.fromJSON(JSON.parse(text));
     * ```
     *
     * @throws {@link spatial-id!SpatialIdError} ID の値が範囲外のとき
     * @throws `TypeError` スキーマに沿っていないとき
     */
    static fromJSON(json: SpatialIdJson): SpatialIdSet;
    private static wrap;
    /** `id` が占める場所を集合に加える。 */
    insert(id: SpatialId): void;
    /** 集合のうち `id` と重なる部分を、`id` で切り取って返す。 */
    get(id: SpatialId): SpatialIdIter<FlexId>;
    /** 集合から `id` と重なる部分を取り除き、取り除いた部分を返す。 */
    remove(id: SpatialId): SpatialIdIter<FlexId>;
    /** {@link SpatialIdSet.get} と異なり切り取らず、`id` と重なる ID をそのまま返す。 */
    getOverlapping(id: SpatialId): SpatialIdIter<FlexId>;
    /** {@link SpatialIdSet.remove} と異なり切り取らず、`id` と重なる ID をそのまま取り除いて返す。 */
    removeOverlapping(id: SpatialId): SpatialIdIter<FlexId>;
    /** `id` と面で接している ID を重複なく返す。`id` 自身と重なる ID は除く。 */
    spatialFaceNeighbors(id: SpatialId): SpatialIdIter<FlexId>;
    /** 和集合を新しく作る。 */
    union(other: SpatialIdSet): SpatialIdSet;
    /** 積集合を新しく作る。 */
    intersection(other: SpatialIdSet): SpatialIdSet;
    /** `other` と重なる場所を取り除いた差集合を新しく作る。 */
    difference(other: SpatialIdSet): SpatialIdSet;
    /**
     * `for...of` で取り出せる ID の数。
     *
     * 内部では重なりや隣り合う ID をまとめて持つので、挿入した回数とは一致しない。
     */
    count(): number;
    /** 空かどうかを判定する。 */
    isEmpty(): boolean;
    /** すべての ID を取り除く。 */
    clear(): void;
    /**
     * 集合の中身を返す。{@link SpatialIdIter.flexIds} で、内部で持つ {@link FlexId} のまま受け取れる。
     * {@link SpatialIdIter.timeInterval} で、時間方向に隣り合う ID を結合した列に切り替えられる。
     *
     * ```ts
     * const id = SingleId.create(12, 0, 3638, 1614);
     * const set = new SpatialIdSet([id.timeWith(Interval.HOUR, 0), id.timeWith(Interval.HOUR, 1)]);
     * [...set.iter().timeInterval(AllowedIntervals.calendar())].map(String); // ["12/0/3638/1614_3600/0:1"]
     * ```
     */
    iter(): SpatialIdIter<FlexId, true>;
    /** 集合の中身を {@link RangeId} で返す。最初の要素を取り出した時点の中身を返す。 */
    [Symbol.iterator](): Generator<RangeId>;
    /**
     * {@link SpatialIdJson} に変換する。`JSON.stringify(set)` で JSON 文字列にできる。
     *
     * 時間方向に隣り合う ID は、{@link time!AllowedIntervals.calendar} の単位でつなげて書き出す。
     */
    toJSON(): SpatialIdJson<never>;
    /**
     * Wasm のメモリをすぐに解放する。呼ばなくても、GC で回収されたときに解放される。
     *
     * `using` で宣言すると、スコープを抜けたときに自動で呼ばれる。
     *
     * ```ts
     * {
     *   using set = SpatialIdSet.create(ids);
     *   console.log(set.count());
     * } // ここで解放される
     * ```
     *
     * `using` を使えないときは、`set[Symbol.dispose]()` で直接呼ぶ。
     * 解放したあとにほかのメソッドを呼んだり、演算に渡したりすると例外を投げる。2回目以降の呼び出しは何もしない。
     */
    [Symbol.dispose](): void;
}
