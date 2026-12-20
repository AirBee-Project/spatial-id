"use strict";Object.defineProperty(exports, "__esModule", {value: true}); var _class; var _class2;




var _chunkO26PXW2Ocjs = require('./chunk-O26PXW2O.cjs');

// src/geometry/point.ts
var Point = class {
  /**
   * この点を含む、ズームレベル `z` のボクセルの {@link SingleId} を返す。
   *
   * 高度・経度・緯度が上端ちょうどにある点は、最後のインデックス値に丸める。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  singleId(z) {
    return this.fractionalId(z).roundToSingleId();
  }
  /**
   * この点を含む、ズームレベル `z` のボクセルを {@link RangeId} で返す。
   * 結果は {@link Point.singleId} と同じ範囲を表す。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  rangeId(z) {
    return this.singleId(z).toRangeId();
  }
  /** この点を覆う {@link SingleId} を返す。常に 1 件。 */
  coverSingleIds(z) {
    return [this.singleId(z)];
  }
  /** 2 点間のユークリッド距離（m）が `epsilon` 以内かを判定する。 */
  eqEpsilon(other, epsilon) {
    return this.toEcef().distance(other.toEcef()) <= epsilon.asMeters();
  }
};

// src/geometry/constants.ts
var WGS84_A = 6378137;
var WGS84_INV_F = 298.257223563;
var WGS84_F = 1 / WGS84_INV_F;
var WGS84_B = WGS84_A * (1 - WGS84_F);
var WGS84_E2 = 1 - WGS84_B * WGS84_B / (WGS84_A * WGS84_A);
var LAT_ABS_MAX = 85.0511;
var LON_ABS_MAX = 180;
var ALT_ABS_MAX = 2 ** 25;
var DEG_TO_RAD = Math.PI / 180;
var RAD_TO_DEG = 180 / Math.PI;

// src/geometry/error.ts
var GeometryError = class _GeometryError extends Error {
  /** エラーの種類と、失敗した値。 */
  
  constructor(info) {
    super(_GeometryError.formatMessage(info));
    this.name = "GeometryError";
    this.info = info;
  }
  static formatMessage(info) {
    switch (info.kind) {
      case "LatitudeOutOfRange":
        return `Latitude '${info.latitude}' is out of range`;
      case "LongitudeOutOfRange":
        return `Longitude '${info.longitude}' is out of range`;
      case "AltitudeOutOfRange":
        return `Altitude '${info.altitude}' is out of range`;
      case "SolidNotWatertight":
        return `Solid is not watertight (closed). Found ${info.openEdgeCount} open edges.`;
      case "RadiusNegative":
        return `Radius need to be non-negative (radius = ${info.radius}).`;
      case "EpsilonOutOfRange":
        return `Epsilon must be a non-negative finite number (epsilon = ${info.epsilon})`;
      case "FractionalFOutOfRange":
        return `Fractional F coordinate '${info.f}' is out of range for ZoomLevel '${info.z}'`;
      case "FractionalXOutOfRange":
        return `Fractional X coordinate '${info.x}' is out of range for ZoomLevel '${info.z}'`;
      case "FractionalYOutOfRange":
        return `Fractional Y coordinate '${info.y}' is out of range for ZoomLevel '${info.z}'`;
      case "PolygonTooFewVertices":
        return `Polygon ring requires at least 3 distinct vertices, got ${info.count}`;
      case "PolygonZeroArea":
        return "Polygon has zero area";
      case "PolygonSelfIntersecting":
        return "Polygon ring is self-intersecting";
      case "TubeTooFewPoints":
        return `Tube requires at least 1 point, got ${info.count}`;
    }
  }
};

// src/spatial-id/spatialIdBase.ts
var SpatialIdBase = class {
  /** {@link FlexId} のイテレータとして展開する。 */
  [Symbol.iterator]() {
    return this.flexIds();
  }
  /** 全時間を指しているかを判定する。 */
  timeIsWhole() {
    const [start, end] = this.secondsRange();
    return start === 0 && end === _chunkO26PXW2Ocjs.Interval.MAX_SECONDS;
  }
  /** 指定された Unix 時刻（秒）を時間区間に含むかを判定する。 */
  timeContains(unixSeconds) {
    const [start, end] = this.secondsRange();
    return start <= unixSeconds && unixSeconds < end;
  }
  /**
   * 整数文字列（例: "123", "-45"）を安全にパースする。
   * 小数点、指数表記、空文字、非数字が含まれる場合は null を返す。
   */
  static parseInteger(text) {
    if (!/^-?\d+$/.test(text)) {
      return null;
    }
    const val = Number(text);
    return Number.isSafeInteger(val) ? val : null;
  }
};

