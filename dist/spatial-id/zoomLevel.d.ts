/** 空間のズームレベル（`0` 以上 {@link ZoomLevel.MAX} 以下）。 */
export declare class ZoomLevel {
    /** 有効な空間ズームレベルの最小値。 */
    static readonly MIN = 0;
    /** 有効な空間ズームレベルの最大値。 */
    static readonly MAX = 30;
    private static readonly ALL;
    /** ズームレベルの値。 */
    readonly value: number;
    private constructor();
    /**
     * `z` から {@link ZoomLevel} を得る。
     * `z` は `0` 以上 {@link ZoomLevel.MAX} 以下の整数でなければならない。
     *
     * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    static create(z: number): ZoomLevel;
    /**
     * 検証を行わずに {@link ZoomLevel} を得る。
     * **範囲外の `z` を渡した場合の挙動は未定義**になる。
     *
     * @internal
     */
    static createUnchecked(z: number): ZoomLevel;
    /** このズームレベルにおける X / Y インデックスの最大値（`2^z - 1`）。 */
    xyMax(): number;
    /** このズームレベルにおける F インデックスの最小値（`-2^z`）。 */
    fMin(): number;
    /** このズームレベルにおける F インデックスの最大値（`2^z - 1`）。 */
    fMax(): number;
    /**
     * `f` がこのズームレベルの F 範囲に収まるかを検証する。
     *
     * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
     * @internal
     */
    checkF(f: number): void;
    /**
     * `x` がこのズームレベルの X 範囲に収まるかを検証する。
     *
     * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
     * @internal
     */
    checkX(x: number): void;
    /**
     * `y` がこのズームレベルの Y 範囲に収まるかを検証する。
     *
     * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
     * @internal
     */
    checkY(y: number): void;
}
/** 時間軸のズームレベル（`0` 以上 {@link TZoomLevel.MAX} 以下）。{@link spatial-id!FlexId} でのみ使う。 */
export declare class TZoomLevel {
    /** 時間軸のズームレベルの最小値。 */
    static readonly MIN = 0;
    /** 時間軸のズームレベルの最大値。 */
    static readonly MAX = 35;
    private static readonly ALL;
    /** ズームレベルの値。 */
    readonly value: number;
    private constructor();
    /**
     * `z` から {@link TZoomLevel} を得る。
     * `z` は `0` 以上 {@link TZoomLevel.MAX} 以下の整数でなければならない。
     *
     * @throws {@link spatial-id!SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     */
    static create(z: number): TZoomLevel;
    /**
     * 検証を行わずに {@link TZoomLevel} を得る。
     * **範囲外の `z` を渡した場合の挙動は未定義**になる。
     *
     * @internal
     */
    static createUnchecked(z: number): TZoomLevel;
    /** このズームレベルにおける1Segmentの秒数（`2^(MAX - z)`）。 */
    segmentSeconds(): number;
    /**
     * `index` がこのズームレベルの範囲に収まるかを検証する。
     *
     * @throws {@link spatial-id!SpatialIdError} `TOutOfRange` `index` が範囲外のとき
     * @internal
     */
    checkIndex(index: number): void;
}
