import type { RangeId } from "../../spatial-id/rangeId.js";
import type { SingleId } from "../../spatial-id/singleId.js";
import { Coordinate } from "../coordinate.js";
import { Polygon } from "./polygon.js";
import { Shape } from "./shape.js";
import { Solid } from "./solid.js";
/**
 * 両端の中心と半径（m）で表す円柱。
 *
 * @category Shape
 */
export declare class Cylinder extends Shape {
    /** 一方の底面の中心。 */
    readonly start: Coordinate;
    /** もう一方の底面の中心。 */
    readonly end: Coordinate;
    /** 半径（m）。 */
    readonly radiusM: number;
    private constructor();
    /**
     * 両端の中心と半径から {@link Cylinder} を作成する。
     *
     * 半径は `0` も受け付ける。半径が `0` またはほぼ `0` の場合は、中心線の線分として扱われる。
     *
     * @throws {@link GeometryError} `RadiusNegative` `radiusM` が負または `NaN` のとき
     */
    static create(start: Coordinate, end: Coordinate, radiusM: number): Cylinder;
    center(): Coordinate;
    /**
     * 円柱を 57 角柱で近似した {@link Solid} を返す。
     * 頂点は共有されて一致するので、許容誤差は `0` にしている。
     */
    roughSolid(): Solid;
    /**
     * ズームレベル `z` のボクセルに対して十分細かくなるよう、分割数を増やした近似の面を返す。
     * 分割数は 57 以上で、半径が大きいほど増える。
     * 高さが `0` またはほぼ `0` の場合は円盤を表す {@link Polygon} を 1 つだけ返し、
     * 半径が `0` またはほぼ `0` の場合は空を返す。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    roughSurfacesWithZ(z: number): Polygon[];
    /**
     * 円柱が覆う {@link SingleId} を返す。内部も含む。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverSingleIds(z: number): SingleId[];
    /**
     * 円柱が覆う範囲を {@link RangeId} で返す。{@link Cylinder.coverSingleIds} と同じ範囲を表す。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverRangeIds(z: number): RangeId[];
}
