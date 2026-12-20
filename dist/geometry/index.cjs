"use strict";Object.defineProperty(exports, "__esModule", {value: true}); var _class;



var _chunk3AIXKSKQcjs = require('../chunk-3AIXKSKQ.cjs');






var _chunkIH23SN3Qcjs = require('../chunk-IH23SN3Q.cjs');



var _chunkO26PXW2Ocjs = require('../chunk-O26PXW2O.cjs');

// src/geometry/epsilon.ts
var Epsilon = (_class = class _Epsilon {
  /**
   * 既定の許容誤差（1 µm）。
   *
   * 地球規模の ECEF 座標（約 6.4e6 m）では f64 の分解能が約 1e-9 m のため、
   * それより十分大きく、空間 ID の最大ズームレベルの大きさより十分小さい値にしている。
   */
  static __initStatic() {this.DEFAULT = new _Epsilon(1e-6)}
  /** 許容誤差ゼロ。 */
  static __initStatic2() {this.ZERO = new _Epsilon(0)}
  
  constructor(meters) {
    this.meters = meters;
  }
  /**
   * メートル単位の値から {@link Epsilon} を作成する。`0` は許容される。
   *
   * @throws {@link GeometryError} `EpsilonOutOfRange` 負数、`NaN`、無限大のとき
   */
  static fromMeters(meters) {
    if (!(meters >= 0 && Number.isFinite(meters))) {
      throw new (0, _chunkIH23SN3Qcjs.GeometryError)({ kind: "EpsilonOutOfRange", epsilon: meters });
    }
    return new _Epsilon(meters);
  }
  /** メートル単位の値を返す。 */
  asMeters() {
    return this.meters;
  }
  /** `"{meters} m"` の形式で出力する。 */
  toString() {
    return `${this.meters} m`;
  }
}, _class.__initStatic(), _class.__initStatic2(), _class);

// src/geometry/wasm.ts
function restoreError(err) {
  if (typeof err !== "object" || err === null) return err;
  const raw = err;
  if (raw.domain === "geometry" && typeof raw.kind === "string") {
    return new (0, _chunkIH23SN3Qcjs.GeometryError)(raw);
  }
  if (raw.domain === "spatial-id" && typeof raw.kind === "string") {
    return new (0, _chunkO26PXW2Ocjs.SpatialIdError)(raw);
  }
  return err;
}
function callGeometryWasm(fn) {
  try {
    return fn();
  } catch (err) {
    throw restoreError(err);
  }
}
function encodeCoords(coords) {
  const out = new Float64Array(coords.length * 3);
  for (let i = 0; i < coords.length; i++) {
    const c = coords[i];
    out[i * 3] = c.latitude;
    out[i * 3 + 1] = c.longitude;
    out[i * 3 + 2] = c.altitude;
  }
  return out;
}
function decodeCoords(values) {
  const count = values.length / 3;
  const out = new Array(count);
  for (let i = 0; i < count; i++) {
    out[i] = _chunkIH23SN3Qcjs.Coordinate.createUnchecked(
      values[i * 3],
      values[i * 3 + 1],
      values[i * 3 + 2]
    );
  }
  return out;
}
function encodeRings(rings) {
  let totalVerts = 0;
  const ringLens = new Uint32Array(rings.length);
  for (let i = 0; i < rings.length; i++) {
    const len = rings[i].length;
    ringLens[i] = len;
    totalVerts += len;
  }
  const coords = new Float64Array(totalVerts * 3);
  let offset = 0;
  for (const ring of rings) {
    for (const c of ring) {
      coords[offset++] = c.latitude;
      coords[offset++] = c.longitude;
      coords[offset++] = c.altitude;
    }
  }
  return [coords, ringLens];
}

// src/geometry/shape/shape.ts
var Shape = class {
};

