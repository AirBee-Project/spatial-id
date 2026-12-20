import type { FlexId } from "../../spatial-id/flexId.js";
import type { RangeId } from "../../spatial-id/rangeId.js";
import type { SpatialId } from "../../spatial-id/spatialId.js";
import { SpatialIdAsyncIter, SpatialIdIter } from "../iter.js";
import type { SpatialIdValue } from "../mem/spatialIdMap.js";
/**
 * {@link SpatialIdMap} で開くファイルに記録された値の型。
 *
 * `empty` は `undefined` で、整数の型は `number` で読む。`uint64` と `int64` も読めるが、`Number.MAX_SAFE_INTEGER` を超える値を読むと失敗する。
 * 列挙型はバリアントの名前の配列（`["low", "high"]`）か、値が文字列の TS の enum で指定し、名前の文字列で読む。ファイルのバリアントがすべて含まれていれば開け、並びはファイルと違ってよい。
 * 値の型を知らないファイルは {@link SpatialIdMap.valueType} で先に確認できる。
 */
export type DiskValueType = readonly string[] | Readonly<Record<string, string>> | "empty" | "uint8" | "uint16" | "uint32" | "uint64" | "int8" | "int16" | "int32" | "int64" | "boolean" | "string";
/**
 * {@link DiskValueType} の値を JS で表す型。
 *
 * @inline
 */
type DiskValueOf<T extends DiskValueType> = T extends readonly (infer N)[] ? N : T extends Readonly<Record<string, infer E>> ? E : T extends "empty" ? undefined : T extends "boolean" ? boolean : T extends "string" ? string : number;
/**
 * disk 形式のファイルを HTTP の Range リクエストで読む、読み取り専用のマップ。
 *
 * {@link SpatialIdMap.open} で開く。読み出しのメソッドは、必要なページだけを取得して Promise で返す。
 * {@link SpatialIdMap.iter} は、ページを読みながら要素を返す {@link SpatialIdAsyncIter} を返す。
 * 一度取得したページは解放するまで持ち、同じページを取得し直さない。
 *
 * ```ts
 * const map = await SpatialIdMap.open("https://example.com/risk.sid", "uint32");
 * console.log(await map.get(SingleId.create(20, 0, 931000, 412000)));
 * ```
 *
 * ファイルを配信するサーバーは、次を満たす必要がある。
 *
 * - Range リクエストに `206 Partial Content` で応える。
 * - 別のオリジンから読むときは CORS を許可する。開いたあとのファイルの置き換えに気づくには、
 *   `Access-Control-Expose-Headers: ETag` で ETag を公開し、`If-Match` ヘッダーを付けたプリフライトを許可する。
 *   ETag を公開しなくても読めるが、置き換えたファイルを古いページと混ぜて読むことがある。
 */
export declare class SpatialIdMap<V extends SpatialIdValue = number> implements AsyncIterable<[RangeId, V]>, Disposable {
    private owner;
    private constructor();
    /**
     * `url` のファイルに記録されている値の型だけを読む。
     *
     * 列挙型のファイルならバリアントの名前の配列、それ以外なら型名の文字列を返す。返り値はそのまま {@link SpatialIdMap.open} に渡せる。
     *
     * @throws `TypeError` `url` を解決できないとき
     * @throws `Error` 取得に失敗したとき、またはファイルが disk 形式でないとき
     */
    static valueType(url: string | URL): Promise<DiskValueType>;
    /**
     * `url` のファイルを開く。`valueType` はファイルに記録した値の型で、異なる型を渡すと失敗する。
     *
     * 相対 URL は、ブラウザではページの URL を基準に解決する。
     *
     * @throws `TypeError` `url` を解決できないとき、`valueType` が {@link DiskValueType} でないとき、またはバリアントの名前に文字列でないものがあるとき
     * @throws `Error` 取得に失敗したとき、ファイルが disk 形式でないとき、または値の型が異なるとき
     */
    static open<const T extends DiskValueType>(url: string | URL, valueType: T): Promise<SpatialIdMap<DiskValueOf<T>>>;
    /**
     * `id` と重なる部分を `id` で切り取り、値と組にして返す。
     *
     * @throws `RangeError` 整数の値が `Number.MAX_SAFE_INTEGER` を超えるとき
     * @throws `Error` 取得に失敗したとき、またはファイルが開いたあとに置き換えられたとき
     */
    get(id: SpatialId): Promise<SpatialIdIter<[FlexId, V]>>;
    /** {@link SpatialIdMap.get} と異なり切り取らず、`id` と重なる ID をそのまま値と組にして返す。 */
    getOverlapping(id: SpatialId): Promise<SpatialIdIter<[FlexId, V]>>;
    /**
     * ファイルの中身を、ページを読みながら返す。`for await` で回す。
     * {@link SpatialIdAsyncIter.flexIds} で、内部で持つ {@link FlexId} のまま受け取れる。
     * {@link SpatialIdAsyncIter.timeInterval} で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
     *
     * ```ts
     * for await (const [id, value] of map.iter()) {}
     * for await (const [id, value] of map.iter().timeInterval(AllowedIntervals.calendar())) {}
     * ```
     */
    iter(): SpatialIdAsyncIter<[FlexId, V], true>;
    /** ファイルの中身を、ページを読みながら {@link RangeId} と値の組で返す。 */
    [Symbol.asyncIterator](): AsyncGenerator<[RangeId, V]>;
    /** ファイルに記録された {@link FlexId} の数。ファイル全体を読む。 */
    count(): Promise<number>;
    /** 空かどうかを判定する。開いたときに読んだ情報で判定し、取得はしない。 */
    isEmpty(): boolean;
    /**
     * 取得したページを持つ Wasm のメモリを解放する。呼ばなくても、GC で回収されたときに解放される。
     *
     * 読み出し中の Promise は、解放したあとも最後まで読む。
     * 解放したあとにほかのメソッドを呼ぶと例外を投げる。2回目以降の呼び出しは何もしない。
     */
    [Symbol.dispose](): void;
}
export {};
