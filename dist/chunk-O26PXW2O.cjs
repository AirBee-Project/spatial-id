"use strict";Object.defineProperty(exports, "__esModule", {value: true}); var _class; var _class2; var _class3;// src/spatial-id/error.ts
var SpatialIdError = class _SpatialIdError extends Error {
  /** エラーの種類と、失敗した値。 */
  
  constructor(info) {
    super(_SpatialIdError.formatMessage(info));
    this.name = "SpatialIdError";
    this.info = info;
  }
  static formatMessage(info) {
    switch (info.kind) {
      case "ZOutOfRange":
        return `ZoomLevel '${info.z}' is out of range`;
      case "ZoomLevelTransitionOutOfRange":
        return `Target zoom level '${info.targetZ}' is invalid for current zoom level '${info.currentZ}'`;
      case "FOutOfRange":
        return `F coordinate '${info.f}' is out of range for ZoomLevel '${info.z}'`;
      case "XOutOfRange":
        return `X coordinate '${info.x}' is out of range for ZoomLevel '${info.z}'`;
      case "YOutOfRange":
        return `Y coordinate '${info.y}' is out of range for ZoomLevel '${info.z}'`;
      case "TOutOfRange":
        return `Time index 't=${info.t}' is out of range for interval 'i=${info.i}'`;
      case "TIntervalError":
        return `Time interval 'i=${info.i}' is invalid (must be a positive integer no greater than Interval.MAX_SECONDS)`;
      case "ParseSpatialIdFormat":
        return `Failed to parse ${info.idKind} from '${info.input}'`;
      case "NotSingle":
        return `cannot be represented as a single ${info.target}`;
    }
  }
};

// src/spatial-id/zoomLevel.ts
var ZoomLevel = (_class = class _ZoomLevel {
  /** 有効な空間ズームレベルの最小値。 */
  static __initStatic() {this.MIN = 0}
  /** 有効な空間ズームレベルの最大値。 */
  static __initStatic2() {this.MAX = 30}
  // 生成のたびに割り当てないよう、有効な全ズームレベルを先に作っておく。
  // 全 ID が同じインスタンスを共有するので、型を迂回した書き換えが全体に及ばないよう凍結する。
  // static ブロックに分けると、tsup の CJS 変換でフィールド初期化より先に実行されて失敗する。
  static __initStatic3() {this.ALL = Object.freeze(
    Array.from(
      { length: _ZoomLevel.MAX + 1 },
      (_, z) => Object.freeze(new _ZoomLevel(z))
    )
  )}
  /** ズームレベルの値。 */
  
  constructor(value) {
    this.value = value;
  }
  /**
   * `z` から {@link ZoomLevel} を得る。
   * `z` は `0` 以上 {@link ZoomLevel.MAX} 以下の整数でなければならない。
   *
   * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  static create(z) {
    const zoom = Number.isInteger(z) ? _ZoomLevel.ALL[z] : void 0;
    if (zoom === void 0) {
      throw new SpatialIdError({ kind: "ZOutOfRange", z });
    }
    return zoom;
  }
  /**
   * 検証を行わずに {@link ZoomLevel} を得る。
   * **範囲外の `z` を渡した場合の挙動は未定義**になる。
   *
   * @internal
   */
  static createUnchecked(z) {
    return _ZoomLevel.ALL[z];
  }
  /** このズームレベルにおける X / Y インデックスの最大値（`2^z - 1`）。 */
  xyMax() {
    return 2 ** this.value - 1;
  }
  /** このズームレベルにおける F インデックスの最小値（`-2^z`）。 */
  fMin() {
    return -(2 ** this.value);
  }
  /** このズームレベルにおける F インデックスの最大値（`2^z - 1`）。 */
  fMax() {
    return this.xyMax();
  }
  /**
   * `f` がこのズームレベルの F 範囲に収まるかを検証する。
   *
   * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
   * @internal
   */
  checkF(f) {
    if (!Number.isInteger(f) || f < this.fMin() || f > this.fMax()) {
      throw new SpatialIdError({ kind: "FOutOfRange", z: this.value, f });
    }
  }
  /**
   * `x` がこのズームレベルの X 範囲に収まるかを検証する。
   *
   * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
   * @internal
   */
  checkX(x) {
    if (!Number.isInteger(x) || x < 0 || x > this.xyMax()) {
      throw new SpatialIdError({ kind: "XOutOfRange", z: this.value, x });
    }
  }
  /**
   * `y` がこのズームレベルの Y 範囲に収まるかを検証する。
   *
   * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
   * @internal
   */
  checkY(y) {
    if (!Number.isInteger(y) || y < 0 || y > this.xyMax()) {
      throw new SpatialIdError({ kind: "YOutOfRange", z: this.value, y });
    }
  }
}, _class.__initStatic(), _class.__initStatic2(), _class.__initStatic3(), _class);
var TZoomLevel = (_class2 = class _TZoomLevel {
  /** 時間軸のズームレベルの最小値。 */
  static __initStatic4() {this.MIN = 0}
  /** 時間軸のズームレベルの最大値。 */
  static __initStatic5() {this.MAX = 35}
  static __initStatic6() {this.ALL = Object.freeze(
    Array.from(
      { length: _TZoomLevel.MAX + 1 },
      (_, z) => Object.freeze(new _TZoomLevel(z))
    )
  )}
  /** ズームレベルの値。 */
  
  constructor(value) {
    this.value = value;
  }
  /**
   * `z` から {@link TZoomLevel} を得る。
   * `z` は `0` 以上 {@link TZoomLevel.MAX} 以下の整数でなければならない。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  static create(z) {
    const zoom = Number.isInteger(z) ? _TZoomLevel.ALL[z] : void 0;
    if (zoom === void 0) {
      throw new SpatialIdError({ kind: "ZOutOfRange", z });
    }
    return zoom;
  }
  /**
   * 検証を行わずに {@link TZoomLevel} を得る。
   * **範囲外の `z` を渡した場合の挙動は未定義**になる。
   *
   * @internal
   */
  static createUnchecked(z) {
    return _TZoomLevel.ALL[z];
  }
  /** このズームレベルにおける1Segmentの秒数（`2^(MAX - z)`）。 */
  segmentSeconds() {
    return 2 ** (_TZoomLevel.MAX - this.value);
  }
  /**
   * `index` がこのズームレベルの範囲に収まるかを検証する。
   *
   * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` `index` が範囲外のとき
   * @internal
   */
  checkIndex(index) {
    if (!Number.isInteger(index) || index < 0 || index > 2 ** this.value - 1) {
      throw new SpatialIdError({
        kind: "TOutOfRange",
        i: this.segmentSeconds(),
        t: index
      });
    }
  }
}, _class2.__initStatic4(), _class2.__initStatic5(), _class2.__initStatic6(), _class2);