// src/spatial-id/flexId.ts
var FlexId = (_class = class _FlexId extends SpatialIdBase {
  /**
   * 高度方向のインデックスの最大値側で、全空間の上半分（`f = 0`）を覆う {@link FlexId}。
   * 全時間を指す。
   */
  static __initStatic() {this.UPPER_MAX = new _FlexId(
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    0,
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    0,
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    0,
    _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.TZoomLevel.MIN),
    0
  )}
  /** 全空間の下半分（`f = -1`）を覆う {@link FlexId}。全時間を指す。 */
  static __initStatic2() {this.LOWER_MAX = new _FlexId(
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    -1,
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    0,
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    0,
    _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.TZoomLevel.MIN),
    0
  )}
  static {
    Object.freeze(_FlexId.UPPER_MAX);
    Object.freeze(_FlexId.LOWER_MAX);
  }
  
  /** 高度方向のインデックス。 */
  
  
  /** X 方向のインデックス。 */
  
  
  /** Y 方向のインデックス。 */
  
  
  /** 時間軸のインデックス。 */
  
  constructor(fZoom, fIndex, xZoom, xIndex, yZoom, yIndex, tZoom, tIndex) {
    super();
    this.fZoom = fZoom;
    this.fIndex = fIndex;
    this.xZoom = xZoom;
    this.xIndex = xIndex;
    this.yZoom = yZoom;
    this.yIndex = yIndex;
    this.tZoom = tZoom;
    this.tIndex = tIndex;
  }
  /** 高度方向のズームレベル。 */
  get fZoomlevel() {
    return this.fZoom.value;
  }
  /** X 方向のズームレベル。 */
  get xZoomlevel() {
    return this.xZoom.value;
  }
  /** Y 方向のズームレベル。 */
  get yZoomlevel() {
    return this.yZoom.value;
  }
  /** 時間軸のズームレベル（0 以上 {@link TZoomLevel.MAX} 以下）。 */
  get tZoomlevel() {
    return this.tZoom.value;
  }
  /**
   * 空間3軸（F/X/Y）からそれぞれ独立したズームレベルで {@link FlexId} を作成する。
   * 各インデックスが対応するズームレベルの範囲内にあるかを検証する。
   * 時間軸は全時間（ズーム0、インデックス0）から始まる。
   *
   * @throws {@link SpatialIdError} `ZOutOfRange` いずれかのズームレベルが範囲外のとき
   * @throws {@link SpatialIdError} `FOutOfRange` `fIndex` が範囲外のとき
   * @throws {@link SpatialIdError} `XOutOfRange` `xIndex` が範囲外のとき
   * @throws {@link SpatialIdError} `YOutOfRange` `yIndex` が範囲外のとき
   */
  static create(fZoomLevel, fIndex, xZoomLevel, xIndex, yZoomLevel, yIndex) {
    const fZoom = _chunkO26PXW2Ocjs.ZoomLevel.create(fZoomLevel);
    const xZoom = _chunkO26PXW2Ocjs.ZoomLevel.create(xZoomLevel);
    const yZoom = _chunkO26PXW2Ocjs.ZoomLevel.create(yZoomLevel);
    fZoom.checkF(fIndex);
    xZoom.checkX(xIndex);
    yZoom.checkY(yIndex);
    return new _FlexId(
      fZoom,
      fIndex,
      xZoom,
      xIndex,
      yZoom,
      yIndex,
      _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.TZoomLevel.MIN),
      0
    );
  }
  /**
   * 文字列表現から {@link FlexId} を復元する。
   *
   * 形式は `"{fz}/{fi}|{xz}/{xi}|{yz}/{yi}"`。時間を持つ場合は 4 軸目 `"|{tz}/{ti}"` が続く。
   *
   * @throws {@link SpatialIdError} `ParseSpatialIdFormat` 書式が不正なとき
   * @throws {@link SpatialIdError} `ZOutOfRange` いずれかのズームレベルが範囲外のとき
   * @throws {@link SpatialIdError} `FOutOfRange` `fIndex` が範囲外のとき
   * @throws {@link SpatialIdError} `XOutOfRange` `xIndex` が範囲外のとき
   * @throws {@link SpatialIdError} `YOutOfRange` `yIndex` が範囲外のとき
   * @throws {@link SpatialIdError} `TOutOfRange` `tIndex` が範囲外のとき
   */
  static parse(text) {
    const parts = text.split("|");
    if (parts.length !== 3 && parts.length !== 4) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "FlexId",
        input: text
      });
    }
    const parseAxis = (part) => {
      const subParts = part.split("/");
      if (subParts.length !== 2) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "FlexId",
          input: text
        });
      }
      const [zoomStr, indexStr] = subParts;
      if (zoomStr === void 0 || indexStr === void 0) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "FlexId",
          input: text
        });
      }
      const zoom = _FlexId.parseInteger(zoomStr);
      const index = _FlexId.parseInteger(indexStr);
      if (zoom === null || index === null) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "FlexId",
          input: text
        });
      }
      return [zoom, index];
    };
    const [fPart, xPart, yPart, tPart] = parts;
    if (fPart === void 0 || xPart === void 0 || yPart === void 0) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "FlexId",
        input: text
      });
    }
    const [fz, fi] = parseAxis(fPart);
    const [xz, xi] = parseAxis(xPart);
    const [yz, yi] = parseAxis(yPart);
    const id = _FlexId.create(fz, fi, xz, xi, yz, yi);
    if (tPart !== void 0) {
      const [tz, ti] = parseAxis(tPart);
      return id.timeWithSegment(tz, ti);
    }
    return id;
  }
  /**
   * 検証を行わずに {@link FlexId} を作成する。
   * 高速に作成できるが、**不正な値を渡した場合の挙動は未定義**になる。
   */
  static createUnchecked(fZoomLevel, fIndex, xZoomLevel, xIndex, yZoomLevel, yIndex) {
    return new _FlexId(
      _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(fZoomLevel),
      fIndex,
      _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(xZoomLevel),
      xIndex,
      _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(yZoomLevel),
      yIndex,
      _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.TZoomLevel.MIN),
      0
    );
  }
  /**
   * 時間を含め、検証を行わずに {@link FlexId} を作成する。
   * **不正な値を渡した場合の挙動は未定義**になる。
   *
   * @internal
   */
  static createUncheckedWithTime(fZoom, fIndex, xZoom, xIndex, yZoom, yIndex, tZoom, tIndex) {
    return new _FlexId(
      fZoom,
      fIndex,
      xZoom,
      xIndex,
      yZoom,
      yIndex,
      tZoom,
      tIndex
    );
  }
  /**
   * {@link FlexId} を {@link RangeId} へ変換する。
   */
  toRangeId() {
    const maxZoom = Math.max(this.fZoomlevel, this.xZoomlevel, this.yZoomlevel);
    const widen = (zoom, index) => {
      const scale = 2 ** (maxZoom - zoom);
      const start = index * scale;
      return [start, start + scale - 1];
    };
    return RangeId.createUncheckedWithTime(
      _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(maxZoom),
      widen(this.fZoomlevel, this.fIndex),
      widen(this.xZoomlevel, this.xIndex),
      widen(this.yZoomlevel, this.yIndex),
      _chunkO26PXW2Ocjs.Interval.fromZoom(this.tZoom),
      [this.tIndex, this.tIndex]
    );
  }
  /**
   * 空間 3 軸のズームレベルがすべて一致する場合に {@link SingleId} へ変換する。
   * 複数の {@link SingleId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
   */
  toSingleId() {
    if (this.fZoom === this.xZoom && this.fZoom === this.yZoom) {
      return this.toRangeId().toSingleId();
    }
    throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({ kind: "NotSingle", target: "SingleId" });
  }
  /** {@link FlexId} 自身を返す。 */
  toFlexId() {
    return this;
  }
  /** すべての値が等しい {@link FlexId} かを判定する。 */
  equals(other) {
    return other instanceof _FlexId && this.fZoom === other.fZoom && this.fIndex === other.fIndex && this.xZoom === other.xZoom && this.xIndex === other.xIndex && this.yZoom === other.yZoom && this.yIndex === other.yIndex && this.tZoom === other.tZoom && this.tIndex === other.tIndex;
  }
  /**
   * {@link FlexId} を文字列形式で出力する。
   */
  toString() {
    const base = `${this.fZoomlevel}/${this.fIndex}|${this.xZoomlevel}/${this.xIndex}|${this.yZoomlevel}/${this.yIndex}`;
    if (this.timeIsWhole()) {
      return base;
    }
    return `${base}|${this.tZoomlevel}/${this.tIndex}`;
  }
  /** {@link FlexId} を複数の {@link SingleId} へ展開する。 */
  singleIds() {
    return this.toRangeId().singleIds();
  }
  /** 自身だけを1つ返す。 */
  *flexIds() {
    yield this;
  }
  /** 時間を含まない、空間3次元（F/X/Y）の中心を {@link Coordinate} で返す。 */
  spatialCenter() {
    return this.toRangeId().spatialCenter();
  }
  /**
   * 時間を含まない、空間3次元の直方体を構成する8頂点の座標を返す。
   *
   * 高度（低い方から）、緯度（`y` の小さい方から）、経度（西から）の順に並ぶ。
   */
  spatialVertices() {
    return this.toRangeId().spatialVertices();
  }
  /**
   * 時間軸の Segment を設定する。引数は空間と同じくズームレベルとインデックス値である。
   *
   * {@link SingleId} と {@link RangeId} の `timeWith(i, t)` は「秒数の間隔」と「インデックス」を取るので、
   * 同じ値を渡しても意味が異なる。1 Segment の幅は `2^(35 - tZoomLevel)` 秒である。
   *
   * @throws {@link SpatialIdError} `ZOutOfRange` 時間軸のズームレベルが範囲外のとき
   * @throws {@link SpatialIdError} `TOutOfRange` `tIndex` が範囲外のとき
   */
  timeWithSegment(tZoomLevel, tIndex) {
    const tZoom = typeof tZoomLevel === "number" ? _chunkO26PXW2Ocjs.TZoomLevel.create(tZoomLevel) : tZoomLevel;
    tZoom.checkIndex(tIndex);
    return new _FlexId(
      this.fZoom,
      this.fIndex,
      this.xZoom,
      this.xIndex,
      this.yZoom,
      this.yIndex,
      tZoom,
      tIndex
    );
  }
  /** 時間の指定を外し、全時間に戻す。 */
  timeCleared() {
    return new _FlexId(
      this.fZoom,
      this.fIndex,
      this.xZoom,
      this.xIndex,
      this.yZoom,
      this.yIndex,
      _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.TZoomLevel.MIN),
      0
    );
  }
  /**
   * この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。
   */
  secondsRange() {
    const unit = this.tZoom.segmentSeconds();
    return [this.tIndex * unit, (this.tIndex + 1) * unit];
  }
}, _class.__initStatic(), _class.__initStatic2(), _class);

