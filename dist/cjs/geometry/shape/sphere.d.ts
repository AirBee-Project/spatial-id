import type { SingleId } from "../../spatial-id/singleId.js";
import type { Coordinate } from "../coordinate.js";
import { Shape } from "./shape.js";
/**
 * 中心と半径（m）で表す球。
 *
 * @category Shape
 */
export declare class Sphere extends Shape {
    private readonly _center;
    /** 半径（m）。 */
    readonly radiusM: number;
    private constructor();
    /**
     * 中心と半径から {@link Sphere} を作成する。
     *
     * 半径は `0` も受け付ける。半径が `0` の場合は、中心の点が属する空間IDを覆う。
     *
     * @throws {@link GeometryError} `RadiusNegative` `radiusM` が負または `NaN` のとき
     */
    static create(center: Coordinate, radiusM: number): Sphere;
    center(): Coordinate;
    /**
     * 球が覆う {@link SingleId} を返す。内部も含む。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @throws {@link GeometryError} 球が座標の範囲を超えるとき
     */
    coverSingleIds(z: number): SingleId[];
}
