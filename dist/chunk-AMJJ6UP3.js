import {
  Interval
} from "./chunk-5CVE7EOU.js";

// src/time/allowedIntervals.ts
var AllowedIntervals = class _AllowedIntervals {
  /** 秒数の降順で、重複がない。 */
  intervals;
  constructor(intervals) {
    this.intervals = intervals;
  }
  static CALENDAR = new _AllowedIntervals(
    Object.freeze([
      Interval.WHOLE,
      Interval.DAY,
      Interval.HOUR,
      Interval.MINUTE,
      Interval.SECOND
    ])
  );
  /**
   * 候補から作る。{@link Interval.WHOLE} と {@link Interval.SECOND} は自動で加わる。
   *
   * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が不正なとき
   */
  static create(intervals) {
    const seconds = new Set(
      Array.from(intervals, (i) => Interval.from(i).seconds())
    );
    seconds.add(Interval.WHOLE.seconds());
    seconds.add(Interval.SECOND.seconds());
    return new _AllowedIntervals(
      Object.freeze(
        [...seconds].sort((a, b) => b - a).map((s) => Interval.create(s))
      )
    );
  }
  /**
   * 暦の単位だけに正規化する候補集合。
   *
   * {@link Interval.WHOLE}、{@link Interval.DAY}、{@link Interval.HOUR}、{@link Interval.MINUTE}、{@link Interval.SECOND} を持つ。
   */
  static calendar() {
    return _AllowedIntervals.CALENDAR;
  }
  /** `unit` が候補に含まれるかを判定する。 */
  contains(unit) {
    return this.intervals.some((i) => i.equals(unit));
  }
  /** 候補を秒数の降順で返す。 */
  [Symbol.iterator]() {
    return this.intervals[Symbol.iterator]();
  }
};

export {
  AllowedIntervals
};
//# sourceMappingURL=chunk-AMJJ6UP3.js.map