// src/spatial-id/rangeId.ts
var RangeId = (_class2 = class _RangeId extends SpatialIdBase {
  /** 全時空間を覆う {@link RangeId}。 */
  static __initStatic3() {this.WHOLE = new _RangeId(
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(_chunkO26PXW2Ocjs.ZoomLevel.MIN),
    Object.freeze([-1, 0]),
    Object.freeze([0, 0]),
    Object.freeze([0, 0]),
    _chunkO26PXW2Ocjs.Interval.WHOLE,
    Object.freeze([0, 0])
  )}
  static {
    Object.freeze(_RangeId.WHOLE);
  }
  
  /** 高度方向のインデックスの範囲 `[min, max]`。 */
  
  /** X 方向のインデックスの範囲 `[min, max]`。経度の周期境界をまたぐときは `x[0] > x[1]` になる。 */
  
  /** Y 方向のインデックスの範囲 `[min, max]`。 */
  
  /** 時間間隔 `{i}`。時間を指定していなければ {@link Interval.WHOLE}。 */
  
  /** 時間インデックスの範囲 `[min, max]`。 */
  
  constructor(zoom, f, x, y, i, t) {
    super();
    this.zoom = zoom;
    this.f = f;
    this.x = x;
    this.y = y;
    this.i = i;
    this.t = t;
  }
  /** ズームレベル `{z}`。 */
  get z() {
    return this.zoom.value;
  }
  /**
   * 指定された値から {@link RangeId} を作成する。
   * `f`, `x`, `y` は `[min, max]` のペア、または両端が等しい単一の値で指定できる。
   * `f`, `y` は自動的に昇順へ並び替えられる。`x` は周期境界を持つため並び替えない。
   * 各値が対応するズームレベルの範囲内にあるかを検証する。
   * 時間は指定しておらず、全時間（{@link Interval.WHOLE}）となる。
   *
   * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
   * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
   * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
   */
  static create(z, f, x, y) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const fRange = _RangeId.intoRange(f);
    const xRange = _RangeId.intoRange(x);
    const yRange = _RangeId.intoRange(y);
    for (const value of fRange) zoom.checkF(value);
    for (const value of xRange) zoom.checkX(value);
    for (const value of yRange) zoom.checkY(value);
    if (fRange[0] > fRange[1]) {
      [fRange[0], fRange[1]] = [fRange[1], fRange[0]];
    }
    if (yRange[0] > yRange[1]) {
      [yRange[0], yRange[1]] = [yRange[1], yRange[0]];
    }
    return new _RangeId(zoom, fRange, xRange, yRange, _chunkO26PXW2Ocjs.Interval.WHOLE, [0, 0]);
  }
  /**
   * 文字列表現から {@link RangeId} を復元する。
   *
   * 形式は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
   * 単一値表記（例: `4/-3/8:9/5:10`）および範囲表記（例: `4/-3:6/8:9/5:10`）の両方を受け付ける。
   *
   * @throws {@link SpatialIdError} `ParseSpatialIdFormat` 書式が不正なとき
   * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
   * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
   * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
   * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
   * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
   */
  static parse(text) {
    const underscoreIndex = text.indexOf("_");
    let spatialText = text;
    let temporalText;
    if (underscoreIndex !== -1) {
      spatialText = text.slice(0, underscoreIndex);
      temporalText = text.slice(underscoreIndex + 1);
      if (temporalText.includes("_")) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "RangeId",
          input: text
        });
      }
    }
    const spatialParts = spatialText.split("/");
    if (spatialParts.length !== 4) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "RangeId",
        input: text
      });
    }
    const [zStr, fStr, xStr, yStr] = spatialParts;
    if (zStr === void 0 || fStr === void 0 || xStr === void 0 || yStr === void 0) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "RangeId",
        input: text
      });
    }
    const z = _RangeId.parseInteger(zStr);
    if (z === null) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "RangeId",
        input: text
      });
    }
    const f = _RangeId.parseDimension(fStr);
    const x = _RangeId.parseDimension(xStr);
    const y = _RangeId.parseDimension(yStr);
    if (f === null || x === null || y === null) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "RangeId",
        input: text
      });
    }
    const id = _RangeId.create(z, f, x, y);
    if (temporalText !== void 0) {
      const temporalParts = temporalText.split("/");
      if (temporalParts.length !== 2) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "RangeId",
          input: text
        });
      }
      const [iStr, tStr] = temporalParts;
      if (iStr === void 0 || tStr === void 0) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "RangeId",
          input: text
        });
      }
      const i = _RangeId.parseInteger(iStr);
      const t = _RangeId.parseDimension(tStr);
      if (i === null || t === null) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "RangeId",
          input: text
        });
      }
      return id.timeWith(i, t);
    }
    return id;
  }
  /**
   * 検証を行わずに {@link RangeId} を作成する。
   * 高速に作成できるが、**不正な値を渡した場合の挙動は未定義**になる。
   */
  static createUnchecked(z, f, x, y) {
    return new _RangeId(
      _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(z),
      _RangeId.intoRange(f),
      _RangeId.intoRange(x),
      _RangeId.intoRange(y),
      _chunkO26PXW2Ocjs.Interval.WHOLE,
      [0, 0]
    );
  }
  /**
   * 時間を含め、検証を行わずに {@link RangeId} を作成する。
   * **不正な値を渡した場合の挙動は未定義**になる。
   *
   * @internal
   */
  static createUncheckedWithTime(zoom, f, x, y, i, t) {
    return new _RangeId(zoom, f, x, y, i, t);
  }
  /** {@link RangeId} 自身を返す。 */
  toRangeId() {
    return this;
  }
  /**
   * `f`・`x`・`y`・`t` の各範囲がすべて幅 1 の場合に {@link SingleId} へ変換する。
   * 複数の {@link SingleId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
   */
  toSingleId() {
    if (this.f[0] === this.f[1] && this.x[0] === this.x[1] && this.y[0] === this.y[1] && this.t[0] === this.t[1]) {
      return SingleId.createUncheckedWithTime(
        this.zoom,
        this.f[0],
        this.x[0],
        this.y[0],
        this.i,
        this.t[0]
      );
    }
    throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({ kind: "NotSingle", target: "SingleId" });
  }
  /**
   * 空間 3 軸が単一の 2 分岐ブロック、時間軸が 1 つの `TimeSegment` に収まる場合に {@link FlexId} へ変換する。
   * 複数の {@link FlexId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
   */
  toFlexId() {
    const iter = this.flexIds();
    const first = iter.next();
    if (!first.done && iter.next().done) {
      return first.value;
    }
    throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({ kind: "NotSingle", target: "FlexId" });
  }
  /** すべての値が等しい {@link RangeId} かを判定する。 */
  equals(other) {
    return other instanceof _RangeId && this.zoom === other.zoom && this.f[0] === other.f[0] && this.f[1] === other.f[1] && this.x[0] === other.x[0] && this.x[1] === other.x[1] && this.y[0] === other.y[0] && this.y[1] === other.y[1] && this.i.equals(other.i) && this.t[0] === other.t[0] && this.t[1] === other.t[1];
  }
  /**
   * この {@link RangeId} を文字列形式で出力する。
   * 形式は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
   * 各軸は両端が等しい場合は単一値に自動圧縮される（例: `4/-3/8:9/5:10`）。
   */
  toString() {
    const base = `${this.z}/${_RangeId.formatDimension(this.f)}/${_RangeId.formatDimension(this.x)}/${_RangeId.formatDimension(this.y)}`;
    if (this.timeIsWhole()) {
      return base;
    }
    return `${base}_${this.i.seconds()}/${_RangeId.formatDimension(this.t)}`;
  }
  /** `x` の周期境界（`x[0] > x[1]` の折り返し）を考慮して、Xインデックスを列挙する。 */
  *xIndices() {
    if (this.x[0] <= this.x[1]) {
      for (let x = this.x[0]; x <= this.x[1]; x++) yield x;
      return;
    }
    for (let x = this.x[0]; x <= this.zoom.xyMax(); x++) yield x;
    for (let x = 0; x <= this.x[1]; x++) yield x;
  }
  /** {@link RangeId} を複数の {@link SingleId} へ展開する。 */
  *singleIds() {
    for (let f = this.f[0]; f <= this.f[1]; f++) {
      for (const x of this.xIndices()) {
        for (let y = this.y[0]; y <= this.y[1]; y++) {
          for (let t = this.t[0]; t <= this.t[1]; t++) {
            yield SingleId.createUncheckedWithTime(
              this.zoom,
              f,
              x,
              y,
              this.i,
              t
            );
          }
        }
      }
    }
  }
  /** {@link RangeId} を複数の {@link FlexId} へ展開する。 */
  *flexIds() {
    const z = this.z;
    const fSegments = [..._RangeId.decomposeF(z, this.f[0], this.f[1])];
    const ySegments = [..._RangeId.decompose(this.y[0], this.y[1], z)];
    const xSegments = this.x[0] <= this.x[1] ? [..._RangeId.decompose(this.x[0], this.x[1], z)] : [
      ..._RangeId.decompose(this.x[0], this.zoom.xyMax(), z),
      ..._RangeId.decompose(0, this.x[1], z)
    ];
    const start = this.i.seconds() * this.t[0];
    const end = this.i.seconds() * (this.t[1] + 1);
    const tSegments = [..._RangeId.decompose(start, end - 1, _chunkO26PXW2Ocjs.TZoomLevel.MAX)];
    for (const f of fSegments) {
      for (const x of xSegments) {
        for (const y of ySegments) {
          for (const t of tSegments) {
            yield FlexId.createUncheckedWithTime(
              _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(f.zoom),
              f.index,
              _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(x.zoom),
              x.index,
              _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(y.zoom),
              y.index,
              _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(t.zoom),
              t.index
            );
          }
        }
      }
    }
  }
  /** 時間を含まない、空間3次元（F/X/Y）の中心を {@link Coordinate} で返す。 */
  spatialCenter() {
    const { z, f, x, y } = this;
    return Coordinate.fromIndex(
      z,
      (f[0] + f[1]) / 2 + 0.5,
      (x[0] + x[1]) / 2 + 0.5,
      (y[0] + y[1]) / 2 + 0.5
    );
  }
  /**
   * 時間を含まない、空間3次元の直方体を構成する8頂点の座標を返す。
   *
   * 高度（低い方から）、緯度（`y` の小さい方から）、経度（`x[0]` 側から）の順に並ぶ。
   */
  spatialVertices() {
    const { z, f, x, y } = this;
    const [f0, f1] = [f[0], f[1] + 1];
    const [x0, x1] = [x[0], x[1] + 1];
    const [y0, y1] = [y[0], y[1] + 1];
    return [
      Coordinate.fromIndex(z, f0, x0, y0),
      Coordinate.fromIndex(z, f0, x1, y0),
      Coordinate.fromIndex(z, f0, x0, y1),
      Coordinate.fromIndex(z, f0, x1, y1),
      Coordinate.fromIndex(z, f1, x0, y0),
      Coordinate.fromIndex(z, f1, x1, y0),
      Coordinate.fromIndex(z, f1, x0, y1),
      Coordinate.fromIndex(z, f1, x1, y1)
    ];
  }
  /**
   * 時間を設定する。`i` は {@link Interval} または秒数のどちらでも渡せる。
   * `t` は `[min, max]` のペア、または両端が等しい単一の値で指定できる。
   *
   * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
   * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
   */
  timeWith(i, t) {
    const resolved = _chunkO26PXW2Ocjs.Interval.from(i);
    const tRange = _RangeId.intoRange(t);
    if (tRange[0] > tRange[1]) {
      [tRange[0], tRange[1]] = [tRange[1], tRange[0]];
    }
    resolved.validatedSpan(tRange[0], tRange[1]);
    return new _RangeId(this.zoom, this.f, this.x, this.y, resolved, tRange);
  }
  /** 時間の指定を外し、全時間に戻す。 */
  timeCleared() {
    return new _RangeId(
      this.zoom,
      this.f,
      this.x,
      this.y,
      _chunkO26PXW2Ocjs.Interval.WHOLE,
      [0, 0]
    );
  }
  /**
   * この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。
   */
  secondsRange() {
    const unit = this.i.seconds();
    return [this.t[0] * unit, (this.t[1] + 1) * unit];
  }
  /**
   * 空間をズームレベル `targetZ` の子の範囲に広げる。時間はそのまま残す。
   *
   * @throws {@link SpatialIdError} `ZoomLevelTransitionOutOfRange` `targetZ` が今のズームレベルより浅いとき
   * @throws {@link SpatialIdError} `ZOutOfRange` `targetZ` が範囲外のとき
   */
  spatialChildrenAtZoom(targetZ) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(targetZ);
    if (targetZ < this.z) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ZoomLevelTransitionOutOfRange",
        currentZ: this.z,
        targetZ
      });
    }
    if (targetZ === this.z) {
      return this;
    }
    const scale = 2 ** (targetZ - this.z);
    const children = ([min, max]) => [min * scale, max * scale + scale - 1];
    return new _RangeId(
      zoom,
      children(this.f),
      children(this.x),
      children(this.y),
      this.i,
      this.t
    );
  }
  static intoRange(input) {
    return typeof input === "number" ? [input, input] : [input[0], input[1]];
  }
  /** 両端が等しい場合は単一値（`val`）、異なる場合は `min:max` を返す。 */
  static formatDimension(dimension) {
    return dimension[0] === dimension[1] ? String(dimension[0]) : `${dimension[0]}:${dimension[1]}`;
  }
  /** `"start:end"` または単一値の文字列を `[number, number]` へ変換する。不正な形式の場合は null を返す。 */
  static parseDimension(text) {
    const colonIndex = text.indexOf(":");
    if (colonIndex === -1) {
      const val = _RangeId.parseInteger(text);
      return val === null ? null : [val, val];
    }
    const endStr = text.slice(colonIndex + 1);
    if (endStr.includes(":")) {
      return null;
    }
    const start = _RangeId.parseInteger(text.slice(0, colonIndex));
    const end = _RangeId.parseInteger(endStr);
    return start === null || end === null ? null : [start, end];
  }
  /** 非負の区間 `[l, r]`（ズーム `startZoom`）を、重ならない最小個数の2の冪区間へ分解する。 */
  static *decompose(l, r, startZoom) {
    let lo = l;
    let hi = r;
    let zoom = startZoom;
    while (lo <= hi) {
      if (zoom === 0 || lo === hi || lo % 2 === 1) {
        yield { zoom, index: lo };
        lo += 1;
        continue;
      }
      if (hi % 2 === 0) {
        yield { zoom, index: hi };
        hi -= 1;
        continue;
      }
      lo = Math.floor(lo / 2);
      hi = Math.floor(hi / 2);
      zoom -= 1;
    }
  }
  /**
   * F インデックス範囲 `[min, max]`（ズーム `z`）を、2の冪区間へ分解する。
   * F は符号付きだが {@link RangeId.decompose} は非負整数の区間しか扱えないため、`2^z` を足して非負化してから
   * 分解し、各区間を分解後のズームに応じたオフセットで符号付きへ戻す。
   */
  static *decomposeF(z, min, max) {
    const offset = 2 ** z;
    for (const seg of _RangeId.decompose(min + offset, max + offset, z)) {
      yield { zoom: seg.zoom, index: seg.index - 2 ** seg.zoom };
    }
  }
}, _class2.__initStatic3(), _class2);

