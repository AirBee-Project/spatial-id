/** WGS-84 楕円体の長半径（赤道半径）[m]。 */
export declare const WGS84_A = 6378137;
/** WGS-84 楕円体の逆扁平率（1 / f）。 */
export declare const WGS84_INV_F = 298.257223563;
/** WGS-84 楕円体の扁平率 `f`。 */
export declare const WGS84_F: number;
/** WGS-84 楕円体の短半径（極半径）[m]。 */
export declare const WGS84_B: number;
/** WGS-84 楕円体の第一離心率の二乗（e²）。 */
export declare const WGS84_E2: number;
/** 緯度の絶対値の上限（度）。Web メルカトルの範囲に合わせている。 */
export declare const LAT_ABS_MAX = 85.0511;
/** 経度の絶対値の上限（度）。 */
export declare const LON_ABS_MAX = 180;
/** 高度の絶対値の上限（m）。ズームレベル 25 でちょうど 1m 刻みになる値。 */
export declare const ALT_ABS_MAX: number;
/** 度からラジアンへの変換係数。Rust の `to_radians()` と同じ式にそろえる。 */
export declare const DEG_TO_RAD: number;
/** ラジアンから度への変換係数。Rust の `to_degrees()` と同じ式にそろえる。 */
export declare const RAD_TO_DEG: number;
