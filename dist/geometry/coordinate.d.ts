import { type Ecef } from "./ecef.js";
import { FractionalId } from "./fractionalId.js";
import { Point } from "./point.js";
import type { Vec3 } from "./vec3.js";
/**
 * 緯度・経度・高度で表す座標。
 *
 * @category Point
 */
export declare class Coordinate extends Point {
    /** 緯度（度）。 */
    readonly latitude: number;
    /** 経度（度）。 */
    readonly longitude: number;
    /** 高度。 */
    readonly altitude: number;
    private constructor();
    /**
     * 指定された値から {@link Coordinate} を作成する。
     *
     * @throws {@link GeometryError} `LatitudeOutOfRange` `latitude` が範囲外のとき
     * @throws {@link GeometryError} `LongitudeOutOfRange` `longitude` が範囲外のとき
     * @throws {@link GeometryError} `AltitudeOutOfRange` `altitude` が範囲外のとき
     */
    static create(latitude: number, longitude: number, altitude: number): Coordinate;
    /**
     * 範囲チェックを行わずに {@link Coordinate} を作成する。
     */
    static createUnchecked(latitude: number, longitude: number, altitude: number): Coordinate;
    /**
     * `latitude` だけを差し替えた {@link Coordinate} を返す。
     *
     * @throws {@link GeometryError} `LatitudeOutOfRange` `latitude` が範囲外のとき
     */
    withLatitude(latitude: number): Coordinate;
    /**
     * `longitude` だけを差し替えた {@link Coordinate} を返す。
     *
     * @throws {@link GeometryError} `LongitudeOutOfRange` `longitude` が範囲外のとき
     */
    withLongitude(longitude: number): Coordinate;
    /**
     * `altitude` だけを差し替えた {@link Coordinate} を返す。
     *
     * @throws {@link GeometryError} `AltitudeOutOfRange` `altitude` が範囲外のとき
     */
    withAltitude(altitude: number): Coordinate;
    /** 2 点間のユークリッド距離（m）。ECEF に変換して求める。 */
    distance(other: Coordinate): number;
    /** すべての値が等しいかを判定する。 */
    equals(other: Coordinate): boolean;
    /**
     * 座標群の重心を返す。空なら `(0, 0, 0)`。
     *
     * 経度は単純平均を基本とするが、日付変更線をまたぐ場合は 0〜360 度に直して平均する。
     */
    static centroid(coordinates: Iterable<Coordinate>): Coordinate;
    toEcef(): Ecef;
    /** @internal */
    toVec3(): Vec3;
    /**
     * この座標を、ズームレベル `z` の（小数を含む）インデックスで表した {@link FractionalId} にする。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    fractionalId(z: number): FractionalId;
    /**
     * ズームレベル `z` の `[f, x, y]` を、範囲を検証せずに小数のまま求める。
     *
     * @internal
     */
    toIndex(z: number): [number, number, number];
    /**
     * `"{latitude}, {longitude}, {altitude}"` の形式で出力する。
     * 順序は {@link Coordinate.create} の引数と同じ。
     */
    toString(): string;
    /**
     * ズームレベル `z` の（小数を含む）インデックス `f`, `x`, `y` が指す点の座標を返す。
     * セグメントの端なら整数、中心なら `+0.5` した値を渡す。
     *
     * @internal
     */
    static fromIndex(z: number, f: number, x: number, y: number): Coordinate;
    /**
     * ECEF のベクトルから座標を求める。範囲外なら投げる。
     *
     * @throws {@link GeometryError} 緯度・経度・高度のいずれかが範囲外のとき
     * @internal
     */
    static fromVec3(v: Vec3): Coordinate;
    private static checkLatitude;
    private static checkLongitude;
    private static checkAltitude;
}