// src/spatial-id/singleId.ts
var SingleId = class _SingleId extends SpatialIdBase {
  
  /** 高度方向のインデックス `{f}`。 */
  
  /** X 方向のインデックス `{x}`。 */
  
  /** Y 方向のインデックス `{y}`。 */
  
  /** 時間間隔 `{i}`。時間を指定していなければ {@link Interval.WHOLE}。 */
  
  /** 時間インデックス `{t}`。 */
  
  constructor(zoom, f, x, y, i, t) {
    super();
    this.zoom = zoom;
    this.f = f;
    this.x = x;
    this.y = y;
    this.i = i;
    this.t = t;
  }
  /** ズームレベル `{z}`。 */
  get z() {
    return this.zoom.value;
  }
  /**
   * 指定された値から {@link SingleId} を作成する。
   * `z`, `f`, `x`, `y` が各ズームレベルにおける範囲内にあるかを検証する。
   * 時間は指定しておらず、全時間（{@link Interval.WHOLE}）となる。
   *
   * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
   * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
   * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
   */
  static create(z, f, x, y) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    zoom.checkF(f);
    zoom.checkX(x);
    zoom.checkY(y);
    return new _SingleId(zoom, f, x, y, _chunkO26PXW2Ocjs.Interval.WHOLE, 0);
  }
  /**
   * 文字列表現から {@link SingleId} を復元する。
   *
   * 形式は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
   *
   * @throws {@link SpatialIdError} `ParseSpatialIdFormat` 書式が不正なとき
   * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
   * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
   * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
   * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
   * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
   */
  static parse(text) {
    const underscoreIndex = text.indexOf("_");
    let spatialText = text;
    let temporalText;
    if (underscoreIndex !== -1) {
      spatialText = text.slice(0, underscoreIndex);
      temporalText = text.slice(underscoreIndex + 1);
      if (temporalText.includes("_")) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "SingleId",
          input: text
        });
      }
    }
    const spatialParts = spatialText.split("/");
    if (spatialParts.length !== 4) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "SingleId",
        input: text
      });
    }
    const [zStr, fStr, xStr, yStr] = spatialParts;
    if (zStr === void 0 || fStr === void 0 || xStr === void 0 || yStr === void 0) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "SingleId",
        input: text
      });
    }
    const z = _SingleId.parseInteger(zStr);
    const f = _SingleId.parseInteger(fStr);
    const x = _SingleId.parseInteger(xStr);
    const y = _SingleId.parseInteger(yStr);
    if (z === null || f === null || x === null || y === null) {
      throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
        kind: "ParseSpatialIdFormat",
        idKind: "SingleId",
        input: text
      });
    }
    const id = _SingleId.create(z, f, x, y);
    if (temporalText !== void 0) {
      if (temporalText.includes(":")) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "SingleId",
          input: text
        });
      }
      const temporalParts = temporalText.split("/");
      if (temporalParts.length !== 2) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "SingleId",
          input: text
        });
      }
      const [iStr, tStr] = temporalParts;
      if (iStr === void 0 || tStr === void 0) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "SingleId",
          input: text
        });
      }
      const i = _SingleId.parseInteger(iStr);
      const t = _SingleId.parseInteger(tStr);
      if (i === null || t === null) {
        throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({
          kind: "ParseSpatialIdFormat",
          idKind: "SingleId",
          input: text
        });
      }
      return id.timeWith(i, t);
    }
    return id;
  }
  /**
   * 検証を行わずに {@link SingleId} を作成する。
   * 高速に作成できるが、**不正な値を渡した場合の挙動は未定義**になる。
   */
  static createUnchecked(z, f, x, y) {
    return new _SingleId(
      _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(z),
      f,
      x,
      y,
      _chunkO26PXW2Ocjs.Interval.WHOLE,
      0
    );
  }
  /**
   * 時間を含め、検証を行わずに {@link SingleId} を作成する。
   * **不正な値を渡した場合の挙動は未定義**になる。
   *
   * @internal
   */
  static createUncheckedWithTime(zoom, f, x, y, i, t) {
    return new _SingleId(zoom, f, x, y, i, t);
  }
  /** {@link SingleId} を {@link RangeId} へ変換する。 */
  toRangeId() {
    const { zoom, f, x, y, i, t } = this;
    return RangeId.createUncheckedWithTime(zoom, [f, f], [x, x], [y, y], i, [
      t,
      t
    ]);
  }
  /** {@link SingleId} 自身を返す。 */
  toSingleId() {
    return this;
  }
  /**
   * 時間が 1 つの `TimeSegment` に収まる場合に {@link FlexId} へ変換する。
   * 複数の {@link FlexId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
   */
  toFlexId() {
    const iter = this.flexIds();
    const first = iter.next();
    if (!first.done && iter.next().done) {
      return first.value;
    }
    throw new (0, _chunkO26PXW2Ocjs.SpatialIdError)({ kind: "NotSingle", target: "FlexId" });
  }
  /** すべての値が等しい {@link SingleId} かを判定する。 */
  equals(other) {
    return other instanceof _SingleId && this.zoom === other.zoom && this.f === other.f && this.x === other.x && this.y === other.y && this.i.equals(other.i) && this.t === other.t;
  }
  /**
   * この {@link SingleId} を文字列形式で出力する。
   * 全時間の場合は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
   */
  toString() {
    const base = `${this.z}/${this.f}/${this.x}/${this.y}`;
    if (this.timeIsWhole()) {
      return base;
    }
    return `${base}_${this.i.seconds()}/${this.t}`;
  }
  /** {@link SingleId} を {@link FlexId} へ変換する。 */
  flexIds() {
    return this.toRangeId().flexIds();
  }
  /** この {@link SingleId} 自身のみを1つ返す。 */
  *singleIds() {
    yield this;
  }
  /** 時間を含まない、空間3次元（F/X/Y）の中心を {@link Coordinate} で返す。 */
  spatialCenter() {
    const { z, f, x, y } = this;
    return Coordinate.fromIndex(z, f + 0.5, x + 0.5, y + 0.5);
  }
  /**
   * 時間を含まない、空間3次元の直方体を構成する8頂点の座標を返す。
   *
   * 高度（低い方から）、緯度（`y` の小さい方から）、経度（西から）の順に並ぶ。
   */
  spatialVertices() {
    return this.toRangeId().spatialVertices();
  }
  /**
   * 時間を設定する。`i` は {@link Interval} または秒数のどちらでも渡せる。
   *
   * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
   * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
   */
  timeWith(i, t) {
    const resolved = _chunkO26PXW2Ocjs.Interval.from(i);
    resolved.validatedSpan(t, t);
    return new _SingleId(this.zoom, this.f, this.x, this.y, resolved, t);
  }
  /** 時間の指定を外し、全時間に戻す。 */
  timeCleared() {
    return new _SingleId(this.zoom, this.f, this.x, this.y, _chunkO26PXW2Ocjs.Interval.WHOLE, 0);
  }
  /**
   * この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。
   */
  secondsRange() {
    const unit = this.i.seconds();
    return [this.t * unit, (this.t + 1) * unit];
  }
};