// src/time/timeSegment.ts
var TimeSegment = class _TimeSegment {
  /** ズームレベル（木の深さ）。 */
  
  /** このズームレベルにおけるインデックス。 */
  
  constructor(zoom, index) {
    this.zoom = zoom;
    this.index = index;
  }
  /** 検証済みの値から {@link TimeSegment} を作る。 */
  static of(zoom, index) {
    return new _TimeSegment(zoom, index);
  }
};

// src/time/timeSpan.ts
var TimeSpan = class _TimeSpan {
  /** 始端（含む）。 */
  
  /** 終端（含まない）。 */
  
  constructor(start, end) {
    this.start = start;
    this.end = end;
  }
  /**
   * `start` と `end` が `0 <= start < end <= `{@link Interval.MAX_SECONDS} を満たす整数かを検証して作る。
   *
   * @throws {@link SpatialIdError} `TOutOfRange` 満たさないとき
   */
  static create(start, end) {
    if (!Number.isInteger(start) || !Number.isInteger(end) || start < 0 || start >= end || end > Interval.MAX_SECONDS) {
      throw new SpatialIdError({ kind: "TOutOfRange", i: 1, t: end });
    }
    return new _TimeSpan(start, end);
  }
  /** 検証済みの値から {@link TimeSpan} を作る。 */
  static createUnchecked(start, end) {
    return new _TimeSpan(start, end);
  }
  /**
   * この区間をちょうど表せる最も粗い {@link Interval} と、その単位での `t` の範囲 `[tMin, tMax]` を返す。
   * 単位は `start` と区間幅の最大公約数。
   */
  toIntervalRange() {
    let [a, b] = [this.start, this.end - this.start];
    while (b !== 0) {
      [a, b] = [b, a % b];
    }
    return [Interval.create(a), this.start / a, this.end / a - 1];
  }
};

