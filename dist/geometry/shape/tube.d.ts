import type { SingleId } from "../../spatial-id/singleId.js";
import type { Coordinate } from "../coordinate.js";
/**
 * 折れ線に沿った一定の半径（m）の管。
 *
 * @category Shape
 */
export declare class Tube {
    /** 折れ線の頂点。 */
    readonly points: readonly Coordinate[];
    /** 半径（m）。 */
    readonly radiusM: number;
    private constructor();
    /**
     * 折れ線の頂点と半径から {@link Tube} を作成する。
     *
     * @throws {@link GeometryError} `RadiusNegative` `radiusM` が正でない（`NaN` を含む）とき
     */
    static create(points: readonly Coordinate[], radiusM: number): Tube;
    /**
     * 管が覆う {@link SingleId} を返す。内部も含む。
     * 頂点ごとの球と、隣り合う頂点を結ぶ円柱の結果を合わせる。頂点がなければ空。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverSingleIds(z: number): SingleId[];
}