// src/geometry/fractionalId.ts
var FractionalId = class _FractionalId extends Point {
  
  /** 高度方向のインデックス（小数）。 */
  
  /** 経度方向のインデックス（小数）。 */
  
  /** 緯度方向のインデックス（小数）。 */
  
  constructor(zoom, f, x, y) {
    super();
    this.zoom = zoom;
    this.f = f;
    this.x = x;
    this.y = y;
  }
  /** ズームレベル。 */
  get z() {
    return this.zoom.value;
  }
  /**
   * 指定された値から {@link FractionalId} を作成する。
   *
   * 連続値なので、上端（高度 `2^25`、経度 `180°`、緯度の南端）に当たる `2^z` までを有効とする。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @throws {@link GeometryError} `FractionalFOutOfRange` `FractionalXOutOfRange` `FractionalYOutOfRange` 範囲外のとき
   */
  static create(z, f, x, y) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const fMin = zoom.fMin();
    const fMax = zoom.fMax() + 1;
    const xyMax = zoom.xyMax() + 1;
    if (!(f >= fMin && f <= fMax && Number.isFinite(f))) {
      throw new GeometryError({ kind: "FractionalFOutOfRange", z, f });
    }
    if (!(x >= 0 && x <= xyMax && Number.isFinite(x))) {
      throw new GeometryError({ kind: "FractionalXOutOfRange", z, x });
    }
    if (!(y >= 0 && y <= xyMax && Number.isFinite(y))) {
      throw new GeometryError({ kind: "FractionalYOutOfRange", z, y });
    }
    return new _FractionalId(zoom, f, x, y);
  }
  /**
   * 範囲チェックを行わずに {@link FractionalId} を作成する。
   * **範囲外の値を渡した場合の挙動は未定義**になる。
   *
   * @internal
   */
  static createUnchecked(z, f, x, y) {
    return new _FractionalId(_chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(z), f, x, y);
  }
  /** `f` だけを差し替えた {@link FractionalId} を返す。範囲は {@link FractionalId.create} と同じ。 */
  withF(f) {
    return _FractionalId.create(this.z, f, this.x, this.y);
  }
  /** `x` だけを差し替えた {@link FractionalId} を返す。範囲は {@link FractionalId.create} と同じ。 */
  withX(x) {
    return _FractionalId.create(this.z, this.f, x, this.y);
  }
  /** `y` だけを差し替えた {@link FractionalId} を返す。範囲は {@link FractionalId.create} と同じ。 */
  withY(y) {
    return _FractionalId.create(this.z, this.f, this.x, y);
  }
  /** 各インデックスを切り捨てて {@link SingleId} にする。上端ちょうどの値は最後のインデックスに丸める。 */
  roundToSingleId() {
    return SingleId.createUnchecked(
      this.z,
      Math.min(Math.floor(this.f), this.zoom.fMax()),
      Math.min(Math.floor(this.x), this.zoom.xyMax()),
      Math.min(Math.floor(this.y), this.zoom.xyMax())
    );
  }
  /**
   * ズームレベルを `z` に変えた {@link FractionalId} を返す。位置は変わらない。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  intoAnotherZoomlevel(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const dz = z - this.z;
    if (dz === 0) {
      return this;
    }
    const scale = 2 ** dz;
    return new _FractionalId(
      zoom,
      this.f * scale,
      this.x * scale,
      this.y * scale
    );
  }
  /** この位置の {@link Coordinate} に変換する。 */
  toCoordinate() {
    const n = 2 ** this.z;
    const alt = ALT_ABS_MAX * (this.f / n);
    const t = Math.PI * (1 - 2 * (this.y / n));
    const lat = Math.atan(Math.sinh(t)) * RAD_TO_DEG;
    const lon = 2 * LON_ABS_MAX * (this.x / n) - LON_ABS_MAX;
    return Coordinate.create(lat, lon, alt);
  }
  toEcef() {
    return this.toCoordinate().toEcef();
  }
  fractionalId(z) {
    return this.intoAnotherZoomlevel(z);
  }
  /** `"{z}/{f}/{x}/{y}"` の形式で出力する。 */
  toString() {
    return `${this.z}/${this.f}/${this.x}/${this.y}`;
  }
};

