import { RangeId } from "../../spatial-id/rangeId.js";
import type { SpatialIdValue } from "./spatialIdMap.js";
/**
 * 単一の値 `[v]`、または範囲 `[start, end]`。
 *
 * @inline
 */
type Pair = [number] | [number, number];
/**
 * [時空間データスキーマ](https://airbee-project.github.io/schemas/json/v1.0.json) の JSON。
 *
 * `V` は `data[].value` の要素の型。
 */
export interface SpatialIdJson<V = unknown> {
    /** 準拠する JSON Schema の URL。 */
    $schema?: string;
    /** バージョン情報やデータの説明。 */
    meta: {
        /** スキーマのバージョン。 */
        version: string;
        /** データの説明。 */
        description?: string;
    };
    /** 利用者が自由に定義するメタデータ。 */
    option?: Record<string, unknown>;
    /** データ系列の配列。 */
    data: {
        /** データ系列の名前。 */
        name: string;
        /** 値の配列。各 ID は `ref` でこの添字を指す。値を持たない系列では省く。 */
        value?: V[];
        /** 時空間 ID の配列。`f`、`x`、`y` を省くと、その軸の全範囲を表す。 */
        ids: {
            /** ズームレベル。 */
            z: number;
            /** 高度方向のインデックス。 */
            f?: Pair;
            /** X 方向のインデックス。`start > end` のときは経度の周期境界をまたぐ。 */
            x?: Pair;
            /** Y 方向のインデックス。 */
            y?: Pair;
            /** 時間間隔の秒数。`t` と組で指定し、両方省くと全時間を表す。 */
            i?: number;
            /** 時間インデックス。 */
            t?: Pair;
            /** `value` の添字。 */
            ref?: number;
        }[];
    }[];
}
type Series<V> = SpatialIdJson<V>["data"][number];
type Entry = Series<unknown>["ids"][number];
export declare function encodeJsonEntry(id: RangeId, ref?: number): Entry;
export declare function encodeJsonDocument<V>(data: Series<V>): SpatialIdJson<V>;
export declare function decodeJsonSet(json: unknown): RangeId[];
export declare function decodeJsonMap<V extends SpatialIdValue>(json: unknown): [RangeId, V][];
export {};
