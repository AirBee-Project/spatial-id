import { Coordinate } from "./coordinate.js";
/** Wasm の geometry 関数を呼び出し、構造化されたエラーを {@link GeometryError} / {@link SpatialIdError} へ復元する。 */
export declare function callGeometryWasm<T>(fn: () => T): T;
export declare function encodeCoords(coords: readonly Coordinate[]): Float64Array;
export declare function decodeCoords(values: Float64Array): Coordinate[];
export declare function encodeRings(rings: readonly (readonly Coordinate[])[]): [Float64Array, Uint32Array];
