/**
 * disk 形式のファイルを HTTP の Range リクエストで読む、読み取り専用のマップ。
 *
 * - {@link SpatialIdMap}: 時空間 ID の場所ごとに値を持つマップ。時空間 ID の集合は、値の型 `"empty"` で開く
 *
 * 読み出しは必要なページだけを取得し、Promise で返す。`iter()` は、ページを読みながら要素を返す非同期イテレーターを返す。
 *
 * ```ts
 * const map = await SpatialIdMap.open("https://example.com/risk.sid", "uint32");
 * console.log([...(await map.get(SingleId.create(20, 0, 931000, 412000)))]);
 * ```
 *
 * @disableGroups
 * @sortStrategy documents-first
 * @module
 */

// 利用者の lib に esnext.disposable がなくても、d.ts の Disposable と Symbol.dispose を解決できるようにする。
/// <reference lib="esnext.disposable" preserve="true" />

// biome-ignore assist/source/organizeImports: @sortStrategy documents-first はドキュメント以外を並べ替えないので、docs はこの export の順に並ぶ
export { SpatialIdMap, type DiskValueType } from "./spatialIdMap.js";
