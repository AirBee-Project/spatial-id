import type { RangeId } from "../../spatial-id/rangeId.js";
import type { SingleId } from "../../spatial-id/singleId.js";
import { Coordinate } from "../coordinate.js";
import { Epsilon } from "../epsilon.js";
import type { Line } from "./line.js";
import type { Polygon } from "./polygon.js";
import { Shape } from "./shape.js";
import type { Triangle } from "./triangle.js";
/**
 * 閉じた面で囲まれた立体。{@link Polygon} の集まりで表す。
 *
 * 面の辺がすべて偶数回現れる（隙間なく閉じている）ことを、作成時に検証する。
 *
 * @category Shape
 */
export declare class Solid extends Shape {
    private readonly _polygons;
    private readonly _epsilon;
    private constructor();
    /**
     * 面の集まりから {@link Solid} を作成する。頂点を持たない面は取り除く。
     * 辺の一致は、ECEF 座標を `epsilon` 刻みに丸めて判定する。
     *
     * @throws {@link GeometryError} `SolidNotWatertight` 有効な面がない、または閉じていないとき
     */
    static create(polygons: readonly Polygon[], epsilon?: Epsilon): Solid;
    /** 面を構成する {@link Polygon}。 */
    get polygons(): readonly Polygon[];
    center(): Coordinate;
    /** 全面の頂点を {@link Coordinate} に分解する。 */
    expandCoordinates(): Coordinate[];
    /** 全面を三角形分割したときの、各三角形の辺を {@link Line} で返す。 */
    expandLines(): Line[];
    /** 全面を {@link Triangle} に分割する。 */
    expandTriangles(): Triangle[];
    /** 面の {@link Polygon} を返す。 */
    expandPolygons(): Polygon[];
    /**
     * 立体が覆う {@link SingleId} を返す。内部も含む。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverSingleIds(z: number): SingleId[];
    /**
     * 立体が覆う範囲を、F 方向に連続する {@link RangeId} で返す。内部も含む。
     * {@link Solid.coverSingleIds} と同じ範囲を、より少ない件数で表す。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverRangeIds(z: number): RangeId[];
}
