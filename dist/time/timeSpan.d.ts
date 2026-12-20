import { Interval } from "./interval.js";
/**
 * 絶対秒区間 `[start, end)`（Unix 時刻）。
 *
 * @internal
 */
export declare class TimeSpan {
    /** 始端（含む）。 */
    readonly start: number;
    /** 終端（含まない）。 */
    readonly end: number;
    private constructor();
    /**
     * `start` と `end` が `0 <= start < end <= `{@link Interval.MAX_SECONDS} を満たす整数かを検証して作る。
     *
     * @throws {@link SpatialIdError} `TOutOfRange` 満たさないとき
     */
    static create(start: number, end: number): TimeSpan;
    /** 検証済みの値から {@link TimeSpan} を作る。 */
    static createUnchecked(start: number, end: number): TimeSpan;
    /**
     * この区間をちょうど表せる最も粗い {@link Interval} と、その単位での `t` の範囲 `[tMin, tMax]` を返す。
     * 単位は `start` と区間幅の最大公約数。
     */
    toIntervalRange(): [Interval, number, number];
}
