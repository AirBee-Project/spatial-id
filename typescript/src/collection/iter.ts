import type { FlexId } from "../spatial-id/flexId.js";
import type { RangeId } from "../spatial-id/rangeId.js";
import type { SingleId } from "../spatial-id/singleId.js";
import type { AllowedIntervals } from "../time/allowedIntervals.js";
import {
  decodeFlexIdAt,
  decodeIds,
  decodeSingleIds,
  encodeIntervals,
  wasm,
} from "./raw.js";

/**
 * {@link SpatialIdIter} が返す {@link spatial-id!RangeId} の形。{@link spatial-id!FlexId} と値の組なら、{@link spatial-id!RangeId} と値の組になる。
 */
export type RangeOf<T> = T extends readonly [FlexId, infer V]
  ? [RangeId, V]
  : RangeId;

/**
 * {@link SpatialIdIter} が返す {@link spatial-id!SingleId} の形。{@link spatial-id!FlexId} と値の組なら、{@link spatial-id!SingleId} と値の組になる。
 */
export type SingleOf<T> = T extends readonly [FlexId, infer V]
  ? [SingleId, V]
  : SingleId;

/**
 * コレクションの各メソッドと {@link query!Query} の評価が返す、時空間 ID のイテレーター。
 *
 * 既定では、時間方向に隣り合う同じ値の {@link FlexId} を結合した {@link RangeId} を返す。値を持つコレクションでは、{@link RangeId} と値の組を返す。
 * 結合した区間は、それを表せる最も粗い単位（`gcd(開始秒, 幅)`）の1区間になる。単位を候補から選ぶには {@link SpatialIdIter.timeRelabel} を使う。
 *
 * 時間で分割されていない要素は内部の順にそのまま返し、時間で分割された要素は最後に `(空間, 開始秒)` の順に結合して返す。
 * 木が持つ {@link FlexId} を内部の順のまま受け取るには {@link SpatialIdIter.flexIds}、
 * {@link SingleId} へ展開するには {@link SpatialIdIter.singleIds} を使う。
 *
 * ```ts
 * for (const [id, value] of map.get(area)) {} // RangeId と値
 * for (const [id, value] of map.get(area).timeRelabel(AllowedIntervals.calendar())) {} // 暦の単位で表した RangeId と値
 * for (const [id, value] of map.get(area).flexIds()) {} // FlexId と値
 * for (const [id, value] of map.get(area).singleIds()) {} // SingleId と値
 * ```
 *
 * メソッドを呼んだ時点の中身を持つので、そのあとにコレクションを変えても影響せず、何度でも回せる。
 *
 * @typeParam T 木が持つ要素。集合なら {@link FlexId}、マップなら {@link FlexId} と値の組
 */
export class SpatialIdIter<T extends FlexId | readonly [FlexId, unknown]>
  implements Iterable<RangeOf<T>>
{
  private readonly ids: Float64Array;
  private readonly values: readonly unknown[] | undefined;
  private readonly intervals: AllowedIntervals | undefined;

  /**
   * @param raw Wasm が返した {@link FlexId} の数値列。マップでは、同じ順に並べた値との組
   * @param intervals 結合した区間を表す単位の候補
   *
   * @internal
   */
  constructor(
    raw: Float64Array | readonly [Float64Array, readonly unknown[]],
    intervals?: AllowedIntervals,
  ) {
    [this.ids, this.values] =
      raw instanceof Float64Array ? [raw, undefined] : raw;
    this.intervals = intervals;
  }

  /** 結合した {@link RangeId} を返す。 */
  public *[Symbol.iterator](): Generator<RangeOf<T>> {
    if (this.hasTimeSplit()) {
      yield* this.merged(false, decodeIds) as Generator<RangeOf<T>>;
      return;
    }
    // 時間で分割された要素がなければ結合する相手がいないので、Wasm を通さずに1つずつ変える
    const { ids, values } = this;
    for (let n = 0; n < ids.length / 8; n++) {
      const id = decodeFlexIdAt(ids, n).toRangeId();
      yield (values === undefined ? id : [id, values[n]]) as RangeOf<T>;
    }
  }

  /**
   * 結合した区間を、`intervals` の候補のうち区間を割り切る最も粗い単位で表すイテレーターにする。
   *
   * {@link time!AllowedIntervals} は必ず全区間を表せる候補を含むので失敗しない。
   */
  public timeRelabel(intervals: AllowedIntervals): SpatialIdIter<T> {
    return new SpatialIdIter(
      this.values === undefined ? this.ids : [this.ids, this.values],
      intervals,
    );
  }

  /** 木が持つ {@link FlexId} を、結合せずに内部の順のまま返すイテレーターに切り替える。 */
  public *flexIds(): Generator<T> {
    const { ids, values } = this;
    for (let n = 0; n < ids.length / 8; n++) {
      const id = decodeFlexIdAt(ids, n);
      yield (values === undefined ? id : [id, values[n]]) as T;
    }
  }

  /**
   * 結合した各要素を、返す要素のうち最も高いズームレベルにそろえた {@link SingleId} へ展開するイテレーターに切り替える。
   */
  public singleIds(): Generator<SingleOf<T>> {
    return this.merged(true, decodeSingleIds) as Generator<SingleOf<T>>;
  }

  /** 時間で分割された要素があるか。 */
  private hasTimeSplit(): boolean {
    const { ids } = this;
    for (let n = 0; n < ids.length / 8; n++) {
      // 8 個の数値のうち 7 番目が T のズームレベルで、0 なら全時間
      if (ids[n * 8 + 6] !== 0) return true;
    }
    return false;
  }

  /** Wasm で結合し、`decode` で直した ID を値と組にして返す。 */
  private *merged<U>(
    single: boolean,
    decode: (values: Float64Array) => U[],
  ): Generator<U | [U, unknown]> {
    const { values } = this;
    // Wasm は JS の値を比べられないので、`===` で等しい値に同じ番号を振って渡す
    const table: unknown[] = [];
    let keys: Uint32Array | undefined;
    if (values !== undefined) {
      const index = new Map<unknown, number>();
      keys = Uint32Array.from(values, (value) => {
        // `===` では NaN がどの値とも等しくないので、Map で同じ番号にまとめない
        let key = Number.isNaN(value) ? undefined : index.get(value);
        if (key === undefined) {
          key = table.push(value) - 1;
          index.set(value, key);
        }
        return key;
      });
    }
    const [ids, outKeys] = wasm().timeMerge(
      this.ids,
      keys,
      encodeIntervals(this.intervals),
      single,
    );
    const decoded = decode(ids);
    for (let n = 0; n < decoded.length; n++) {
      const id = decoded[n] as U;
      yield values === undefined ? id : [id, table[outKeys[n] as number]];
    }
  }
}
