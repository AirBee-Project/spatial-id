"use strict";Object.defineProperty(exports, "__esModule", {value: true}); function _nullishCoalesce(lhs, rhsFn) { if (lhs != null) { return lhs; } else { return rhsFn(); } } function _optionalChain(ops) { let lastAccessLHS = undefined; let value = ops[0]; let i = 1; while (i < ops.length) { const op = ops[i]; const fn = ops[i + 1]; i += 2; if ((op === 'optionalAccess' || op === 'optionalCall') && value == null) { return undefined; } if (op === 'access' || op === 'optionalAccess') { lastAccessLHS = value; value = fn(value); } else if (op === 'call' || op === 'optionalCall') { value = fn((...args) => value.call(lastAccessLHS, ...args)); lastAccessLHS = undefined; } } return value; }

var _chunkBHKQX4E6cjs = require('./chunk-BHKQX4E6.cjs');




var _chunkRJMWCXIGcjs = require('./chunk-RJMWCXIG.cjs');


var _chunkABLPVK4Jcjs = require('./chunk-ABLPVK4J.cjs');


var _chunkKBPOF2C2cjs = require('./chunk-KBPOF2C2.cjs');



var _chunkO26PXW2Ocjs = require('./chunk-O26PXW2O.cjs');

// src/collection/mem/json.ts
var SCHEMA_URL = "https://airbee-project.github.io/schemas/json/v1.0.json";
function encodeRange([start, end]) {
  return start === end ? [start] : [start, end];
}
function decodeRange(value, key) {
  if (value === void 0) return void 0;
  if (Array.isArray(value)) {
    if (value.length === 1 && typeof value[0] === "number") return value[0];
    if (value.length === 2 && typeof value[0] === "number" && typeof value[1] === "number") {
      return [value[0], value[1]];
    }
  }
  throw new TypeError(`"${key}" must be an array of 1 or 2 numbers`);
}
function encodeJsonEntry(id, ref) {
  const json = {
    z: id.z,
    f: encodeRange(id.f),
    x: encodeRange(id.x),
    y: encodeRange(id.y)
  };
  if (!id.i.equals(_chunkO26PXW2Ocjs.Interval.WHOLE)) {
    json.i = id.i.seconds();
    json.t = encodeRange(id.t);
  }
  if (ref !== void 0) json.ref = ref;
  return json;
}
function decodeJsonEntry(json) {
  if (typeof json !== "object" || json === null) {
    throw new TypeError("a spatial id must be an object");
  }
  const { z, f, x, y, i, t } = json;
  if (typeof z !== "number") throw new TypeError('"z" must be a number');
  const zoom = _chunkO26PXW2Ocjs.ZoomLevel.create(z);
  const id = _chunkKBPOF2C2cjs.RangeId.create(
    z,
    _nullishCoalesce(decodeRange(f, "f"), () => ( [zoom.fMin(), zoom.fMax()])),
    _nullishCoalesce(decodeRange(x, "x"), () => ( [0, zoom.xyMax()])),
    _nullishCoalesce(decodeRange(y, "y"), () => ( [0, zoom.xyMax()]))
  );
  const tPair = decodeRange(t, "t");
  if (i === void 0 && tPair === void 0) return id;
  if (typeof i !== "number" || tPair === void 0) {
    throw new TypeError('"i" and "t" must both be present or both be absent');
  }
  return id.timeWith(i, tPair);
}
function encodeJsonDocument(data) {
  return {
    $schema: SCHEMA_URL,
    meta: { version: "v1.0", description: "" },
    option: {},
    data: [data]
  };
}
function singleSeries(json) {
  const data = _optionalChain([json, 'optionalAccess', _ => _.data]);
  if (!Array.isArray(data) || data.length !== 1) {
    throw new TypeError('"data" must be an array of exactly 1 entry');
  }
  const entry = data[0];
  if (!Array.isArray(_optionalChain([entry, 'optionalAccess', _2 => _2.ids]))) {
    throw new TypeError('"data[0].ids" must be an array');
  }
  return { value: entry.value, ids: entry.ids };
}
function decodeJsonSet(json) {
  return singleSeries(json).ids.map(decodeJsonEntry);
}
function decodeJsonMap(json) {
  const { value, ids } = singleSeries(json);
  if (!Array.isArray(value)) {
    throw new TypeError('"data[0].value" must be an array');
  }
  return ids.map((id) => {
    const ref = _optionalChain([id, 'optionalAccess', _3 => _3.ref]);
    if (typeof ref !== "number" || !Object.hasOwn(value, ref)) {
      throw new TypeError(`"ref" must be an index of "value", found ${ref}`);
    }
    return [decodeJsonEntry(id), _nullishCoalesce(value[ref], () => ( void 0))];
  });
}