// src/time/interval.ts
var Interval = (_class3 = class _Interval {
  /** 最も粗い時間単位を表す二進層の指数。時間軸の最大ズームレベル（{@link TZoomLevel.MAX}）と等しい。 */
  static __initStatic7() {this.MAX_POW = TZoomLevel.MAX}
  /** このライブラリが扱える最大の時間間隔（`2^`{@link Interval.MAX_POW} 秒） */
  static __initStatic8() {this.MAX_SECONDS = 2 ** _Interval.MAX_POW}
  
  constructor(seconds) {
    this.value = seconds;
  }
  /** 全時間（`2^35`秒）。時間を指定していない ID はこの値を持つ。 */
  static __initStatic9() {this.WHOLE = new _Interval(_Interval.MAX_SECONDS)}
  /** 1日（86400秒）。 */
  static __initStatic10() {this.DAY = new _Interval(86400)}
  /** 1時間（3600秒）。 */
  static __initStatic11() {this.HOUR = new _Interval(3600)}
  /** 1分（60秒）。 */
  static __initStatic12() {this.MINUTE = new _Interval(60)}
  /** 1秒。 */
  static __initStatic13() {this.SECOND = new _Interval(1)}
  static {
    Object.freeze(_Interval.WHOLE);
    Object.freeze(_Interval.DAY);
    Object.freeze(_Interval.HOUR);
    Object.freeze(_Interval.MINUTE);
    Object.freeze(_Interval.SECOND);
  }
  /**
   * 秒数から {@link Interval} を作成する。
   * `seconds` は正の整数で、{@link Interval.MAX_SECONDS} 以下でなければならない。
   *
   * @throws {@link spatial-id!SpatialIdError} `TIntervalError` `seconds` が不正なとき
   */
  static create(seconds) {
    if (!Number.isInteger(seconds) || seconds <= 0 || seconds > _Interval.MAX_SECONDS) {
      throw new SpatialIdError({ kind: "TIntervalError", i: seconds });
    }
    return new _Interval(seconds);
  }
  /**
   * {@link Interval} 自身、または秒数の整数のどちらからでも {@link Interval} を得る。
   *
   * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が不正なとき
   */
  static from(input) {
    return input instanceof _Interval ? input : _Interval.create(input);
  }
  /**
   * Unix 時刻（秒）が属する時間インデックス `t = floor(u / i)` を返す。
   *
   * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` 計算した `t` が 0 以上の有限の数でないとき
   */
  indexOf(unixSeconds) {
    const t = Math.floor(unixSeconds / this.value);
    if (!(Number.isFinite(t) && t >= 0)) {
      throw new SpatialIdError({ kind: "TOutOfRange", i: this.value, t });
    }
    return t;
  }
  /**  {@link Interval} の秒数。 */
  seconds() {
    return this.value;
  }
  /** 2つの {@link Interval} の秒数が等しいかを判定する。 */
  equals(other) {
    return this.value === other.value;
  }
  /**
   * 秒数が2の冪かを判定する。
   *
   * 2の冪であれば、時間は {@link spatial-id!FlexId} の時間軸の1Segmentに収まる。
   * そうでない間隔（例: 1800秒）は、木構造へ入れるときに複数のSegmentへ分解される。
   */
  isPowerOfTwo() {
    return Number.isInteger(Math.log2(this.value));
  }
  /**
   * 時間軸のズームレベルが表す1Segmentの幅を、{@link Interval} として返す。
   *
   * @internal
   */
  static fromZoom(zoom) {
    return zoom.value === TZoomLevel.MIN ? _Interval.WHOLE : new _Interval(zoom.segmentSeconds());
  }
  /**
   * `{i}` と `{t}` を、{@link spatial-id!FlexId} が持てる時間軸の1Segmentへ直す。
   *
   * @throws {@link spatial-id!SpatialIdError} `TIntervalError` 秒数が2の冪でないとき
   * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` `t` が範囲外のとき
   * @internal
   */
  asSegment(t) {
    if (!this.isPowerOfTwo()) {
      throw new SpatialIdError({ kind: "TIntervalError", i: this.value });
    }
    const zoom = TZoomLevel.create(TZoomLevel.MAX - Math.log2(this.value));
    zoom.checkIndex(t);
    return TimeSegment.of(zoom, t);
  }
  /**
   * `{i}` と `{t}` の範囲（両端含む）が占める絶対秒区間を、検証して返す。
   *
   * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` 区間が不正、または終端が {@link Interval.MAX_SECONDS} を超えるとき
   * @internal
   */
  validatedSpan(tMin, tMax) {
    const start = tMin * this.value;
    const end = (tMax + 1) * this.value;
    if (start >= end || end > _Interval.MAX_SECONDS) {
      throw new SpatialIdError({ kind: "TOutOfRange", i: this.value, t: tMax });
    }
    return TimeSpan.createUnchecked(start, end);
  }
}, _class3.__initStatic7(), _class3.__initStatic8(), _class3.__initStatic9(), _class3.__initStatic10(), _class3.__initStatic11(), _class3.__initStatic12(), _class3.__initStatic13(), _class3);






exports.SpatialIdError = SpatialIdError; exports.ZoomLevel = ZoomLevel; exports.TZoomLevel = TZoomLevel; exports.Interval = Interval;
//# sourceMappingURL=chunk-O26PXW2O.cjs.map