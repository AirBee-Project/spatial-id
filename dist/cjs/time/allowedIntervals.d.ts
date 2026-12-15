import { Interval } from "./interval.js";
/**
 * 読み出しで `{i}` として使ってよい時間間隔の候補集合。
 *
 * どう作っても {@link Interval.WHOLE} と {@link Interval.SECOND} が加わる。
 * この2つがないと表せない区間が生じるためである。
 *
 * ```ts
 * const intervals = AllowedIntervals.create([Interval.HOUR]);
 * intervals.contains(Interval.WHOLE); // true
 * intervals.contains(Interval.SECOND); // true
 * ```
 */
export declare class AllowedIntervals implements Iterable<Interval> {
    /** 秒数の降順で、重複がない。 */
    private readonly intervals;
    private constructor();
    private static readonly CALENDAR;
    /**
     * 候補から作る。{@link Interval.WHOLE} と {@link Interval.SECOND} は自動で加わる。
     *
     * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が不正なとき
     */
    static create(intervals: Iterable<Interval | number>): AllowedIntervals;
    /**
     * 暦の単位だけに正規化する候補集合。
     *
     * {@link Interval.WHOLE}、{@link Interval.DAY}、{@link Interval.HOUR}、{@link Interval.MINUTE}、{@link Interval.SECOND} を持つ。
     */
    static calendar(): AllowedIntervals;
    /** `unit` が候補に含まれるかを判定する。 */
    contains(unit: Interval): boolean;
    /** 候補を秒数の降順で返す。 */
    [Symbol.iterator](): Iterator<Interval>;
}
