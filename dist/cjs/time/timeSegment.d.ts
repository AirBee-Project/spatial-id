import type { TZoomLevel } from "../spatial-id/zoomLevel.js";
/**
 * 時間軸の2分木で、2の冪秒の幅を持つ1ノード。{@link FlexId} の時間軸に対応する。
 *
 * @internal
 */
export declare class TimeSegment {
    /** ズームレベル（木の深さ）。 */
    readonly zoom: TZoomLevel;
    /** このズームレベルにおけるインデックス。 */
    readonly index: number;
    private constructor();
    /** 検証済みの値から {@link TimeSegment} を作る。 */
    static of(zoom: TZoomLevel, index: number): TimeSegment;
}
