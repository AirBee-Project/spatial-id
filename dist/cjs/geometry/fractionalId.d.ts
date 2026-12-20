import { SingleId } from "../spatial-id/singleId.js";
import { Coordinate } from "./coordinate.js";
import type { Ecef } from "./ecef.js";
import { Point } from "./point.js";
/**
 * 小数のインデックスを持つ空間 ID。切り捨てる前の位置を保ったまま扱える。
 *
 * {@link Point.singleId} は、この値を {@link FractionalId.roundToSingleId} で丸めたもの。
 *
 * @category Point
 */
export declare class FractionalId extends Point {
    private readonly zoom;
    /** 高度方向のインデックス（小数）。 */
    readonly f: number;
    /** 経度方向のインデックス（小数）。 */
    readonly x: number;
    /** 緯度方向のインデックス（小数）。 */
    readonly y: number;
    private constructor();
    /** ズームレベル。 */
    get z(): number;
    /**
     * 指定された値から {@link FractionalId} を作成する。
     *
     * 連続値なので、上端（高度 `2^25`、経度 `180°`、緯度の南端）に当たる `2^z` までを有効とする。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @throws {@link GeometryError} `FractionalFOutOfRange` `FractionalXOutOfRange` `FractionalYOutOfRange` 範囲外のとき
     */
    static create(z: number, f: number, x: number, y: number): FractionalId;
    /**
     * 範囲チェックを行わずに {@link FractionalId} を作成する。
     * **範囲外の値を渡した場合の挙動は未定義**になる。
     *
     * @internal
     */
    static createUnchecked(z: number, f: number, x: number, y: number): FractionalId;
    /** `f` だけを差し替えた {@link FractionalId} を返す。範囲は {@link FractionalId.create} と同じ。 */
    withF(f: number): FractionalId;
    /** `x` だけを差し替えた {@link FractionalId} を返す。範囲は {@link FractionalId.create} と同じ。 */
    withX(x: number): FractionalId;
    /** `y` だけを差し替えた {@link FractionalId} を返す。範囲は {@link FractionalId.create} と同じ。 */
    withY(y: number): FractionalId;
    /** 各インデックスを切り捨てて {@link SingleId} にする。上端ちょうどの値は最後のインデックスに丸める。 */
    roundToSingleId(): SingleId;
    /**
     * ズームレベルを `z` に変えた {@link FractionalId} を返す。位置は変わらない。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    intoAnotherZoomlevel(z: number): FractionalId;
    /** この位置の {@link Coordinate} に変換する。 */
    toCoordinate(): Coordinate;
    toEcef(): Ecef;
    fractionalId(z: number): FractionalId;
    /** `"{z}/{f}/{x}/{y}"` の形式で出力する。 */
    toString(): string;
}
