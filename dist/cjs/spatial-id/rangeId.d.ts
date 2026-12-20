import { Coordinate } from "../geometry/coordinate.js";
import { Interval } from "../time/interval.js";
import { FlexId } from "./flexId.js";
import { SingleId } from "./singleId.js";
import type { SpatialId } from "./spatialId.js";
import { SpatialIdBase } from "./spatialIdBase.js";
import { ZoomLevel } from "./zoomLevel.js";
/** 各軸を `[min, max]` の範囲で指定した時空間 ID。 */
export declare class RangeId extends SpatialIdBase {
    /** 全時空間を覆う {@link RangeId}。 */
    static readonly WHOLE: RangeId;
    private readonly zoom;
    /** 高度方向のインデックスの範囲 `[min, max]`。 */
    readonly f: readonly [number, number];
    /** X 方向のインデックスの範囲 `[min, max]`。経度の周期境界をまたぐときは `x[0] > x[1]` になる。 */
    readonly x: readonly [number, number];
    /** Y 方向のインデックスの範囲 `[min, max]`。 */
    readonly y: readonly [number, number];
    /** 時間間隔 `{i}`。時間を指定していなければ {@link Interval.WHOLE}。 */
    readonly i: Interval;
    /** 時間インデックスの範囲 `[min, max]`。 */
    readonly t: readonly [number, number];
    private constructor();
    /** ズームレベル `{z}`。 */
    get z(): number;
    /**
     * 指定された値から {@link RangeId} を作成する。
     * `f`, `x`, `y` は `[min, max]` のペア、または両端が等しい単一の値で指定できる。
     * `f`, `y` は自動的に昇順へ並び替えられる。`x` は周期境界を持つため並び替えない。
     * 各値が対応するズームレベルの範囲内にあるかを検証する。
     * 時間は指定しておらず、全時間（{@link Interval.WHOLE}）となる。
     *
     * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
     * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
     * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
     */
    static create(z: number, f: number | readonly [number, number], x: number | readonly [number, number], y: number | readonly [number, number]): RangeId;
    /**
     * 文字列表現から {@link RangeId} を復元する。
     *
     * 形式は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
     * 単一値表記（例: `4/-3/8:9/5:10`）および範囲表記（例: `4/-3:6/8:9/5:10`）の両方を受け付ける。
     *
     * @throws {@link SpatialIdError} `ParseSpatialIdFormat` 書式が不正なとき
     * @throws {@link SpatialIdError} `ZOutOfRange` `z` が範囲外のとき
     * @throws {@link SpatialIdError} `FOutOfRange` `f` が範囲外のとき
     * @throws {@link SpatialIdError} `XOutOfRange` `x` が範囲外のとき
     * @throws {@link SpatialIdError} `YOutOfRange` `y` が範囲外のとき
     * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
     * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
     */
    static parse(text: string): RangeId;
    /**
     * 検証を行わずに {@link RangeId} を作成する。
     * 高速に作成できるが、**不正な値を渡した場合の挙動は未定義**になる。
     */
    static createUnchecked(z: number, f: number | readonly [number, number], x: number | readonly [number, number], y: number | readonly [number, number]): RangeId;
    /**
     * 時間を含め、検証を行わずに {@link RangeId} を作成する。
     * **不正な値を渡した場合の挙動は未定義**になる。
     *
     * @internal
     */
    static createUncheckedWithTime(zoom: ZoomLevel, f: readonly [number, number], x: readonly [number, number], y: readonly [number, number], i: Interval, t: readonly [number, number]): RangeId;
    /** {@link RangeId} 自身を返す。 */
    toRangeId(): RangeId;
    /**
     * `f`・`x`・`y`・`t` の各範囲がすべて幅 1 の場合に {@link SingleId} へ変換する。
     * 複数の {@link SingleId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
     */
    toSingleId(): SingleId;
    /**
     * 空間 3 軸が単一の 2 分岐ブロック、時間軸が 1 つの `TimeSegment` に収まる場合に {@link FlexId} へ変換する。
     * 複数の {@link FlexId} への分解が必要な場合は {@link SpatialIdError}（`kind: "NotSingle"`）を投げる。
     */
    toFlexId(): FlexId;
    /** すべての値が等しい {@link RangeId} かを判定する。 */
    equals(other: SpatialId): boolean;
    /**
     * この {@link RangeId} を文字列形式で出力する。
     * 形式は `"{z}/{f}/{x}/{y}"`、時間を持つ場合は `"{z}/{f}/{x}/{y}_{i}/{t}"`。
     * 各軸は両端が等しい場合は単一値に自動圧縮される（例: `4/-3/8:9/5:10`）。
     */
    toString(): string;
    /** `x` の周期境界（`x[0] > x[1]` の折り返し）を考慮して、Xインデックスを列挙する。 */
    private xIndices;
    /** {@link RangeId} を複数の {@link SingleId} へ展開する。 */
    singleIds(): Generator<SingleId>;
    /** {@link RangeId} を複数の {@link FlexId} へ展開する。 */
    flexIds(): Generator<FlexId>;
    /** 時間を含まない、空間3次元（F/X/Y）の中心を {@link Coordinate} で返す。 */
    spatialCenter(): Coordinate;
    /**
     * 時間を含まない、空間3次元の直方体を構成する8頂点の座標を返す。
     *
     * 高度（低い方から）、緯度（`y` の小さい方から）、経度（`x[0]` 側から）の順に並ぶ。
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
     * `t` は `[min, max]` のペア、または両端が等しい単一の値で指定できる。
     *
     * @throws {@link SpatialIdError} `TIntervalError` `i` が不正なとき
     * @throws {@link SpatialIdError} `TOutOfRange` `t` が範囲外のとき
     */
    timeWith(i: Interval | number, t: number | readonly [number, number]): RangeId;
    /** 時間の指定を外し、全時間に戻す。 */
    timeCleared(): RangeId;
    /**
     * この ID が占める絶対秒区間 `[start, end)`（Unix 時刻）を返す。
     */
    secondsRange(): readonly [number, number];
    /**
     * 空間をズームレベル `targetZ` の子の範囲に広げる。時間はそのまま残す。
     *
     * @throws {@link SpatialIdError} `ZoomLevelTransitionOutOfRange` `targetZ` が今のズームレベルより浅いとき
     * @throws {@link SpatialIdError} `ZOutOfRange` `targetZ` が範囲外のとき
     */
    spatialChildrenAtZoom(targetZ: number): RangeId;
    private static intoRange;
    /** 両端が等しい場合は単一値（`val`）、異なる場合は `min:max` を返す。 */
    private static formatDimension;
    /** `"start:end"` または単一値の文字列を `[number, number]` へ変換する。不正な形式の場合は null を返す。 */
    private static parseDimension;
    /** 非負の区間 `[l, r]`（ズーム `startZoom`）を、重ならない最小個数の2の冪区間へ分解する。 */
    private static decompose;
    /**
     * F インデックス範囲 `[min, max]`（ズーム `z`）を、2の冪区間へ分解する。
     * F は符号付きだが {@link RangeId.decompose} は非負整数の区間しか扱えないため、`2^z` を足して非負化してから
     * 分解し、各区間を分解後のズームに応じたオフセットで符号付きへ戻す。
     */
    private static decomposeF;
}
