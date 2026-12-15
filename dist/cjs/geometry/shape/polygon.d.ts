import type { SingleId } from "../../spatial-id/singleId.js";
import { Coordinate } from "../coordinate.js";
import { Epsilon } from "../epsilon.js";
import type { Line } from "./line.js";
import { Shape } from "./shape.js";
import { Triangle } from "./triangle.js";
/**
 * 同一平面上にある頂点の列で表す多角形。
 *
 * @category Shape
 */
export declare class Polygon extends Shape {
    private readonly _vertices;
    private constructor();
    /**
     * 頂点の列から {@link Polygon} を作成する。
     *
     * 次の整理と検証を行う。
     * - 直前の頂点と `epsilon` 以内の頂点を取り除く
     * - 始点と終点が `epsilon` 以内なら、終点を取り除く
     *
     * @throws {@link GeometryError} `PolygonTooFewVertices` 正規化後の頂点が 3 未満のとき
     * @throws {@link GeometryError} `PolygonZeroArea` 面積が 0（共線など）のとき
     * @throws {@link GeometryError} `PolygonSelfIntersecting` リングが自己交差しているとき
     */
    static create(rawPoints: readonly Coordinate[], epsilon?: Epsilon): Polygon;
    /**
     * 検証済みの頂点列から {@link Polygon} を作成する。
     *
     * @internal
     */
    static createUnchecked(vertices: readonly Coordinate[]): Polygon;
    /** 頂点の列。 */
    get vertices(): readonly Coordinate[];
    center(): Coordinate;
    /** 頂点の {@link Coordinate} に分解する。 */
    expandCoordinates(): Coordinate[];
    /** 三角形分割したときの、各三角形の辺を {@link Line} で返す。 */
    expandLines(): Line[];
    /** {@link Triangle} に分割する。 */
    expandTriangles(): Triangle[];
    coverSingleIds(z: number): SingleId[];
}
