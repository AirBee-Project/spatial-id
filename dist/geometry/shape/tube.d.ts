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
     * 半径は `0` も受け付ける。半径が `0` またはほぼ `0` の場合は、中心線の折れ線として扱われる。
     *
     * @throws {@link GeometryError} `TubeTooFewPoints` `points` が空のとき
     * @throws {@link GeometryError} `RadiusNegative` `radiusM` が負または `NaN` のとき
     */
    static create(points: readonly Coordinate[], radiusM: number): Tube;
    /**
     * 管が覆う {@link SingleId} を返す。内部も含む。
     * 頂点ごとの球と、隣り合う頂点を結ぶ円柱の結果を合わせる。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    coverSingleIds(z: number): SingleId[];
}