// src/geometry/shape/line.ts
var Line = class _Line extends Shape {
  /** 線分の両端。 */
  
  constructor(points) {
    super();
    this.points = points;
  }
  /** 両端の座標から {@link Line} を作成する。 */
  static create(points) {
    return new _Line([points[0], points[1]]);
  }
  center() {
    return _chunkIH23SN3Qcjs.Coordinate.centroid(this.points);
  }
  /** 両端の {@link Coordinate} に分解する。 */
  expandCoordinates() {
    return [...this.points];
  }
  /**
   * 線分が通る {@link SingleId} を、始点側から順に返す。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryLineCoverSingleIds(encodeCoords(this.points), zoom.value)
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
  /**
   * 折れ線が通る {@link SingleId} を返す。重複は取り除かない。
   * 点が 1 つなら、その点を含むボクセルだけを返す。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @internal
   */
  static coverPolyline(coordinates, z) {
    if (coordinates.length === 1) {
      return [coordinates[0].singleId(z)];
    }
    const ids = [];
    for (let i = 0; i + 1 < coordinates.length; i++) {
      ids.push(
        ..._Line.create([
          coordinates[i],
          coordinates[i + 1]
        ]).coverSingleIds(z)
      );
    }
    return ids;
  }
};

// src/geometry/shape/triangle.ts
var Triangle = class _Triangle extends Shape {
  /** 三角形の 3 頂点。 */
  
  constructor(points) {
    super();
    this.points = points;
  }
  /** 3 頂点の座標から {@link Triangle} を作成する。 */
  static create(points) {
    return new _Triangle([points[0], points[1], points[2]]);
  }
  center() {
    return _chunkIH23SN3Qcjs.Coordinate.centroid(this.points);
  }
  /** 面積（m²）。ECEF 上の平面として求める。 */
  area() {
    return callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryTriangleArea(encodeCoords(this.points))
    );
  }
  /** 3 頂点の {@link Coordinate} に分解する。 */
  expandCoordinates() {
    return [...this.points];
  }
  /** 3 辺の {@link Line} に分解する。 */
  expandLines() {
    const [p0, p1, p2] = this.points;
    return [
      Line.create([p0, p1]),
      Line.create([p1, p2]),
      Line.create([p2, p0])
    ];
  }
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryTriangleCoverSingleIds(
        encodeCoords(this.points),
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
};

// src/geometry/shape/polygon.ts
var Polygon = class _Polygon extends Shape {
  
  constructor(vertices) {
    super();
    this._vertices = vertices;
  }
  /**
   * 頂点の列から {@link Polygon} を作成する。
   *
   * 次の整理と検証を行う。
   * - 直前の頂点と `epsilon` 以内の頂点を取り除く
   * - 始点と終点が `epsilon` 以内なら、終点を取り除く
   *
   * @throws {@link GeometryError} `PolygonTooFewVertices` 正規化後の頂点が 3 未満のとき
   * @throws {@link GeometryError} `PolygonZeroArea` 面積が 0（共線など）のとき
   * @throws {@link GeometryError} `PolygonSelfIntersecting` リングが自己交差しているとき
   */
  static create(rawPoints, epsilon = Epsilon.DEFAULT) {
    const normalized = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryPolygonCreate(encodeCoords(rawPoints), epsilon.asMeters())
    );
    return new _Polygon(decodeCoords(normalized));
  }
  /**
   * 検証済みの頂点列から {@link Polygon} を作成する。
   *
   * @internal
   */
  static createUnchecked(vertices) {
    return new _Polygon(vertices);
  }
  /** 頂点の列。 */
  get vertices() {
    return this._vertices;
  }
  center() {
    return _chunkIH23SN3Qcjs.Coordinate.centroid(this._vertices);
  }
  /** 頂点の {@link Coordinate} に分解する。 */
  expandCoordinates() {
    return [...this._vertices];
  }
  /** 三角形分割したときの、各三角形の辺を {@link Line} で返す。 */
  expandLines() {
    return this.expandTriangles().flatMap((t) => t.expandLines());
  }
  /** {@link Triangle} に分割する。 */
  expandTriangles() {
    const coords = decodeCoords(
      callGeometryWasm(
        () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryPolygonExpandTriangles(encodeCoords(this._vertices))
      )
    );
    const result = [];
    for (let i = 0; i + 2 < coords.length; i += 3) {
      result.push(
        Triangle.create([
          coords[i],
          coords[i + 1],
          coords[i + 2]
        ])
      );
    }
    return result;
  }
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryPolygonCoverSingleIds(
        encodeCoords(this._vertices),
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
};

