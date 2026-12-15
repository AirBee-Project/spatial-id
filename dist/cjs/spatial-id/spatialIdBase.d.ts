import type { Coordinate } from "../geometry/coordinate.js";
import type { FlexId } from "./flexId.js";
import type { RangeId } from "./rangeId.js";
import type { SingleId } from "./singleId.js";
import type { SpatialId } from "./spatialId.js";
/**
 * {@link SingleId}、{@link RangeId}、{@link FlexId} に共通する操作。
 *
 * 公開する型は閉じた union の {@link SpatialId} とし、このクラスは実装の共有にだけ使う。
 * @internal
 */
export declare abstract class SpatialIdBase implements Iterable<FlexId> {
    /** {@link RangeId} への変換。 */
    abstract toRangeId(): RangeId;
    /**
     * 1:1 で変換できる場合に {@link SingleId} へ変換する。
     * 複数の要素への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
     */
    abstract toSingleId(): SingleId;
    /**
     * 1:1 で変換できる場合に {@link FlexId} へ変換する。
     * 複数の要素への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
     */
    abstract toFlexId(): FlexId;
    /**
     * 同じ型で、すべての値が等しいかを判定する。
     *
     * 参照比較ではなく値で比べる。`Map` のキーや `Set` の要素として使うときは、
     * 値が等しければ同じ文字列になる {@link SpatialIdBase.toString} の結果を使う。
     */
    abstract equals(other: SpatialId): boolean;
    /** 文字列表現を返す。 */
    abstract toString(): string;
    /** {@link FlexId} のイテレータとして展開する。 */
    abstract flexIds(): Generator<FlexId>;
    /** {@link FlexId} のイテレータとして展開する。 */
    [Symbol.iterator](): Generator<FlexId>;
    /** この ID を構成する {@link SingleId} のイテレータを返す。 */
    abstract singleIds(): Generator<SingleId>;
    /** 時間を含まない、空間3次元（F/X/Y）の中心座標を返す。 */
    abstract spatialCenter(): Coordinate;
    /**
     * 時間を含まない、空間3次元（F/X/Y）の直方体を構成する8頂点の座標を返す。
     *
     * 現実空間のボクセルは緯度や高度によって歪むため、完全な直方体ではない。
     */
    abstract spatialVertices(): readonly [
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate
    ];
    /** この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。 */
    abstract secondsRange(): readonly [number, number];
    /** 時間の指定を外し、全時間に戻した自身を返す。 */
    abstract timeCleared(): SpatialId;
    /** 全時間を指しているかを判定する。 */
    timeIsWhole(): boolean;
    /** 指定された Unix 時刻（秒）を時間区間に含むかを判定する。 */
    timeContains(unixSeconds: number): boolean;
    /**
     * 整数文字列（例: "123", "-45"）を安全にパースする。
     * 小数点、指数表記、空文字、非数字が含まれる場合は null を返す。
     */
    protected static parseInteger(text: string): number | null;
}
