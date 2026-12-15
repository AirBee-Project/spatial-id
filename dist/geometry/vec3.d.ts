/**
 * 3 次元ベクトル。ECEF の `(x, y, z)` と空間 ID の `(f, x, y)` の両方に使う内部用の型。
 *
 * @internal
 */
export declare class Vec3 {
    readonly a: number;
    readonly b: number;
    readonly c: number;
    constructor(a: number, b: number, c: number);
    add(o: Vec3): Vec3;
    sub(o: Vec3): Vec3;
    scale(s: number): Vec3;
    dot(o: Vec3): number;
    cross(o: Vec3): Vec3;
    normSquared(): number;
    norm(): number;
    /** 同じ向きの単位ベクトルを返す。ゼロベクトルなら `null`。 */
    normalize(): Vec3 | null;
    /** このベクトルに垂直な平面の直交基底を返す。始点は原点。 */
    createOrthonormalBasis(): [Vec3, Vec3];
}
