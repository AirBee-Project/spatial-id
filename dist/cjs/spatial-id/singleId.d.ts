import { Coordinate } from "../geometry/coordinate.js";
import { Interval } from "../time/interval.js";
import type { FlexId } from "./flexId.js";
import { RangeId } from "./rangeId.js";
import type { SpatialId } from "./spatialId.js";
import { SpatialIdBase } from "./spatialIdBase.js";
import { ZoomLevel } from "./zoomLevel.js";
/** 1つのボクセルを表す時空間 ID。仕様の `{z}/{f}/{x}/{y}_{i}/{t}` に対応する。 */
export declare class SingleId extends SpatialIdBase {
    private readonly zoom;
    /** 高度方向のインデックス `{f}`。 */
    readonly f: number;
    /** X 方向のインデックス `{x}`。 */
    readonly x: number;
    /** Y 方向のインデックス `{y}`。 */
    readonly y: number;
    /** 時間間隔 `{i}`。時間を指定していなければ {@link Interval.WHOLE}。 */
    readonly i: Interval;
    /** 時間インデックス `{t}`。 */
    readonly t: number;
    private constructor();
    /** ズームレベル `{z}`。 */
    get z(): number;
    /**
     * 指定された値から {@link SingleId} を作成する。
     * `z`, `f`, `x`, `y` が各ズームレベルにおける範囲内にあるかを検証する。
     * 時間は指定しておらず、全時間（{@link Interval.WHOLE}）となる。
     *
     * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
     * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
     * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
     */
    static create(z: number, f: number, x: number, y: number): SingleId;
    /**
     * 文字列表現から {@link SingleId} を復元する。
     *
     * 形式は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
     *
     * @throws {@link SpatialIdError} `ParseSpatialIdFormat` 書式が不正なとき
     * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
     * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
     * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
     * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
     * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
     */
    static parse(text: string): SingleId;
    /**
     * 検証を行わずに {@link SingleId} を作成する。
     * 高速に作成できるが、**不正な値を渡した場合の挙動は未定義**になる。
     */
    static createUnchecked(z: number, f: number, x: number, y: number): SingleId;
    /**
     * 時間を含め、検証を行わずに {@link SingleId} を作成する。
     * **不正な値を渡した場合の挙動は未定義**になる。
     *
     * @internal
     */
    static createUncheckedWithTime(zoom: ZoomLevel, f: number, x: number, y: number, i: Interval, t: number): SingleId;
    /** {@link SingleId} を {@link RangeId} へ変換する。 */
    toRangeId(): RangeId;
    /** {@link SingleId} 自身を返す。 */
    toSingleId(): SingleId;
    /**
     * 時間が 1 つの `TimeSegment` に収まる場合に {@link FlexId} へ変換する。
     * 複数の {@link FlexId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
     */
    toFlexId(): FlexId;
    /** すべての値が等しい {@link SingleId} かを判定する。 */
    equals(other: SpatialId): boolean;
    /**
     * この {@link SingleId} を文字列形式で出力する。
     * 全時間の場合は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
     */
    toString(): string;
    /** {@link SingleId} を {@link FlexId} へ変換する。 */
    flexIds(): Generator<FlexId>;
    /** この {@link SingleId} 自身のみを1つ返す。 */
    singleIds(): Generator<SingleId>;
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
     * 時間を設定する。`i` は {@link Interval} または秒数のどちらでも渡せる。
     *
     * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
     * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
     */
    timeWith(i: Interval | number, t: number): SingleId;
    /** 時間の指定を外し、全時間に戻す。 */
    timeCleared(): SingleId;
    /**
     * この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。
     */
    secondsRange(): readonly [number, number];
}
