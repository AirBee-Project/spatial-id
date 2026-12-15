"use strict";Object.defineProperty(exports, "__esModule", {value: true}); function _optionalChain(ops) { let lastAccessLHS = undefined; let value = ops[0]; let i = 1; while (i < ops.length) { const op = ops[i]; const fn = ops[i + 1]; i += 2; if ((op === 'optionalAccess' || op === 'optionalCall') && value == null) { return undefined; } if (op === 'access' || op === 'optionalAccess') { lastAccessLHS = value; value = fn(value); } else if (op === 'call' || op === 'optionalCall') { value = fn((...args) => value.call(lastAccessLHS, ...args)); lastAccessLHS = undefined; } } return value; }


var _chunkKBPOF2C2cjs = require('./chunk-KBPOF2C2.cjs');




var _chunkO26PXW2Ocjs = require('./chunk-O26PXW2O.cjs');

// src/collection/raw.ts
var RawOwner = class {
  
  constructor(raw) {
    this.current = raw;
  }
  /** 解放済みの値を Wasm に渡すと、受け取った側の借用が戻らずに使えなくなるので、渡す前に例外を投げる。 */
  get raw() {
    if (this.current === void 0) {
      throw new Error("the collection has already been disposed");
    }
    return this.current;
  }
  dispose() {
    const raw = this.current;
    this.current = void 0;
    _optionalChain([raw, 'optionalAccess', _ => _.free, 'call', _2 => _2()]);
  }
};
function encodeId(id) {
  const r = id.toRangeId();
  return Float64Array.of(
    r.z,
    r.f[0],
    r.f[1],
    r.x[0],
    r.x[1],
    r.y[0],
    r.y[1],
    r.i.seconds(),
    r.t[0],
    r.t[1]
  );
}
function flexIdFrom(at) {
  return _chunkKBPOF2C2cjs.FlexId.createUncheckedWithTime(
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(at(0)),
    at(1),
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(at(2)),
    at(3),
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(at(4)),
    at(5),
    _chunkO26PXW2Ocjs.TZoomLevel.createUnchecked(at(6)),
    at(7)
  );
}
function decodeFlexIdAt(values, n) {
  return flexIdFrom((k) => values[n * 8 + k]);
}
function decodeRangeIdAt(values, n) {
  const at = (k) => values[n * 10 + k];
  return _chunkKBPOF2C2cjs.RangeId.createUncheckedWithTime(
    _chunkO26PXW2Ocjs.ZoomLevel.createUnchecked(at(0)),
    [at(1), at(2)],
    [at(3), at(4)],
    [at(5), at(6)],
    _chunkO26PXW2Ocjs.Interval.create(at(7)),
    [at(8), at(9)]
  );
}
function encodeIntervals(intervals) {
  return Float64Array.from(intervals, (i) => i.seconds());
}
function resolveUrl(url) {
  const base = _optionalChain([globalThis, 'access', _3 => _3.location, 'optionalAccess', _4 => _4.href]);
  return new URL(url, base).href;
}