// src/geometry/coordinate.ts
var Coordinate = class _Coordinate extends Point {
  /** 緯度（度）。 */
  
  /** 経度（度）。 */
  
  /** 高度。 */
  
  constructor(latitude, longitude, altitude) {
    super();
    this.latitude = latitude;
    this.longitude = longitude;
    this.altitude = altitude;
  }
  /**
   * 指定された値から {@link Coordinate} を作成する。
   *
   * @throws {@link GeometryError} `LatitudeOutOfRange` `latitude` が範囲外のとき
   * @throws {@link GeometryError} `LongitudeOutOfRange` `longitude` が範囲外のとき
   * @throws {@link GeometryError} `AltitudeOutOfRange` `altitude` が範囲外のとき
   */
  static create(latitude, longitude, altitude) {
    _Coordinate.checkLatitude(latitude);
    _Coordinate.checkLongitude(longitude);
    _Coordinate.checkAltitude(altitude);
    return new _Coordinate(latitude, longitude, altitude);
  }
  /**
   * 範囲チェックを行わずに {@link Coordinate} を作成する。
   */
  static createUnchecked(latitude, longitude, altitude) {
    return new _Coordinate(latitude, longitude, altitude);
  }
  /**
   * `latitude` だけを差し替えた {@link Coordinate} を返す。
   *
   * @throws {@link GeometryError} `LatitudeOutOfRange` `latitude` が範囲外のとき
   */
  withLatitude(latitude) {
    _Coordinate.checkLatitude(latitude);
    return new _Coordinate(latitude, this.longitude, this.altitude);
  }
  /**
   * `longitude` だけを差し替えた {@link Coordinate} を返す。
   *
   * @throws {@link GeometryError} `LongitudeOutOfRange` `longitude` が範囲外のとき
   */
  withLongitude(longitude) {
    _Coordinate.checkLongitude(longitude);
    return new _Coordinate(this.latitude, longitude, this.altitude);
  }
  /**
   * `altitude` だけを差し替えた {@link Coordinate} を返す。
   *
   * @throws {@link GeometryError} `AltitudeOutOfRange` `altitude` が範囲外のとき
   */
  withAltitude(altitude) {
    _Coordinate.checkAltitude(altitude);
    return new _Coordinate(this.latitude, this.longitude, altitude);
  }
  /** 2 点間のユークリッド距離（m）。ECEF に変換して求める。 */
  distance(other) {
    return this.toEcef().distance(other.toEcef());
  }
  /** すべての値が等しいかを判定する。 */
  equals(other) {
    return this.latitude === other.latitude && this.longitude === other.longitude && this.altitude === other.altitude;
  }
  /**
   * 座標群の重心を返す。空なら `(0, 0, 0)`。
   *
   * 経度は単純平均を基本とするが、日付変更線をまたぐ場合は 0〜360 度に直して平均する。
   */
  static centroid(coordinates) {
    let sumLat = 0;
    let sumLon = 0;
    let sumAlt = 0;
    let sumLon360 = 0;
    let minLon = Number.POSITIVE_INFINITY;
    let maxLon = Number.NEGATIVE_INFINITY;
    let minLon360 = Number.POSITIVE_INFINITY;
    let maxLon360 = Number.NEGATIVE_INFINITY;
    let count = 0;
    for (const c of coordinates) {
      const lon360 = c.longitude < 0 ? c.longitude + 360 : c.longitude;
      sumLat += c.latitude;
      sumLon += c.longitude;
      sumAlt += c.altitude;
      sumLon360 += lon360;
      minLon = Math.min(minLon, c.longitude);
      maxLon = Math.max(maxLon, c.longitude);
      minLon360 = Math.min(minLon360, lon360);
      maxLon360 = Math.max(maxLon360, lon360);
      count += 1;
    }
    if (count === 0) {
      return new _Coordinate(0, 0, 0);
    }
    const spread = maxLon - minLon;
    let lon;
    if (spread > 180 && maxLon360 - minLon360 < spread) {
      const mean = sumLon360 / count;
      lon = mean > 180 ? mean - 360 : mean;
    } else {
      lon = sumLon / count;
    }
    const lat = Math.min(Math.max(sumLat / count, -LAT_ABS_MAX), LAT_ABS_MAX);
    return new _Coordinate(lat, lon, sumAlt / count);
  }
  toEcef() {
    return geodeticToEcef(this.latitude, this.longitude, this.altitude);
  }
  /** @internal */
  toVec3() {
    return this.toEcef().toVec3();
  }
  /**
   * この座標を、ズームレベル `z` の（小数を含む）インデックスで表した {@link FractionalId} にする。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  fractionalId(z) {
    _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const [f, x, y] = this.toIndex(z);
    return FractionalId.create(z, f, x, y);
  }
  /**
   * ズームレベル `z` の `[f, x, y]` を、範囲を検証せずに小数のまま求める。
   *
   * @internal
   */
  toIndex(z) {
    const f = 2 ** (z - 25) * this.altitude;
    const n = 2 ** z;
    const x = (this.longitude + LON_ABS_MAX) / (2 * LON_ABS_MAX) * n;
    const latRad = this.latitude * DEG_TO_RAD;
    const y = (1 - Math.log(Math.tan(latRad) + 1 / Math.cos(latRad)) / Math.PI) / 2 * n;
    return [f, x, y];
  }
  /**
   * `"{latitude}, {longitude}, {altitude}"` の形式で出力する。
   * 順序は {@link Coordinate.create} の引数と同じ。
   */
  toString() {
    return `${this.latitude}, ${this.longitude}, ${this.altitude}`;
  }
  /**
   * ズームレベル `z` の（小数を含む）インデックス `f`, `x`, `y` が指す点の座標を返す。
   * セグメントの端なら整数、中心なら `+0.5` した値を渡す。
   *
   * @internal
   */
  static fromIndex(z, f, x, y) {
    const n = 2 ** z;
    const t = Math.PI * (1 - 2 * y / n);
    return new _Coordinate(
      Math.atan(Math.sinh(t)) * RAD_TO_DEG,
      x / n * 360 - 180,
      f * ALT_ABS_MAX / n
    );
  }
  /**
   * ECEF のベクトルから座標を求める。範囲外なら投げる。
   *
   * @throws {@link GeometryError} 緯度・経度・高度のいずれかが範囲外のとき
   * @internal
   */
  static fromVec3(v) {
    const [lat, lon, h] = ecefToGeodetic(v.a, v.b, v.c);
    return _Coordinate.create(lat, lon, h);
  }
  static checkLatitude(latitude) {
    if (!(latitude >= -LAT_ABS_MAX && latitude <= LAT_ABS_MAX)) {
      throw new GeometryError({ kind: "LatitudeOutOfRange", latitude });
    }
  }
  static checkLongitude(longitude) {
    if (!(longitude >= -LON_ABS_MAX && longitude <= LON_ABS_MAX)) {
      throw new GeometryError({ kind: "LongitudeOutOfRange", longitude });
    }
  }
  static checkAltitude(altitude) {
    if (!(altitude >= -ALT_ABS_MAX && altitude <= ALT_ABS_MAX)) {
      throw new GeometryError({ kind: "AltitudeOutOfRange", altitude });
    }
  }
};

