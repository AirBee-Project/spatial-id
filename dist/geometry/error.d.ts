/**
 * {@link GeometryError} の種類と、失敗した値。`kind` で判別する。
 *
 * @inline
 * @hidden
 */
export type GeometryErrorInfo = {
    /** 緯度が有効範囲外。 */
    kind: "LatitudeOutOfRange";
    /** 指定された緯度。 */
    latitude: number;
} | {
    /** 経度が有効範囲外。 */
    kind: "LongitudeOutOfRange";
    /** 指定された経度。 */
    longitude: number;
} | {
    /** 高度が有効範囲外。 */
    kind: "AltitudeOutOfRange";
    /** 指定された高度。 */
    altitude: number;
} | {
    /** Solid が閉じていない（奇数回しか現れない辺がある）。 */
    kind: "SolidNotWatertight";
    /** 奇数回しか現れなかった辺の数。 */
    openEdgeCount: number;
} | {
    /** 半径が負または `NaN`。 */
    kind: "RadiusNegative";
    /** 指定された半径。 */
    radius: number;
} | {
    /** 許容誤差が負または有限でない。 */
    kind: "EpsilonOutOfRange";
    /** 指定された許容誤差。 */
    epsilon: number;
} | {
    /** `f` が、ズームレベルに対して有効範囲外。 */
    kind: "FractionalFOutOfRange";
    /** ズームレベル。 */
    z: number;
    /** 指定された `f`。 */
    f: number;
} | {
    /** `x` が、ズームレベルに対して有効範囲外。 */
    kind: "FractionalXOutOfRange";
    /** ズームレベル。 */
    z: number;
    /** 指定された `x`。 */
    x: number;
} | {
    /** `y` が、ズームレベルに対して有効範囲外。 */
    kind: "FractionalYOutOfRange";
    /** ズームレベル。 */
    z: number;
    /** 指定された `y`。 */
    y: number;
} | {
    /** Polygon の頂点が 3 未満。 */
    kind: "PolygonTooFewVertices";
    /** 正規化後の頂点数。 */
    count: number;
} | {
    /** Polygon の面積が 0（共線など）。 */
    kind: "PolygonZeroArea";
} | {
    /** Polygon のリングが自己交差している。 */
    kind: "PolygonSelfIntersecting";
} | {
    /** Tube の中心線を構成する点が 1 つもない。 */
    kind: "TubeTooFewPoints";
    /** 指定された点数。 */
    count: number;
};
/** 座標や図形の検証で発生するエラー。 */
export declare class GeometryError extends Error {
    /** エラーの種類と、失敗した値。 */
    readonly info: GeometryErrorInfo;
    constructor(info: GeometryErrorInfo);
    private static formatMessage;
}
