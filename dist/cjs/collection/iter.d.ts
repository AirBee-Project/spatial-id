import type { FlexId } from "../spatial-id/flexId.js";
import type { RangeId } from "../spatial-id/rangeId.js";
import type { SingleId } from "../spatial-id/singleId.js";
import type { AllowedIntervals } from "../time/allowedIntervals.js";
import type { RawHttpIter } from "../wasm/runtime.js";
/**
 * {@link SpatialIdIter} が返す {@link spatial-id!RangeId} の形。ID と値の組なら、{@link spatial-id!RangeId} と値の組になる。
 */
export type RangeOf<T> = T extends readonly [unknown, infer V] ? [RangeId, V] : RangeId;
/**
 * {@link SpatialIdIter} が返す {@link spatial-id!SingleId} の形。ID と値の組なら、{@link spatial-id!SingleId} と値の組になる。
 */
export type SingleOf<T> = T extends readonly [unknown, infer V] ? [SingleId, V] : SingleId;
/** Wasm が返す ID の数値列。マップでは、同じ順に並べた値との組。 */
type Raw = Float64Array | readonly [Float64Array, readonly unknown[]];
/**
 * コレクションの各メソッドが返す、時空間 ID のイテレーター。
 *
 * 既定では、木が持つ {@link FlexId} を {@link RangeId} に変えて返す。値を持つコレクションでは、{@link RangeId} と値の組を返す。
 * 木が持つ {@link FlexId} のまま受け取るには {@link SpatialIdIter.flexIds}、
 * {@link SingleId} へ展開するには {@link SpatialIdIter.singleIds} と {@link SpatialIdIter.singleIdsAtZoom} を使う。
 *
 * ```ts
 * for (const [id, value] of map.get(area)) {} // RangeId と値
 * for (const [id, value] of map.get(area).flexIds()) {} // FlexId と値
 * for (const [id, value] of map.get(area).singleIds()) {} // SingleId と値
 * ```
 *
 * `iter()` が返すものは最初に要素を取り出すときに、`get` などが返すものは呼んだ時点で、コレクションの中身を読む。
 * 読んだあとにコレクションを変えても影響せず、何度でも回せる。
 * `iter()` が返したものは、コレクションを解放してから最初の要素を取り出すと、例外を投げる。ID は取り出すときに1つずつ変換する。
 *
 * コレクションの `iter()` が返すものは、{@link SpatialIdIter.timeInterval} で時間方向に結合した列に切り替えられる。
 * 結合した列の要素は木が持つ {@link FlexId} ではないので、{@link SpatialIdIter.flexIds} は使えない。
 *
 * @typeParam T 要素。集合なら {@link FlexId}、マップなら {@link FlexId} と値の組。結合した列では {@link RangeId} になる
 * @typeParam Mergeable {@link SpatialIdIter.timeInterval} を使えるか。`iter()` が返すものだけ `true`
 */