// src/geometry/vec3.ts
var Vec3 = class _Vec3 {
  
  
  
  constructor(a, b, c) {
    this.a = a;
    this.b = b;
    this.c = c;
  }
  add(o) {
    return new _Vec3(this.a + o.a, this.b + o.b, this.c + o.c);
  }
  sub(o) {
    return new _Vec3(this.a - o.a, this.b - o.b, this.c - o.c);
  }
  scale(s) {
    return new _Vec3(this.a * s, this.b * s, this.c * s);
  }
  dot(o) {
    return this.a * o.a + this.b * o.b + this.c * o.c;
  }
  cross(o) {
    return new _Vec3(
      this.b * o.c - this.c * o.b,
      this.c * o.a - this.a * o.c,
      this.a * o.b - this.b * o.a
    );
  }
  normSquared() {
    return this.a * this.a + this.b * this.b + this.c * this.c;
  }
  norm() {
    return Math.sqrt(this.normSquared());
  }
  /** 同じ向きの単位ベクトルを返す。ゼロベクトルなら `null`。 */
  normalize() {
    const n = this.norm();
    return n === 0 ? null : new _Vec3(this.a / n, this.b / n, this.c / n);
  }
  /** このベクトルに垂直な平面の直交基底を返す。始点は原点。 */
  createOrthonormalBasis() {
    if (this.a === 0 && this.b === 0) {
      return [new _Vec3(1, 0, 0), new _Vec3(0, 1, 0)];
    }
    return [
      new _Vec3(-this.b, this.a, 0).normalize(),
      new _Vec3(
        -this.c * this.a,
        -this.c * this.b,
        this.a * this.a + this.b * this.b
      ).normalize()
    ];
  }
};