// src/collection/mem/spatialIdSet.ts
var SpatialIdSet = class _SpatialIdSet {
  
  /** 空の集合を作る。`ids` を渡すと、それらを挿入した集合を作る。 */
  constructor(ids) {
    this.owner = new (0, _chunkRJMWCXIGcjs.RawOwner)(new (_chunkABLPVK4Jcjs.wasm.call(void 0, )).SpatialIdSet());
    if (ids !== void 0) {
      for (const id of ids) this.insert(id);
    }
  }
  // geometry と spatial-id の型は `create` で作り、コンストラクターを公開していない。
  // それにそろえて `create` を用意しつつ、JS の Set と同じ `new` でも作れるようコンストラクターも公開している。
  /** {@link SpatialIdSet} を作る。`new SpatialIdSet(ids)` と同じ。 */
  static create(ids) {
    return new _SpatialIdSet(ids);
  }
  /** `map` の値を捨て、値がある場所だけを持つ集合を作る。`map` は変わらない。 */
  static from(map) {
    return _SpatialIdSet.wrap(_chunkABLPVK4Jcjs.wasm.call(void 0, ).SpatialIdSet.fromMap(map["owner"].raw));
  }
  /**
   * {@link SpatialIdJson} から集合を作る。`data` はちょうど1件でなければならない。
   *
   * ```ts
   * const set = SpatialIdSet.fromJSON(JSON.parse(text));
   * ```
   *
   * @throws {@link spatial-id!SpatialIdError} ID の値が範囲外のとき
   * @throws `TypeError` スキーマに沿っていないとき
   */
  static fromJSON(json) {
    return new _SpatialIdSet(decodeJsonSet(json));
  }
  static wrap(raw) {
    const wrapped = Object.create(_SpatialIdSet.prototype);
    wrapped.owner = new (0, _chunkRJMWCXIGcjs.RawOwner)(raw);
    return wrapped;
  }
  /** `id` が占める場所を集合に加える。 */
  insert(id) {
    this.owner.raw.insert(_chunkRJMWCXIGcjs.encodeId.call(void 0, id));
  }
  /** 集合のうち `id` と重なる部分を、`id` で切り取って返す。 */
  get(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.get(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** 集合から `id` と重なる部分を取り除き、取り除いた部分を返す。 */
  remove(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.remove(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** {@link SpatialIdSet.get} と異なり切り取らず、`id` と重なる ID をそのまま返す。 */
  getOverlapping(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.getOverlapping(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** {@link SpatialIdSet.remove} と異なり切り取らず、`id` と重なる ID をそのまま取り除いて返す。 */
  removeOverlapping(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.removeOverlapping(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** `id` と面で接している ID を重複なく返す。`id` 自身と重なる ID は除く。 */
  spatialFaceNeighbors(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.spatialFaceNeighbors(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** 和集合を新しく作る。 */
  union(other) {
    return _SpatialIdSet.wrap(this.owner.raw.union(other.owner.raw));
  }
  /** 積集合を新しく作る。 */
  intersection(other) {
    return _SpatialIdSet.wrap(this.owner.raw.intersection(other.owner.raw));
  }
  /** `other` と重なる場所を取り除いた差集合を新しく作る。 */
  difference(other) {
    return _SpatialIdSet.wrap(this.owner.raw.difference(other.owner.raw));
  }
  /**
   * `for...of` で取り出せる ID の数。
   *
   * 内部では重なりや隣り合う ID をまとめて持つので、挿入した回数とは一致しない。
   */
  count() {
    return this.owner.raw.count();
  }
  /** 空かどうかを判定する。 */
  isEmpty() {
    return this.owner.raw.isEmpty();
  }
  /** すべての ID を取り除く。 */
  clear() {
    this.owner.raw.clear();
  }
  /**
   * 集合の中身を返す。{@link SpatialIdIter.flexIds} で、内部で持つ {@link FlexId} のまま受け取れる。
   * {@link SpatialIdIter.timeInterval} で、時間方向に隣り合う ID を結合した列に切り替えられる。
   *
   * ```ts
   * const id = SingleId.create(12, 0, 3638, 1614);
   * const set = new SpatialIdSet([id.timeWith(Interval.HOUR, 0), id.timeWith(Interval.HOUR, 1)]);
   * [...set.iter().timeInterval(AllowedIntervals.calendar())].map(String); // ["12/0/3638/1614_3600/0:1"]
   * ```
   */
  iter() {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(
      () => this.owner.raw.ids(),
      (allowed) => this.owner.raw.timeInterval(allowed)
    );
  }
  /** 集合の中身を {@link RangeId} で返す。最初の要素を取り出した時点の中身を返す。 */
  *[Symbol.iterator]() {
    yield* this.iter();
  }
  /**
   * {@link SpatialIdJson} に変換する。`JSON.stringify(set)` で JSON 文字列にできる。
   *
   * 時間方向に隣り合う ID は、{@link time!AllowedIntervals.calendar} の単位でつなげて書き出す。
   */
  toJSON() {
    const ids = this.iter().timeInterval(_chunkBHKQX4E6cjs.AllowedIntervals.calendar());
    return encodeJsonDocument({
      name: "",
      ids: Array.from(ids, (id) => encodeJsonEntry(id))
    });
  }
  /**
   * Wasm のメモリをすぐに解放する。呼ばなくても、GC で回収されたときに解放される。
   *
   * `using` で宣言すると、スコープを抜けたときに自動で呼ばれる。
   *
   * ```ts
   * {
   *   using set = SpatialIdSet.create(ids);
   *   console.log(set.count());
   * } // ここで解放される
   * ```
   *
   * `using` を使えないときは、`set[Symbol.dispose]()` で直接呼ぶ。
   * 解放したあとにほかのメソッドを呼んだり、演算に渡したりすると例外を投げる。2回目以降の呼び出しは何もしない。
   */
  [Symbol.dispose]() {
    this.owner.dispose();
  }
};

// src/collection/mem/spatialIdMap.ts
var SpatialIdMap = class _SpatialIdMap {
  
  /**
   * 空のマップを作る。`entries` を渡すと、先頭から順に挿入したマップを作る。
   *
   * @throws `TypeError` 値に {@link SpatialIdValue} 以外が含まれるとき
   */
  constructor(entries) {
    this.owner = new (0, _chunkRJMWCXIGcjs.RawOwner)(new (_chunkABLPVK4Jcjs.wasm.call(void 0, )).SpatialIdMap());
    if (entries !== void 0) {
      for (const [id, value] of entries) this.insert(id, value);
    }
  }
  // geometry と spatial-id の型は `create` で作り、コンストラクターを公開していない。
  // それにそろえて `create` を用意しつつ、JS の Map と同じ `new` でも作れるようコンストラクターも公開している。
  /** {@link SpatialIdMap} を作る。`new SpatialIdMap(entries)` と同じ。 */
  static create(entries) {
    return new _SpatialIdMap(entries);
  }
  /** `set` の各場所に `undefined` を入れたマップを作る。`set` は変わらない。 */
  static from(set) {
    return _SpatialIdMap.wrap(_chunkABLPVK4Jcjs.wasm.call(void 0, ).SpatialIdMap.fromSet(set["owner"].raw));
  }
  /**
   * {@link SpatialIdJson} からマップを作る。`data` はちょうど1件で、各 ID は `ref` で値を指さなければならない。
   *
   * ```ts
   * const map = SpatialIdMap.fromJSON<number>(JSON.parse(text));
   * ```
   *
   * @throws {@link spatial-id!SpatialIdError} ID の値が範囲外のとき
   * @throws `TypeError` スキーマに沿っていないか、値に {@link SpatialIdValue} 以外が含まれるとき
   */
  static fromJSON(json) {
    return new _SpatialIdMap(decodeJsonMap(json));
  }
  static wrap(raw) {
    const wrapped = Object.create(_SpatialIdMap.prototype);
    wrapped.owner = new (0, _chunkRJMWCXIGcjs.RawOwner)(raw);
    return wrapped;
  }
  /**
   * `id` が占める場所に `value` を入れる。すでに値がある場所は上書きする。
   *
   * @throws `TypeError` `value` が {@link SpatialIdValue} でないとき
   */
  insert(id, value) {
    this.owner.raw.insert(_chunkRJMWCXIGcjs.encodeId.call(void 0, id), value);
  }
  /** `id` と重なる部分を `id` で切り取り、値と組にして返す。 */
  get(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.get(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** `id` と重なる部分を取り除き、取り除いた部分を値と組にして返す。 */
  remove(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.remove(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** {@link SpatialIdMap.get} と異なり切り取らず、`id` と重なる ID をそのまま値と組にして返す。 */
  getOverlapping(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.getOverlapping(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** {@link SpatialIdMap.remove} と異なり切り取らず、`id` と重なる ID をそのまま取り除き、値と組にして返す。 */
  removeOverlapping(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.removeOverlapping(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** `id` と面で接している ID を、重複なく値と組にして返す。`id` 自身と重なる ID は除く。 */
  spatialFaceNeighbors(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(this.owner.raw.spatialFaceNeighbors(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /**
   * `for...of` で取り出せる組の数。
   *
   * 内部では同じ値を持つ隣り合った場所をまとめて持つので、挿入した回数とは一致しない。
   */
  count() {
    return this.owner.raw.count();
  }
  /** 空かどうかを判定する。 */
  isEmpty() {
    return this.owner.raw.isEmpty();
  }
  /** すべての値を取り除く。 */
  clear() {
    this.owner.raw.clear();
  }
  /**
   * マップの中身を返す。{@link SpatialIdIter.flexIds} で、内部で持つ {@link FlexId} のまま受け取れる。
   * {@link SpatialIdIter.timeInterval} で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
   */
  iter() {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(
      () => this.owner.raw.entries(),
      (allowed) => this.owner.raw.timeInterval(allowed)
    );
  }
  /** マップの中身を {@link RangeId} と値の組で返す。最初の組を取り出した時点の中身を返す。 */
  *[Symbol.iterator]() {
    yield* this.iter();
  }
  /**
   * {@link SpatialIdJson} に変換する。`JSON.stringify(map)` で JSON 文字列にできる。
   *
   * 値は重複を除いて `value` に並べ、各 ID は `ref` でその添字を指す。値は `===` で比べる。
   * 時間方向に隣り合う ID は、{@link time!AllowedIntervals.calendar} の単位でつなげて書き出す。
   */
  toJSON() {
    const value = [];
    const refs = /* @__PURE__ */ new Map();
    const ids = [];
    for (const [id, v] of this.iter().timeInterval(
      _chunkBHKQX4E6cjs.AllowedIntervals.calendar()
    )) {
      let ref = refs.get(v);
      if (ref === void 0) {
        ref = value.push(v) - 1;
        refs.set(v, ref);
      }
      ids.push(encodeJsonEntry(id, ref));
    }
    return encodeJsonDocument({ name: "", value, ids });
  }
  /**
   * Wasm のメモリをすぐに解放する。呼ばなくても、GC で回収されたときに解放される。
   *
   * `using` で宣言すると、スコープを抜けたときに自動で呼ばれる。
   *
   * ```ts
   * {
   *   using map = SpatialIdMap.create(entries);
   *   console.log(map.count());
   * } // ここで解放される
   * ```
   *
   * `using` を使えないときは、`map[Symbol.dispose]()` で直接呼ぶ。
   * 解放したあとにほかのメソッドを呼んだり、演算に渡したりすると例外を投げる。2回目以降の呼び出しは何もしない。
   */
  [Symbol.dispose]() {
    this.owner.dispose();
  }
};




exports.SpatialIdSet = SpatialIdSet; exports.SpatialIdMap = SpatialIdMap;
//# sourceMappingURL=chunk-452NF3EK.cjs.map