// src/geometry/shape/solid.ts
var Solid = class _Solid extends Shape {
  
  
  constructor(polygons, epsilon) {
    super();
    this._polygons = polygons;
    this._epsilon = epsilon;
  }
  /**
   * 面の集まりから {@link Solid} を作成する。頂点を持たない面は取り除く。
   * 辺の一致は、ECEF 座標を `epsilon` 刻みに丸めて判定する。
   *
   * @throws {@link GeometryError} `SolidNotWatertight` 有効な面がない、または閉じていないとき
   */
  static create(polygons, epsilon = Epsilon.DEFAULT) {
    const filtered = polygons.filter((p) => p.vertices.length > 0);
    const [coords, ringLens] = encodeRings(filtered.map((p) => p.vertices));
    callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometrySolidValidate(coords, ringLens, epsilon.asMeters())
    );
    return new _Solid(filtered, epsilon);
  }
  /** 面を構成する {@link Polygon}。 */
  get polygons() {
    return this._polygons;
  }
  center() {
    return _chunkIH23SN3Qcjs.Coordinate.centroid(this.expandCoordinates());
  }
  /** 全面の頂点を {@link Coordinate} に分解する。 */
  expandCoordinates() {
    return this._polygons.flatMap((p) => p.expandCoordinates());
  }
  /** 全面を三角形分割したときの、各三角形の辺を {@link Line} で返す。 */
  expandLines() {
    return this._polygons.flatMap((p) => p.expandLines());
  }
  /** 全面を {@link Triangle} に分割する。 */
  expandTriangles() {
    return this._polygons.flatMap((p) => p.expandTriangles());
  }
  /** 面の {@link Polygon} を返す。 */
  expandPolygons() {
    return [...this._polygons];
  }
  /**
   * 立体が覆う {@link SingleId} を返す。内部も含む。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const [coords, ringLens] = encodeRings(
      this._polygons.map((p) => p.vertices)
    );
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometrySolidCoverSingleIds(
        coords,
        ringLens,
        this._epsilon.asMeters(),
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
  /**
   * 立体が覆う範囲を、F 方向に連続する {@link RangeId} で返す。内部も含む。
   * {@link Solid.coverSingleIds} と同じ範囲を、より少ない件数で表す。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  coverRangeIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const [coords, ringLens] = encodeRings(
      this._polygons.map((p) => p.vertices)
    );
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometrySolidCoverRangeIds(
        coords,
        ringLens,
        this._epsilon.asMeters(),
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeIds.call(void 0, ids);
  }
};

// src/geometry/shape/cylinder.ts
var Cylinder = class _Cylinder extends Shape {
  /** 一方の底面の中心。 */
  
  /** もう一方の底面の中心。 */
  
  /** 半径（m）。 */
  
  constructor(start, end, radiusM) {
    super();
    this.start = start;
    this.end = end;
    this.radiusM = radiusM;
  }
  /**
   * 両端の中心と半径から {@link Cylinder} を作成する。
   *
   * 半径は `0` も受け付ける。半径が `0` またはほぼ `0` の場合は、中心線の線分として扱われる。
   *
   * @throws {@link GeometryError} `RadiusNegative` `radiusM` が負または `NaN` のとき
   */
  static create(start, end, radiusM) {
    if (!(radiusM >= 0)) {
      throw new (0, _chunkIH23SN3Qcjs.GeometryError)({ kind: "RadiusNegative", radius: radiusM });
    }
    return new _Cylinder(start, end, radiusM);
  }
  center() {
    return _chunkIH23SN3Qcjs.Coordinate.centroid([this.start, this.end]);
  }
  /**
   * 円柱を 57 角柱で近似した {@link Solid} を返す。
   * 頂点は共有されて一致するので、許容誤差は `0` にしている。
   */
  roughSolid() {
    return Solid.create(this.roughSurfacesWithZ(0), Epsilon.ZERO);
  }
  /**
   * ズームレベル `z` のボクセルに対して十分細かくなるよう、分割数を増やした近似の面を返す。
   * 分割数は 57 以上で、半径が大きいほど増える。
   * 高さが `0` またはほぼ `0` の場合は円盤を表す {@link Polygon} を 1 つだけ返し、
   * 半径が `0` またはほぼ `0` の場合は空を返す。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  roughSurfacesWithZ(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const [rawCoords, ringLens] = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryCylinderRoughSurfacesWithZ(
        encodeCoords([this.start, this.end]),
        this.radiusM,
        zoom.value
      )
    );
    const all = decodeCoords(rawCoords);
    const polygons = [];
    let offset = 0;
    for (let i = 0; i < ringLens.length; i++) {
      const len = ringLens[i];
      polygons.push(Polygon.createUnchecked(all.slice(offset, offset + len)));
      offset += len;
    }
    return polygons;
  }
  /**
   * 円柱が覆う {@link SingleId} を返す。内部も含む。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryCylinderCoverSingleIds(
        encodeCoords([this.start, this.end]),
        this.radiusM,
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
  /**
   * 円柱が覆う範囲を {@link RangeId} で返す。{@link Cylinder.coverSingleIds} と同じ範囲を表す。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  coverRangeIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryCylinderCoverRangeIds(
        encodeCoords([this.start, this.end]),
        this.radiusM,
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeIds.call(void 0, ids);
  }
};

// src/geometry/shape/sphere.ts
var Sphere = class _Sphere extends Shape {
  
  /** 半径（m）。 */
  
  constructor(center, radiusM) {
    super();
    this._center = center;
    this.radiusM = radiusM;
  }
  /**
   * 中心と半径から {@link Sphere} を作成する。
   *
   * 半径は `0` も受け付ける。半径が `0` の場合は、中心の点が属する空間IDを覆う。
   *
   * @throws {@link GeometryError} `RadiusNegative` `radiusM` が負または `NaN` のとき
   */
  static create(center, radiusM) {
    if (!(radiusM >= 0)) {
      throw new (0, _chunkIH23SN3Qcjs.GeometryError)({ kind: "RadiusNegative", radius: radiusM });
    }
    return new _Sphere(center, radiusM);
  }
  center() {
    return this._center;
  }
  /**
   * 球が覆う {@link SingleId} を返す。内部も含む。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   * @throws {@link GeometryError} 球が座標の範囲を超えるとき
   */
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometrySphereCoverSingleIds(
        this._center.latitude,
        this._center.longitude,
        this._center.altitude,
        this.radiusM,
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
};

