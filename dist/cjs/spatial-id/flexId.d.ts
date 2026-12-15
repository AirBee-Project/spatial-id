import type { Coordinate } from "../geometry/coordinate.js";
import { RangeId } from "./rangeId.js";
import type { SingleId } from "./singleId.js";
import type { SpatialId } from "./spatialId.js";
import { SpatialIdBase } from "./spatialIdBase.js";
import { TZoomLevel, ZoomLevel } from "./zoomLevel.js";
/** 軸ごとに異なるズームレベルを持つ拡張時空間 ID。 */
export declare class FlexId extends SpatialIdBase {
    /**
     * 高度方向のインデックスの最大値側で、全空間の上半分（`f = 0`）を覆う {@link FlexId}。
     * 全時間を指す。
     */
    static readonly UPPER_MAX: FlexId;
    /** 全空間の下半分（`f = -1`）を覆う {@link FlexId}。全時間を指す。 */
    static readonly LOWER_MAX: FlexId;
    private readonly fZoom;
    /** 高度方向のインデックス。 */
    readonly fIndex: number;
    private readonly xZoom;
    /** X 方向のインデックス。 */
    readonly xIndex: number;
    private readonly yZoom;
    /** Y 方向のインデックス。 */
    readonly yIndex: number;
    private readonly tZoom;
    /** 時間軸のインデックス。 */
    readonly tIndex: number;
    private constructor();
    /** 高度方向のズームレベル。 */
    get fZoomlevel(): number;
    /** X 方向のズームレベル。 */
    get xZoomlevel(): number;
    /** Y 方向のズームレベル。 */
    get yZoomlevel(): number;
    /** 時間軸のズームレベル（0 以上 {@link TZoomLevel.MAX} 以下）。 */
    get tZoomlevel(): number;
    /**
     * 空間3軸（F/X/Y）からそれぞれ独立したズームレベルで {@link FlexId} を作成する。
     * 各インデックスが対応するズームレベルの範囲内にあるかを検証する。
     * 時間軸は全時間（ズーム0、インデックス0）から始まる。
     *
     * @throws {@link SpatialIdError} `ZOutOfRange` いずれかのズームレベルが範囲外のとき
     * @throws {@link SpatialIdError} `FOutOfRange` `fIndex` が範囲外のとき
     * @throws {@link SpatialIdError} `XOutOfRange` `xIndex` が範囲外のとき
     * @throws {@link SpatialIdError} `YOutOfRange` `yIndex` が範囲外のとき
     */
    static create(fZoomLevel: number, fIndex: number, xZoomLevel: number, xIndex: number, yZoomLevel: number, yIndex: number): FlexId;
    /**
     * 文字列表現から {@link FlexId} を復元する。
     *
     * 形式は `"{fz}/{fi}|{xz}/{xi}|{yz}/{yi}"`。時間を持つ場合は 4 軸目 `"|{tz}/{ti}"` が続く。
     *
     * @throws {@link SpatialIdError} `ParseSpatialIdFormat` 書式が不正なとき
     * @throws {@link SpatialIdError} `ZOutOfRange` いずれかのズームレベルが範囲外のとき
     * @throws {@link SpatialIdError} `FOutOfRange` `fIndex` が範囲外のとき
     * @throws {@link SpatialIdError} `XOutOfRange` `xIndex` が範囲外のとき
     * @throws {@link SpatialIdError} `YOutOfRange` `yIndex` が範囲外のとき
     * @throws {@link SpatialIdError} `TOutOfRange` `tIndex` が範囲外のとき
     */
    static parse(text: string): FlexId;
    /**
     * 検証を行わずに {@link FlexId} を作成する。
     * 高速に作成できるが、**不正な値を渡した場合の挙動は未定義**になる。
     */
    static createUnchecked(fZoomLevel: number, fIndex: number, xZoomLevel: number, xIndex: number, yZoomLevel: number, yIndex: number): FlexId;
    /**
     * 時間を含め、検証を行わずに {@link FlexId} を作成する。
     * **不正な値を渡した場合の挙動は未定義**になる。
     *
     * @internal
     */
    static createUncheckedWithTime(fZoom: ZoomLevel, fIndex: number, xZoom: ZoomLevel, xIndex: number, yZoom: ZoomLevel, yIndex: number, tZoom: TZoomLevel, tIndex: number): FlexId;
    /**
     * {@link FlexId} を {@link RangeId} へ変換する。
     */
    toRangeId(): RangeId;
    /**
     * 空間 3 軸のズームレベルがすべて一致する場合に {@link SingleId} へ変換する。
     * 複数の {@link SingleId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
     */
    toSingleId(): SingleId;
    /** {@link FlexId} 自身を返す。 */
    toFlexId(): FlexId;
    /** すべての値が等しい {@link FlexId} かを判定する。 */
    equals(other: SpatialId): boolean;
    /**
     * {@link FlexId} を文字列形式で出力する。
     */
    toString(): string;
    /** {@link FlexId} を複数の {@link SingleId} へ展開する。 */
    singleIds(): Generator<SingleId>;
    /** 自身だけを1つ返す。 */
    flexIds(): Generator<FlexId>;
    /** 時間を含まない、空間3次元（F/X/Y）の中心を {@link Coordinate} で返す。 */
    spatialCenter(): Coordinate;
    /**
     * 時間を含まない、空間3次元の直方体を構成する8頂点の座標を返す。
     *
     * 高度（低い方から）、緯度（`y` の小さい方から）、経度（西から）の順に並ぶ。
     */
    spatialVertices(): readonly [
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate,
        Coordinate
    ];
    /**
     * 時間軸の Segment を設定する。引数は空間と同じくズームレベルとインデックス値である。
     *
     * {@link SingleId} と {@link RangeId} の `timeWith(i, t)` は「秒数の間隔」と「インデックス」を取るので、
     * 同じ値を渡しても意味が異なる。1 Segment の幅は `2^(35 - tZoomLevel)` 秒である。
     *
     * @throws {@link SpatialIdError} `ZOutOfRange` 時間軸のズームレベルが範囲外のとき
     * @throws {@link SpatialIdError} `TOutOfRange` `tIndex` が範囲外のとき
     */
    timeWithSegment(tZoomLevel: TZoomLevel | number, tIndex: number): FlexId;
    /** 時間の指定を外し、全時間に戻す。 */
    timeCleared(): FlexId;
    /**
     * この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。
     */
    secondsRange(): readonly [number, number];
}
