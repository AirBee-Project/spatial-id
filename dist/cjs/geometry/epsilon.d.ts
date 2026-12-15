/**
 * 同一点判定や閉合性検証に使う、許容誤差（メートル）。
 *
 * 浮動小数点演算の誤差を吸収するために使う。
 */
export declare class Epsilon {
    /**
     * 既定の許容誤差（1 µm）。
     *
     * 地球規模の ECEF 座標（約 6.4e6 m）では f64 の分解能が約 1e-9 m のため、
     * それより十分大きく、空間 ID の最大ズームレベルの大きさより十分小さい値にしている。
     */
    static readonly DEFAULT: Epsilon;
    /** 許容誤差ゼロ。 */
    static readonly ZERO: Epsilon;
    private readonly meters;
    private constructor();
    /**
     * メートル単位の値から {@link Epsilon} を作成する。`0` は許容される。
     *
     * @throws {@link GeometryError} `EpsilonOutOfRange` 負数、`NaN`、無限大のとき
     */
    static fromMeters(meters: number): Epsilon;
    /** メートル単位の値を返す。 */
    asMeters(): number;
    /** `"{meters} m"` の形式で出力する。 */
    toString(): string;
}