export declare class SpatialIdIter<T extends FlexId | RangeId | readonly [FlexId | RangeId, unknown], Mergeable extends boolean = false> implements Iterable<RangeOf<T>> {
    private readonly source;
    private readonly merge;
    private readonly ranges;
    private loaded;
    private readonly mergeable;
    /**
     * @param source Wasm が返した数値列か、それをコレクションから読む関数
     * @param merge {@link SpatialIdIter.timeInterval} で結合した列を、コレクションから読む関数
     * @param ranges 数値列が {@link RangeId} を表すか。`false` なら {@link FlexId}
     *
     * @internal
     */
    constructor(source: Raw | (() => Raw), merge?: (allowed: Float64Array) => Raw, ranges?: boolean);
    /**
     * 数値列 `ids` の各 ID を `convert` で展開し、値があれば組にして返す。
     *
     * @param ranges 数値列が {@link RangeId} を表すか。`false` なら {@link FlexId}
     *
     * @internal
     */
    static decode<U>(ids: Float64Array, values: readonly unknown[] | undefined, ranges: boolean, convert: (id: FlexId | RangeId) => Iterable<U>): Generator<U | [U, unknown]>;
    /** 各要素の ID を `convert` で展開し、値があれば組にして返す。 */
    private each;
    /** 各要素を {@link RangeId} に変えて返す。 */
    [Symbol.iterator](): Generator<RangeOf<T>>;
    /**
     * 木が持つ {@link FlexId} のまま返すイテレーターに切り替える。
     *
     * @throws `TypeError` 時間方向に結合した列で呼んだとき
     */
    flexIds(this: SpatialIdIter<T & (FlexId | readonly [FlexId, unknown]), boolean>): Generator<T>;
    /** 各要素を、その要素のズームレベルのまま {@link SingleId} へ展開して返すイテレーターに切り替える。 */
    singleIds(): Generator<SingleOf<T>>;
    /**
     * 各要素の空間をズームレベル `z` にそろえ、{@link SingleId} へ展開して返すイテレーターに切り替える。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき。呼んだ時点で投げる
     * @throws {@link spatial-id!SpatialIdError} `ZoomLevelTransitionOutOfRange` `z` より細かい要素に来たとき
     */
    singleIdsAtZoom(z: number): Generator<SingleOf<T>>;
    /**
     * 空間の形と値が同じで時間方向に隣り合う要素を最長まで結合し、`allowed` のうち区間を割り切る最も粗い単位で表した列に切り替える。
     * 空間のズームレベルは変えない。
     *
     * 木は時間を2の冪乗の秒数の区間に分けて持つので、{@link SpatialIdIter} は1時間ぶんの ID も細かい断片で返す。
     * 人が読む用途や、元の単位で取り出したいときはこちらを使う。暦の単位で読むなら {@link time!AllowedIntervals.calendar} を渡す。
     *
     * ```ts
     * for (const [id, value] of map.iter().timeInterval(AllowedIntervals.calendar())) {}
     * for (const [id, value] of map.iter().timeInterval(AllowedIntervals.calendar()).singleIds()) {}
     * ```
     *
     * @throws `TypeError` `iter()` が返したもの以外で呼んだとき
     */
    timeInterval(this: SpatialIdIter<T, true>, allowed: AllowedIntervals): SpatialIdIter<RangeOf<T>>;
}
/**
 * HTTP で読むコレクションの `iter()` が返す、時空間 ID の非同期イテレーター。{@link SpatialIdIter} の非同期版で、切り替えのメソッドも同じ。
 *
 * `for await` で回すと、ファイルのページを読みながら要素を返す。回し始めるたびに最初から読み、途中で抜けると残りは読まない。
 *
 * ```ts
 * for await (const [id, value] of map.iter()) {} // RangeId と値
 * for await (const [id, value] of map.iter().flexIds()) {} // FlexId と値
 * for await (const [id, value] of map.iter().timeInterval(AllowedIntervals.calendar())) {} // 時間方向に結合した RangeId と値
 * ```
 *
 * 読み出しに失敗すると、回している途中で例外を投げる。値が `Number.MAX_SAFE_INTEGER` を超えるときは `RangeError`、
 * 取得に失敗したときやファイルが開いたあとに置き換えられたときは `Error` を投げる。
 *
 * @typeParam T 要素。{@link FlexId} と値の組。結合した列では {@link RangeId} と値の組になる
 * @typeParam Mergeable {@link SpatialIdAsyncIter.timeInterval} を使えるか。`iter()` が返すものだけ `true`
 */
export declare class SpatialIdAsyncIter<T extends readonly [FlexId | RangeId, unknown], Mergeable extends boolean = false> implements AsyncIterable<RangeOf<T>> {
    private readonly open;
    private readonly merge;
    private readonly ranges;
    private readonly mergeable;
    /**
     * @param open コレクションを読み始める関数
     * @param merge {@link SpatialIdAsyncIter.timeInterval} で結合した列を読み始める関数
     * @param ranges 数値列が {@link RangeId} を表すか。`false` なら {@link FlexId}
     *
     * @internal
     */
    constructor(open: () => RawHttpIter, merge?: (allowed: Float64Array) => RawHttpIter, ranges?: boolean);
    /** 読めた分ずつ、各要素の ID を `convert` で展開して値と組にして返す。 */
    private each;
    /** 各要素を {@link RangeId} に変えて返す。 */
    [Symbol.asyncIterator](): AsyncGenerator<RangeOf<T>>;
    /**
     * 木が持つ {@link FlexId} のまま返す非同期イテレーターに切り替える。
     *
     * @throws `TypeError` 時間方向に結合した列で呼んだとき
     */
    flexIds(this: SpatialIdAsyncIter<T & readonly [FlexId, unknown], boolean>): AsyncGenerator<T>;
    /** 各要素を、その要素のズームレベルのまま {@link SingleId} へ展開して返す非同期イテレーターに切り替える。 */
    singleIds(): AsyncGenerator<SingleOf<T>>;
    /**
     * 各要素の空間をズームレベル `z` にそろえ、{@link SingleId} へ展開して返す非同期イテレーターに切り替える。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき。呼んだ時点で投げる
     * @throws {@link spatial-id!SpatialIdError} `ZoomLevelTransitionOutOfRange` `z` より細かい要素に来たとき
     */
    singleIdsAtZoom(z: number): AsyncGenerator<SingleOf<T>>;
    /**
     * 空間の形と値が同じで時間方向に隣り合う要素を最長まで結合し、`allowed` のうち区間を割り切る最も粗い単位で表した列に切り替える。
     * 空間のズームレベルは変えない。結合の仕方は {@link SpatialIdIter.timeInterval} と同じ。
     *
     * @throws `TypeError` `iter()` が返したもの以外で呼んだとき
     */
    timeInterval(this: SpatialIdAsyncIter<T, true>, allowed: AllowedIntervals): SpatialIdAsyncIter<RangeOf<T> & readonly [RangeId, unknown]>;
}
export {};