// src/collection/iter.ts
var SpatialIdIter = class _SpatialIdIter {
  
  
  
  
  /**
   * @param source Wasm が返した数値列か、それをコレクションから読む関数
   * @param merge {@link SpatialIdIter.timeInterval} で結合した列を、コレクションから読む関数
   * @param ranges 数値列が {@link RangeId} を表すか。`false` なら {@link FlexId}
   *
   * @internal
   */
  constructor(source, merge, ranges = false) {
    this.source = source;
    this.merge = merge;
    this.ranges = ranges;
  }
  /**
   * 数値列 `ids` の各 ID を `convert` で展開し、値があれば組にして返す。
   *
   * @param ranges 数値列が {@link RangeId} を表すか。`false` なら {@link FlexId}
   *
   * @internal
   */
  static *decode(ids, values, ranges, convert) {
    const length = ids.length / (ranges ? 10 : 8);
    for (let n = 0; n < length; n++) {
      const id = ranges ? decodeRangeIdAt(ids, n) : decodeFlexIdAt(ids, n);
      for (const converted of convert(id)) {
        yield values === void 0 ? converted : [converted, values[n]];
      }
    }
  }
  /** 各要素の ID を `convert` で展開し、値があれば組にして返す。 */
  each(convert) {
    if (this.loaded === void 0) {
      const raw = typeof this.source === "function" ? this.source() : this.source;
      this.loaded = raw instanceof Float64Array ? [raw, void 0] : raw;
    }
    const [ids, values] = this.loaded;
    return _SpatialIdIter.decode(ids, values, this.ranges, convert);
  }
  /** 各要素を {@link RangeId} に変えて返す。 */
  [Symbol.iterator]() {
    return this.each((id) => [id.toRangeId()]);
  }
  /**
   * 木が持つ {@link FlexId} のまま返すイテレーターに切り替える。
   *
   * @throws `TypeError` 時間方向に結合した列で呼んだとき
   */
  flexIds() {
    if (this.ranges) {
      throw new TypeError("flexIds() is not available on a merged iterator");
    }
    return this.each((id) => [id]);
  }
  /** 各要素を、その要素のズームレベルのまま {@link SingleId} へ展開して返すイテレーターに切り替える。 */
  singleIds() {
    return this.each((id) => id.singleIds());
  }
  /**
   * 各要素の空間をズームレベル `z` にそろえ、{@link SingleId} へ展開して返すイテレーターに切り替える。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき。呼んだ時点で投げる
   * @throws {@link spatial-id!SpatialIdError} `ZoomLevelTransitionOutOfRange` `z` より細かい要素に来たとき
   */
  singleIdsAtZoom(z) {
    _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    return this.each(
      (id) => id.toRangeId().spatialChildrenAtZoom(z).singleIds()
    );
  }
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
  timeInterval(allowed) {
    const merge = this.merge;
    if (merge === void 0) {
      throw new TypeError(
        "timeInterval() is only available on an iterator returned by iter()"
      );
    }
    const encoded = encodeIntervals(allowed);
    return new _SpatialIdIter(() => merge(encoded), void 0, true);
  }
};
var SpatialIdAsyncIter = class _SpatialIdAsyncIter {
  
  
  
  /**
   * @param open コレクションを読み始める関数
   * @param merge {@link SpatialIdAsyncIter.timeInterval} で結合した列を読み始める関数
   * @param ranges 数値列が {@link RangeId} を表すか。`false` なら {@link FlexId}
   *
   * @internal
   */
  constructor(open, merge, ranges = false) {
    this.open = open;
    this.merge = merge;
    this.ranges = ranges;
  }
  /** 読めた分ずつ、各要素の ID を `convert` で展開して値と組にして返す。 */
  async *each(convert) {
    const raw = this.open();
    try {
      for (let batch = await raw.next(); batch !== void 0; batch = await raw.next()) {
        const [ids, values] = batch;
        yield* SpatialIdIter.decode(
          ids,
          values,
          this.ranges,
          convert
        );
      }
    } finally {
      raw.free();
    }
  }
  /** 各要素を {@link RangeId} に変えて返す。 */
  [Symbol.asyncIterator]() {
    return this.each((id) => [id.toRangeId()]);
  }
  /**
   * 木が持つ {@link FlexId} のまま返す非同期イテレーターに切り替える。
   *
   * @throws `TypeError` 時間方向に結合した列で呼んだとき
   */
  flexIds() {
    if (this.ranges) {
      throw new TypeError("flexIds() is not available on a merged iterator");
    }
    return this.each((id) => [id]);
  }
  /** 各要素を、その要素のズームレベルのまま {@link SingleId} へ展開して返す非同期イテレーターに切り替える。 */
  singleIds() {
    return this.each((id) => id.singleIds());
  }
  /**
   * 各要素の空間をズームレベル `z` にそろえ、{@link SingleId} へ展開して返す非同期イテレーターに切り替える。
   *
   * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき。呼んだ時点で投げる
   * @throws {@link spatial-id!SpatialIdError} `ZoomLevelTransitionOutOfRange` `z` より細かい要素に来たとき
   */
  singleIdsAtZoom(z) {
    _chunkO26PXW2Ocjs.ZoomLevel.create(z);
    return this.each(
      (id) => id.toRangeId().spatialChildrenAtZoom(z).singleIds()
    );
  }
  /**
   * 空間の形と値が同じで時間方向に隣り合う要素を最長まで結合し、`allowed` のうち区間を割り切る最も粗い単位で表した列に切り替える。
   * 空間のズームレベルは変えない。結合の仕方は {@link SpatialIdIter.timeInterval} と同じ。
   *
   * @throws `TypeError` `iter()` が返したもの以外で呼んだとき
   */
  timeInterval(allowed) {
    const merge = this.merge;
    if (merge === void 0) {
      throw new TypeError(
        "timeInterval() is only available on an iterator returned by iter()"
      );
    }
    const encoded = encodeIntervals(allowed);
    return new _SpatialIdAsyncIter(() => merge(encoded), void 0, true);
  }
};







exports.RawOwner = RawOwner; exports.encodeId = encodeId; exports.resolveUrl = resolveUrl; exports.SpatialIdIter = SpatialIdIter; exports.SpatialIdAsyncIter = SpatialIdAsyncIter;
//# sourceMappingURL=chunk-RJMWCXIG.cjs.map