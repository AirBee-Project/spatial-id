import type { SingleId } from "../../spatial-id/singleId.js";
import { Coordinate } from "../coordinate.js";
import { Line } from "./line.js";
import { Shape } from "./shape.js";
/**
 * 3 点で表す三角形。
 *
 * @category Shape
 */
export declare class Triangle extends Shape {
    /** 三角形の 3 頂点。 */
    readonly points: readonly [Coordinate, Coordinate, Coordinate];
    private constructor();
    /** 3 頂点の座標から {@link Triangle} を作成する。 */
    static create(points: readonly [Coordinate, Coordinate, Coordinate]): Triangle;
    center(): Coordinate;
    /** 面積（m²）。ECEF 上の平面として求める。 */
    area(): number;
    /** 3 頂点の {@link Coordinate} に分解する。 */
    expandCoordinates(): Coordinate[];
    /** 3 辺の {@link Line} に分解する。 */
    expandLines(): Line[];
    coverSingleIds(z: number): SingleId[];
}
