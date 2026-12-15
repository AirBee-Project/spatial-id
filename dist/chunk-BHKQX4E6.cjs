"use strict";Object.defineProperty(exports, "__esModule", {value: true}); var _class;

var _chunkO26PXW2Ocjs = require('./chunk-O26PXW2O.cjs');

// src/time/allowedIntervals.ts
var AllowedIntervals = (_class = class _AllowedIntervals {
  /** 秒数の降順で、重複がない。 */
  
  constructor(intervals) {
    this.intervals = intervals;
  }
  static __initStatic() {this.CALENDAR = new _AllowedIntervals(
    Object.freeze([
      _chunkO26PXW2Ocjs.Interval.WHOLE,
      _chunkO26PXW2Ocjs.Interval.DAY,
      _chunkO26PXW2Ocjs.Interval.HOUR,
      _chunkO26PXW2Ocjs.Interval.MINUTE,
      _chunkO26PXW2Ocjs.Interval.SECOND
    ])
  )}
  /**
   * 候補から作る。{@link Interval.WHOLE} と {@link Interval.SECOND} は自動で加わる。
   *
   * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が不正なとき
   */
  static create(intervals) {
    const seconds = new Set(
      Array.from(intervals, (i) => _chunkO26PXW2Ocjs.Interval.from(i).seconds())
    );
    seconds.add(_chunkO26PXW2Ocjs.Interval.WHOLE.seconds());
    seconds.add(_chunkO26PXW2Ocjs.Interval.SECOND.seconds());
    return new _AllowedIntervals(
      Object.freeze(
        [...seconds].sort((a, b) => b - a).map((s) => _chunkO26PXW2Ocjs.Interval.create(s))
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
}, _class.__initStatic(), _class);



exports.AllowedIntervals = AllowedIntervals;
//# sourceMappingURL=chunk-BHKQX4E6.cjs.map