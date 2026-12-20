import type { SingleId } from "../../spatial-id/singleId.js";
import { Coordinate } from "../coordinate.js";
import { Shape } from "./shape.js";
/**
 * 2 点を結ぶ線分。
 *
 * @category Shape
 */
export declare class Line extends Shape {
    /** 線分の両端。 */
    readonly points: readonly [Coordinate, Coordinate];
    private constructor();
    /** 両端の座標から {@link Line} を作成する。 */
    static create(points: readonly [Coordinate, Coordinate]): Line;
    center(): Coordinate;
    /** 両端の {@link Coordinate} に分解する。 */
    expandCoordinates(): Coordinate[];
    /**
     * 線分が通る {@link SingleId} を、始点側から順に返す。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverSingleIds(z: number): SingleId[];
    /**
     * 折れ線が通る {@link SingleId} を返す。重複は取り除かない。
     * 点が 1 つなら、その点を含むボクセルだけを返す。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @internal
     */
    static coverPolyline(coordinates: readonly Coordinate[], z: number): SingleId[];
}
