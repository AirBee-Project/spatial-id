import { Coordinate } from "./coordinate.js";
import type { FractionalId } from "./fractionalId.js";
import { Point } from "./point.js";
import { Vec3 } from "./vec3.js";
/**
 * 地心直交座標（ECEF、メートル）。
 *
 * @category Point
 */
export declare class Ecef extends Point {
    /** X 座標（m）。 */
    readonly x: number;
    /** Y 座標（m）。 */
    readonly y: number;
    /** Z 座標（m）。 */
    readonly z: number;
    private constructor();
    /**
     * 指定された値から {@link Ecef} を作成する。
     * 緯度・経度・高度が {@link Coordinate} の範囲に収まる点だけを受け付ける。
     *
     * @throws {@link GeometryError} `LatitudeOutOfRange` `LongitudeOutOfRange` `AltitudeOutOfRange` 範囲外のとき
     */
    static create(x: number, y: number, z: number): Ecef;
    /** 範囲チェックを行わずに {@link Ecef} を作成する。 */
    static createUnchecked(x: number, y: number, z: number): Ecef;
    /** `x` だけを差し替えた {@link Ecef} を返す。 */
    withX(x: number): Ecef;
    /** `y` だけを差し替えた {@link Ecef} を返す。 */
    withY(y: number): Ecef;
    /** `z` だけを差し替えた {@link Ecef} を返す。 */
    withZ(z: number): Ecef;
    /** 2 点間のユークリッド距離（m）。 */
    distance(other: Ecef): number;
    /** 原点からの距離の 2 乗。 */
    normSquared(): number;
    /** 緯度・経度・高度の {@link Coordinate} に変換する。 */
    toCoordinate(): Coordinate;
    toEcef(): Ecef;
    fractionalId(z: number): FractionalId;
    /** `"{x}, {y}, {z}"` の形式で出力する。 */
    toString(): string;
    /** @internal */
    toVec3(): Vec3;
    /** @internal */
    component(index: 0 | 1 | 2): number;
}
/**
 * ECEF から測地座標 `[緯度（度）, 経度（度）, 高度（m）]` を求める（Bowring の初期値による反復）。
 * 範囲の境界をわずかに超えた値は、許容誤差の内側なら境界に丸める。
 *
 * @internal
 */
export declare function ecefToGeodetic(x: number, y: number, z: number): [number, number, number];
/**
 * 測地座標から ECEF を求める。
 *
 * @internal
 */
export declare function geodeticToEcef(latitude: number, longitude: number, altitude: number): Ecef;
