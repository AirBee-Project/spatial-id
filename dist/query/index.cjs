"use strict";Object.defineProperty(exports, "__esModule", {value: true}); function _optionalChain(ops) { let lastAccessLHS = undefined; let value = ops[0]; let i = 1; while (i < ops.length) { const op = ops[i]; const fn = ops[i + 1]; i += 2; if ((op === 'optionalAccess' || op === 'optionalCall') && value == null) { return undefined; } if (op === 'access' || op === 'optionalAccess') { lastAccessLHS = value; value = fn(value); } else if (op === 'call' || op === 'optionalCall') { value = fn((...args) => value.call(lastAccessLHS, ...args)); lastAccessLHS = undefined; } } return value; }


var _chunk452NF3EKcjs = require('../chunk-452NF3EK.cjs');
require('../chunk-BHKQX4E6.cjs');


var _chunkNOYQBPJVcjs = require('../chunk-NOYQBPJV.cjs');



var _chunkRJMWCXIGcjs = require('../chunk-RJMWCXIG.cjs');


var _chunkABLPVK4Jcjs = require('../chunk-ABLPVK4J.cjs');


var _chunkKBPOF2C2cjs = require('../chunk-KBPOF2C2.cjs');
require('../chunk-O26PXW2O.cjs');

// src/query/query.ts
var nextInputId = 0;
var Query = class _Query {
  
  
  /** 型の `M` は実行時には残らないので、評価の仕方を選ぶために持つ。 */
  
  constructor(plan, sources, async) {
    this.plan = plan;
    this.sources = sources;
    this.async = async;
  }
  static from(source) {
    return _Query.of(source);
  }
  static of(source) {
    if (source instanceof _Query) return source;
    const name = `$${nextInputId++}`;
    return new _Query(
      { op: "input", name },
      /* @__PURE__ */ new Map([[name, source]]),
      source instanceof _chunkNOYQBPJVcjs.SpatialIdMap
    );
  }
  static encodeTargets(targets) {
    if (targets === void 0) return void 0;
    const ids = targets instanceof _chunkKBPOF2C2cjs.SpatialIdBase ? [targets] : [...targets];
    const out = new Float64Array(ids.length * 10);
    ids.forEach((id, n) => {
      out.set(_chunkRJMWCXIGcjs.encodeId.call(void 0, id), n * 10);
    });
    return out;
  }
  static toJsonValue(value) {
    return value === void 0 ? null : value;
  }
  wrap(plan) {
    return new _Query(plan, this.sources, this.async);
  }
  shift(axis, z, index) {
    return this.wrap({ op: "shift", axis, z, index, input: this.plan });
  }
  /** ズームレベル `z` のインデックスで、F 方向へ `index` 個分だけ平行移動する。 */
  shiftF(z, index) {
    return this.shift("f", z, index);
  }
  /** ズームレベル `z` のインデックスで、X 方向へ `index` 個分だけ平行移動する。 */
  shiftX(z, index) {
    return this.shift("x", z, index);
  }
  /** ズームレベル `z` のインデックスで、Y 方向へ `index` 個分だけ平行移動する。 */
  shiftY(z, index) {
    return this.shift("y", z, index);
  }
  /**
   * 空間3軸（F・X・Y）をズームレベル `z` まで粗くし、同じ ID にまとまる値を `policy` で1つにする。
   *
   * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
   */
  zoomOutFxy(z, policy) {
    return this.wrap({ op: "zoomOutFxy", z, policy, input: this.plan });
  }
  extrude(axis, z, start, end, policy) {
    return this.wrap({
      op: "extrude",
      axis,
      z,
      start,
      end,
      policy,
      input: this.plan
    });
  }
  /**
   * ズームレベル `z` の F の範囲 `[start, end]` へ引き延ばし、重なる値を `policy` で1つにする。
   *
   * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
   */
  extrudeF(z, start, end, policy) {
    return this.extrude("f", z, start, end, policy);
  }
  /** {@link Query.extrudeF} と同じだが、X 方向へ引き延ばす。 */
  extrudeX(z, start, end, policy) {
    return this.extrude("x", z, start, end, policy);
  }
  /** {@link Query.extrudeF} と同じだが、Y 方向へ引き延ばす。 */
  extrudeY(z, start, end, policy) {
    return this.extrude("y", z, start, end, policy);
  }
  falloff(axis, z, radius, policy, options) {
    return this.wrap({
      op: "falloff",
      axis,
      z,
      radius,
      direction: _optionalChain([options, 'optionalAccess', _ => _.direction]),
      pattern: _optionalChain([options, 'optionalAccess', _2 => _2.pattern]),
      policy,
      input: this.plan
    });
  }
  /**
   * ズームレベル `z` のインデックスで、F 方向へ値を減らしながら `radius` 個分だけ広げる。広げた値は距離 `radius` で 0 になる。
   * 重なる値は `policy` で1つにする。
   *
   * `options.pattern` で減らし方を選ぶ（既定は `linear`）。
   * `options.direction` に `upper`（座標の大きい側）か `lower`（小さい側）を渡すと、その側にだけ広げる。省くと両側に広げる。
   */
  falloffF(z, radius, policy, options) {
    return this.falloff("f", z, radius, policy, options);
  }
  /** {@link Query.falloffF} と同じだが、X 方向へ広げる。 */
  falloffX(z, radius, policy, options) {
    return this.falloff("x", z, radius, policy, options);
  }
  /** {@link Query.falloffF} と同じだが、Y 方向へ広げる。 */
  falloffY(z, radius, policy, options) {
    return this.falloff("y", z, radius, policy, options);
  }
  /**
   * 対応表 `table` に従って値を変換する。`table` にない値は `defaultValue` に変換する。
   *
   * `table` には `Map` や `[変換元, 変換先]` の配列など、組を返す任意の Iterable を渡せる。
   * 同じ変換元が複数あるときは、後の値が使われる。
   */
  remapOr(table, defaultValue) {
    const entries = [];
    for (const [k, v] of table) {
      entries.push([_Query.toJsonValue(k), _Query.toJsonValue(v)]);
    }
    return this.wrap({
      op: "remapOr",
      table: entries,
      default: _Query.toJsonValue(defaultValue),
      input: this.plan
    });
  }
  /**
   * `other` と重ね合わせ、重なる部分の値を `policy` で1つにする。片側にしかない部分はそのまま残す。
   *
   * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
   * どちらかが {@link ReadAsync} なら、結果も {@link ReadAsync} になる。
   */
  merge(other, policy) {
    const rhs = _Query.of(other);
    return new _Query(
      { op: "merge", policy, lhs: this.plan, rhs: rhs.plan },
      new Map([...this.sources, ...rhs.sources]),
      this.async || rhs.async
    );
  }
  /** Wasm の Query を作ってソースを結びつける。途中で失敗したら、作った Query を解放してから投げる。 */
  build() {
    const raw = new (_chunkABLPVK4Jcjs.wasm.call(void 0, )).Query(JSON.stringify(this.plan));
    try {
      for (const [name, source] of this.sources) {
        if (source instanceof _chunkNOYQBPJVcjs.SpatialIdMap) {
          raw.bindHttpMap(name, source["owner"].raw);
        } else {
          raw.bindMap(name, source["owner"].raw);
        }
      }
    } catch (e) {
      raw.free();
      throw e;
    }
    return raw;
  }
  /**
   * 読み方に合わせて評価する。{@link ReadAsync} では、積む途中の失敗も Promise の失敗にする。
   *
   * Wasm の Query は評価すると解放されるので、評価のたびに作り直す。
   */
  evaluate(options, sync, async) {
    if (this.async) {
      const signal = _optionalChain([options, 'optionalAccess', _3 => _3.signal]);
      return Promise.resolve().then(
        () => async(this.build(), signal)
      );
    }
    _optionalChain([options, 'optionalAccess', _4 => _4.signal, 'optionalAccess', _5 => _5.throwIfAborted, 'call', _6 => _6()]);
    return sync(this.build());
  }
  /** 演算のパラメーターがすべて正しいかを確かめる。正しくなければ例外を投げる。読み方によらず、入力は読まない。 */
  validate() {
    this.build().validate();
  }
  /**
   * 評価し、`targets` の中にある部分を値と組にして返す。`targets` を省くと全体を返す。
   *
   * 結果は {@link collection!SpatialIdIter} で返す。{@link spatial-id!FlexId} や {@link spatial-id!SingleId} で受け取るには、
   * {@link collection!SpatialIdIter.flexIds} や {@link collection!SpatialIdIter.singleIds} を使う。
   * {@link ReadAsync} の Query は、評価に要る範囲だけを入力から取得し、Promise で返す。
   */
  get(targets, options) {
    return this.evaluate(
      options,
      (raw) => new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(raw.get(_Query.encodeTargets(targets), false)),
      async (raw, signal) => new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(
        await raw.getAsync(_Query.encodeTargets(targets), false, signal)
      )
    );
  }
  /**
   * {@link Query.get} と同じく評価するが、返す要素を `targets` で切り取らない。
   * `targets` からはみ出した、より大きな ID が返ることがある。
   */
  getOverlapping(targets, options) {
    return this.evaluate(
      options,
      (raw) => new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(raw.get(_Query.encodeTargets(targets), true)),
      async (raw, signal) => new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(
        await raw.getAsync(_Query.encodeTargets(targets), true, signal)
      )
    );
  }
  /** 全体を評価し、結果を {@link SpatialIdMap} にして返す。 */
  toMap(options) {
    return this.evaluate(
      options,
      (raw) => _chunk452NF3EKcjs.SpatialIdMap["wrap"](raw.toMap()),
      async (raw, signal) => _chunk452NF3EKcjs.SpatialIdMap["wrap"](await raw.toMapAsync(signal))
    );
  }
  /** 全体を評価し、結果を値を持たない {@link SpatialIdSet} にして返す。 */
  toSet(options) {
    return this.evaluate(
      options,
      (raw) => _chunk452NF3EKcjs.SpatialIdSet["wrap"](raw.toSet()),
      async (raw, signal) => _chunk452NF3EKcjs.SpatialIdSet["wrap"](await raw.toSetAsync(signal))
    );
  }
};
_chunk452NF3EKcjs.SpatialIdMap.prototype.query = function() {
  return Query.from(this);
};
_chunkNOYQBPJVcjs.SpatialIdMap.prototype.query = function() {
  return Query.from(this);
};


exports.Query = Query;
//# sourceMappingURL=index.cjs.map