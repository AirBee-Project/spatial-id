import { TZoomLevel } from "../spatial-id/zoomLevel.js";
import { TimeSegment } from "./timeSegment.js";
import { TimeSpan } from "./timeSpan.js";
/**
 * 時間間隔 `{i}`を表現する型。よく使う値は定数として用意している。
 */
export declare class Interval {
    /** 最も粗い時間単位を表す二進層の指数。時間軸の最大ズームレベル（{@link TZoomLevel.MAX}）と等しい。 */
    static readonly MAX_POW = 35;
    /** このライブラリが扱える最大の時間間隔（`2^`{@link Interval.MAX_POW} 秒） */
    static readonly MAX_SECONDS: number;
    private readonly value;
    private constructor();
    /** 全時間（`2^35`秒）。時間を指定していない ID はこの値を持つ。 */
    static readonly WHOLE: Interval;
    /** 1日（86400秒）。 */
    static readonly DAY: Interval;
    /** 1時間（3600秒）。 */
    static readonly HOUR: Interval;
    /** 1分（60秒）。 */
    static readonly MINUTE: Interval;
    /** 1秒。 */
    static readonly SECOND: Interval;
    /**
     * 秒数から {@link Interval} を作成する。
     * `seconds` は正の整数で、{@link Interval.MAX_SECONDS} 以下でなければならない。
     *
     * @throws {@link spatial-id!SpatialIdError} `TIntervalError` `seconds` が不正なとき
     */
    static create(seconds: number): Interval;
    /**
     * {@link Interval} 自身、または秒数の整数のどちらからでも {@link Interval} を得る。
     *
     * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が不正なとき
     */
    static from(input: Interval | number): Interval;
    /**
     * Unix 時刻（秒）が属する時間インデックス `t = floor(u / i)` を返す。
     *
     * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` 計算した `t` が 0 以上の有限の数でないとき
     */
    indexOf(unixSeconds: number): number;
    /**  {@link Interval} の秒数。 */
    seconds(): number;
    /** 2つの {@link Interval} の秒数が等しいかを判定する。 */
    equals(other: Interval): boolean;
    /**
     * 秒数が2の冪かを判定する。
     *
     * 2の冪であれば、時間は {@link spatial-id!FlexId} の時間軸の1Segmentに収まる。
     * そうでない間隔（例: 1800秒）は、木構造へ入れるときに複数のSegmentへ分解される。
     */
    isPowerOfTwo(): boolean;
    /**
     * 時間軸のズームレベルが表す1Segmentの幅を、{@link Interval} として返す。
     *
     * @internal
     */
    static fromZoom(zoom: TZoomLevel): Interval;
    /**
     * `{i}` と `{t}` を、{@link spatial-id!FlexId} が持てる時間軸の1Segmentへ直す。
     *
     * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が2の冪でないとき
     * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` `t` が範囲外のとき
     * @internal
     */
    asSegment(t: number): TimeSegment;
    /**
     * `{i}` と `{t}` の範囲（両端含む）が占める絶対秒区間を、検証して返す。
     *
     * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` 区間が不正、または終端が {@link Interval.MAX_SECONDS} を超えるとき
     * @internal
     */
    validatedSpan(tMin: number, tMax: number): TimeSpan;
}