// src/geometry/shape/tube.ts
var Tube = class _Tube {
  /** 折れ線の頂点。 */
  
  /** 半径（m）。 */
  
  constructor(points, radiusM) {
    this.points = points;
    this.radiusM = radiusM;
  }
  /**
   * 折れ線の頂点と半径から {@link Tube} を作成する。
   *
   * 半径は `0` も受け付ける。半径が `0` またはほぼ `0` の場合は、中心線の折れ線として扱われる。
   *
   * @throws {@link GeometryError} `TubeTooFewPoints` `points` が空のとき
   * @throws {@link GeometryError} `RadiusNegative` `radiusM` が負または `NaN` のとき
   */
  static create(points, radiusM) {
    if (points.length === 0) {
      throw new (0, _chunkIH23SN3Qcjs.GeometryError)({
        kind: "TubeTooFewPoints",
        count: points.length
      });
    }
    if (!(radiusM >= 0)) {
      throw new (0, _chunkIH23SN3Qcjs.GeometryError)({ kind: "RadiusNegative", radius: radiusM });
    }
    return new _Tube([...points], radiusM);
  }
  /**
   * 管が覆う {@link SingleId} を返す。内部も含む。
   * 頂点ごとの球と、隣り合う頂点を結ぶ円柱の結果を合わせる。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
   */
  coverSingleIds(z) {
    const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    const ids = callGeometryWasm(
      () => _chunk3AIXKSKQcjs.wasm.call(void 0, ).geometryTubeCoverSingleIds(
        encodeCoords(this.points),
        this.radiusM,
        zoom.value
      )
    );
    return _chunk3AIXKSKQcjs.decodeSingleIds.call(void 0, ids);
  }
};















exports.Coordinate = _chunkIH23SN3Qcjs.Coordinate; exports.Cylinder = Cylinder; exports.Ecef = _chunkIH23SN3Qcjs.Ecef; exports.Epsilon = Epsilon; exports.FractionalId = _chunkIH23SN3Qcjs.FractionalId; exports.GeometryError = _chunkIH23SN3Qcjs.GeometryError; exports.Line = Line; exports.Point = _chunkIH23SN3Qcjs.Point; exports.Polygon = Polygon; exports.Shape = Shape; exports.Solid = Solid; exports.Sphere = Sphere; exports.Triangle = Triangle; exports.Tube = Tube;
//# sourceMappingURL=index.cjs.map