// src/geometry/ecef.ts
var NEAREDGE_P2 = 33639492903294604e-5;
var NEAREDGE_Z2 = 4007415701111021e-2;
var MAX_R2 = (WGS84_B + ALT_ABS_MAX) * (WGS84_B + ALT_ABS_MAX);
var LATITUDE_TOLERANCE = 1e-9;
var ALTITUDE_TOLERANCE = 0.01;
var Ecef = class _Ecef extends Point {
  /** X 座標（m）。 */
  
  /** Y 座標（m）。 */
  
  /** Z 座標（m）。 */
  
  constructor(x, y, z) {
    super();
    this.x = x;
    this.y = y;
    this.z = z;
  }
  /**
   * 指定された値から {@link Ecef} を作成する。
   * 緯度・経度・高度が {@link Coordinate} の範囲に収まる点だけを受け付ける。
   *
   * @throws {@link GeometryError} `LatitudeOutOfRange` `LongitudeOutOfRange` `AltitudeOutOfRange` 範囲外のとき
   */
  static create(x, y, z) {
    const p2 = x * x + y * y;
    const z2 = z * z;
    const rOk = p2 + z2 <= MAX_R2;
    const latOk = z2 < NEAREDGE_Z2 && p2 > NEAREDGE_P2 || z2 > NEAREDGE_Z2 && z2 / p2 < NEAREDGE_Z2 / NEAREDGE_P2;
    if (!(rOk && latOk)) {
      Coordinate.fromVec3(new Vec3(x, y, z));
    }
    return new _Ecef(x, y, z);
  }
  /** 範囲チェックを行わずに {@link Ecef} を作成する。 */
  static createUnchecked(x, y, z) {
    return new _Ecef(x, y, z);
  }
  /** `x` だけを差し替えた {@link Ecef} を返す。 */
  withX(x) {
    return _Ecef.create(x, this.y, this.z);
  }
  /** `y` だけを差し替えた {@link Ecef} を返す。 */
  withY(y) {
    return _Ecef.create(this.x, y, this.z);
  }
  /** `z` だけを差し替えた {@link Ecef} を返す。 */
  withZ(z) {
    return _Ecef.create(this.x, this.y, z);
  }
  /** 2 点間のユークリッド距離（m）。 */
  distance(other) {
    return Math.sqrt(
      (this.x - other.x) * (this.x - other.x) + (this.y - other.y) * (this.y - other.y) + (this.z - other.z) * (this.z - other.z)
    );
  }
  /** 原点からの距離の 2 乗。 */
  normSquared() {
    return this.x * this.x + this.y * this.y + this.z * this.z;
  }
  /** 緯度・経度・高度の {@link Coordinate} に変換する。 */
  toCoordinate() {
    const [lat, lon, h] = ecefToGeodetic(this.x, this.y, this.z);
    return Coordinate.createUnchecked(lat, lon, h);
  }
  toEcef() {
    return this;
  }
  fractionalId(z) {
    return this.toCoordinate().fractionalId(z);
  }
  /** `"{x}, {y}, {z}"` の形式で出力する。 */
  toString() {
    return `${this.x}, ${this.y}, ${this.z}`;
  }
  /** @internal */
  toVec3() {
    return new Vec3(this.x, this.y, this.z);
  }
  /** @internal */
  component(index) {
    return index === 0 ? this.x : index === 1 ? this.y : this.z;
  }
};
function ecefToGeodetic(x, y, z) {
  const lon = Math.atan2(y, x);
  const p = Math.sqrt(x * x + y * y);
  let lat = Math.atan2(z / p, 1 - WGS84_F);
  let h = 0;
  for (let i = 0; i < 10; i++) {
    const sinLat = Math.sin(lat);
    const n = WGS84_A / Math.sqrt(1 - WGS84_E2 * sinLat * sinLat);
    h = p / Math.cos(lat) - n;
    const newLat = Math.atan2(z + WGS84_E2 * n * sinLat, p);
    if (Math.abs(newLat - lat) < 1e-12) {
      lat = newLat;
      break;
    }
    lat = newLat;
  }
  return [
    snapToBound(lat * RAD_TO_DEG, LAT_ABS_MAX, LATITUDE_TOLERANCE),
    lon * RAD_TO_DEG,
    snapToBound(h, ALT_ABS_MAX, ALTITUDE_TOLERANCE)
  ];
}
function snapToBound(value, bound, tolerance) {
  if (value > bound && value <= bound + tolerance) {
    return bound;
  }
  if (value < -bound && value >= -bound - tolerance) {
    return -bound;
  }
  return value;
}
function geodeticToEcef(latitude, longitude, altitude) {
  const lat = latitude * DEG_TO_RAD;
  const lon = longitude * DEG_TO_RAD;
  const sinLat = Math.sin(lat);
  const cosLat = Math.cos(lat);
  const sinLon = Math.sin(lon);
  const cosLon = Math.cos(lon);
  const n = WGS84_A / Math.sqrt(1 - WGS84_E2 * sinLat * sinLat);
  return Ecef.createUnchecked(
    (n + altitude) * cosLat * cosLon,
    (n + altitude) * cosLat * sinLon,
    (n * (1 - WGS84_E2) + altitude) * sinLat
  );
}











exports.Point = Point; exports.Ecef = Ecef; exports.GeometryError = GeometryError; exports.SpatialIdBase = SpatialIdBase; exports.SingleId = SingleId; exports.FractionalId = FractionalId; exports.Coordinate = Coordinate; exports.FlexId = FlexId; exports.RangeId = RangeId;
//# sourceMappingURL=chunk-IH23SN3Q.cjs.map