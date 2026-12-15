"use strict";Object.defineProperty(exports, "__esModule", {value: true});





var _chunkRJMWCXIGcjs = require('./chunk-RJMWCXIG.cjs');


var _chunkABLPVK4Jcjs = require('./chunk-ABLPVK4J.cjs');

// src/collection/http/spatialIdMap.ts
var SpatialIdMap = class _SpatialIdMap {
  
  constructor(raw) {
    this.owner = new (0, _chunkRJMWCXIGcjs.RawOwner)(raw);
  }
  /**
   * `url` のファイルに記録されている値の型だけを読む。
   *
   * 列挙型のファイルならバリアントの名前の配列、それ以外なら型名の文字列を返す。返り値はそのまま {@link SpatialIdMap.open} に渡せる。
   *
   * @throws `TypeError` `url` を解決できないとき
   * @throws `Error` 取得に失敗したとき、またはファイルが disk 形式でないとき
   */
  static async valueType(url) {
    return await _chunkABLPVK4Jcjs.wasm.call(void 0, ).HttpSpatialIdMap.valueType(
      _chunkRJMWCXIGcjs.resolveUrl.call(void 0, url)
    );
  }
  /**
   * `url` のファイルを開く。`valueType` はファイルに記録した値の型で、異なる型を渡すと失敗する。
   *
   * 相対 URL は、ブラウザではページの URL を基準に解決する。
   *
   * @throws `TypeError` `url` を解決できないとき、`valueType` が {@link DiskValueType} でないとき、またはバリアントの名前に文字列でないものがあるとき
   * @throws `Error` 取得に失敗したとき、ファイルが disk 形式でないとき、または値の型が異なるとき
   */
  static async open(url, valueType) {
    const http = _chunkABLPVK4Jcjs.wasm.call(void 0, ).HttpSpatialIdMap;
    const resolved = _chunkRJMWCXIGcjs.resolveUrl.call(void 0, url);
    if (typeof valueType === "string") {
      return new _SpatialIdMap(await http.open(resolved, valueType));
    }
    if (typeof valueType !== "object" || valueType === null) {
      throw new TypeError("valueType must be a DiskValueType");
    }
    const proto = Object.getPrototypeOf(valueType);
    if (!Array.isArray(valueType) && proto !== Object.prototype && proto !== null) {
      throw new TypeError("valueType must be a DiskValueType");
    }
    const variants = Array.isArray(valueType) ? valueType : Object.values(valueType);
    if (!variants.every((name) => typeof name === "string")) {
      throw new TypeError("enum variants must be strings");
    }
    return new _SpatialIdMap(await http.openEnum(resolved, variants));
  }
  /**
   * `id` と重なる部分を `id` で切り取り、値と組にして返す。
   *
   * @throws `RangeError` 整数の値が `Number.MAX_SAFE_INTEGER` を超えるとき
   * @throws `Error` 取得に失敗したとき、またはファイルが開いたあとに置き換えられたとき
   */
  async get(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(await this.owner.raw.get(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /** {@link SpatialIdMap.get} と異なり切り取らず、`id` と重なる ID をそのまま値と組にして返す。 */
  async getOverlapping(id) {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdIter)(await this.owner.raw.getOverlapping(_chunkRJMWCXIGcjs.encodeId.call(void 0, id)));
  }
  /**
   * ファイルの中身を、ページを読みながら返す。`for await` で回す。
   * {@link SpatialIdAsyncIter.flexIds} で、内部で持つ {@link FlexId} のまま受け取れる。
   * {@link SpatialIdAsyncIter.timeInterval} で、時間方向に隣り合う同じ値を結合した列に切り替えられる。
   *
   * ```ts
   * for await (const [id, value] of map.iter()) {}
   * for await (const [id, value] of map.iter().timeInterval(AllowedIntervals.calendar())) {}
   * ```
   */
  iter() {
    return new (0, _chunkRJMWCXIGcjs.SpatialIdAsyncIter)(
      () => this.owner.raw.iter(),
      (allowed) => this.owner.raw.timeInterval(allowed)
    );
  }
  /** ファイルの中身を、ページを読みながら {@link RangeId} と値の組で返す。 */
  [Symbol.asyncIterator]() {
    return this.iter()[Symbol.asyncIterator]();
  }
  /** ファイルに記録された {@link FlexId} の数。ファイル全体を読む。 */
  count() {
    return this.owner.raw.count();
  }
  /** 空かどうかを判定する。開いたときに読んだ情報で判定し、取得はしない。 */
  isEmpty() {
    return this.owner.raw.isEmpty();
  }
  /**
   * 取得したページを持つ Wasm のメモリを解放する。呼ばなくても、GC で回収されたときに解放される。
   *
   * 読み出し中の Promise は、解放したあとも最後まで読む。
   * 解放したあとにほかのメソッドを呼ぶと例外を投げる。2回目以降の呼び出しは何もしない。
   */
  [Symbol.dispose]() {
    this.owner.dispose();
  }
};



exports.SpatialIdMap = SpatialIdMap;
//# sourceMappingURL=chunk-NOYQBPJV.cjs.map