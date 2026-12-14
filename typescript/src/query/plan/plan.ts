import {
  type DiskValueOf,
  type DiskValueType,
  SpatialIdMap as HttpSpatialIdMap,
} from "../../collection/http/spatialIdMap.js";
import type {
  SpatialIdMap,
  SpatialIdValue,
} from "../../collection/mem/spatialIdMap.js";
import { wasm } from "../../collection/raw.js";
import {
  type FalloffOptions,
  type FalloffPattern,
  type MergePolicy,
  type PolicyFor,
  Query,
  type ReadAsync,
  type ReadSync,
} from "../query.js";
import { QueryPlanError } from "./error.js";

/**
 * JSON での値の型。列挙型はバリアントの名前の配列で書く。
 *
 * @inline
 */
type PlanValueType = string | readonly string[];

/**
 * JSON での値。`undefined` は `null` で書く。
 *
 * @inline
 */
type PlanValue = null | boolean | number | string;

/**
 * {@link QueryPlan} の演算の木を JSON で表した形。`op` で演算を見分ける。
 *
 * 各演算のパラメーターは {@link Query} の同名のメソッドの引数と同じ。
 * `input` は名前と値の型だけを持つ入力で、評価するときに {@link QueryPlan.bind} で入力源を結びつける。
 */
export type QueryPlanNode =
  | {
      /** 入力。 */
      op: "input";
      /** 入力の名前。 */
      name: string;
      /** 入力の値の型。 */
      valueType?: PlanValueType | undefined;
    }
  | {
      /** 平行移動。 */
      op: "shiftF" | "shiftX" | "shiftY";
      /** ズームレベル。 */
      z: number;
      /** 移す数。 */
      index: number;
      /** 演算の入力。 */
      input: QueryPlanNode;
    }
  | {
      /** ズームアウト。 */
      op: "zoomOutFxy";
      /** ズームアウト後のズームレベル。 */
      z: number;
      /** 重なる値をまとめる規則。 */
      policy: MergePolicy;
      /** 演算の入力。 */
      input: QueryPlanNode;
    }
  | {
      /** 押し出し。 */
      op: "extrudeF" | "extrudeX" | "extrudeY";
      /** ズームレベル。 */
      z: number;
      /** 範囲の始まり。 */
      start: number;
      /** 範囲の終わり。 */
      end: number;
      /** 重なる値をまとめる規則。 */
      policy: MergePolicy;
      /** 演算の入力。 */
      input: QueryPlanNode;
    }
  | {
      /** 減衰。 */
      op: "falloffF" | "falloffX" | "falloffY";
      /** ズームレベル。 */
      z: number;
      /** 広げる数。 */
      radius: number;
      /** 広げる向き。ないときは両側。 */
      direction?: "upper" | "lower" | undefined;
      /** 値の減らし方。ないときは `linear`。 */
      pattern?: FalloffPattern | undefined;
      /** 重なる値をまとめる規則。 */
      policy: MergePolicy;
      /** 演算の入力。 */
      input: QueryPlanNode;
    }
  | {
      /** 対応表による変換。 */
      op: "remapOr";
      /** 変換後の値の型。 */
      outputType?: PlanValueType | undefined;
      /** `[変換元, 変換先]` の組の並び。 */
      table: [PlanValue, PlanValue][];
      /** 表にない値の変換先。 */
      default: PlanValue;
      /** 演算の入力。 */
      input: QueryPlanNode;
    }
  | {
      /** 重ね合わせ。 */
      op: "merge";
      /** 重なる値をまとめる規則。 */
      policy: MergePolicy;
      /** 先にある側。 */
      lhs: QueryPlanNode;
      /** 後から来る側。 */
      rhs: QueryPlanNode;
    };

/**
 * {@link QueryPlan} を保存するときの JSON の形。`JSON.stringify` で書き出される。
 *
 * 形式を変えたときに古いデータを見分けるために、`version` に形式の版を持つ。
 */
export interface QueryPlanJson {
  /** 形式の版。 */
  version: 1;
  /** 演算の木。 */
  plan: QueryPlanNode;
}

/**
 * クエリの演算の木をそのまま表すデータ。
 *
 * {@link Query} と違って入力源を持たず、入力は名前と値の型だけで表す。
 * そのため {@link QueryPlan.node} で木を辿って表示したり、`JSON.stringify` で保存して {@link QueryPlan.fromJSON} で戻したりできる。
 * 評価するには {@link QueryPlan.bind} で入力源を結びつけて {@link Query} にする。
 *
 * 演算のメソッドは {@link Query} の同名のメソッドと同じ意味を持つ。
 * 型の検証は組み立てる途中では行わず、{@link QueryPlan.outputType}・{@link QueryPlan.fromJSON}・{@link QueryPlan.bind} で行う。
 * 検証に失敗すると {@link QueryPlanError} を投げる。
 *
 * ```ts
 * const plan = QueryPlan.input("obstacles", "uint32")
 *   .falloffX(20, 5, "max")
 *   .merge(QueryPlan.input("weather", "uint32"), "sum");
 * localStorage.setItem("risk", JSON.stringify(plan));
 *
 * const saved = QueryPlan.fromJSON(localStorage.getItem("risk")!, "uint32");
 * const risk = saved.bind({ obstacles, weather }).toMap();
 * ```
 *
 * 保存した木に手元のコレクションを足すときは、入力を足してから結びつける。
 *
 * ```ts
 * const withLocal = saved.merge(QueryPlan.input("local", "uint32"), "max");
 * withLocal.bind({ obstacles, weather, local });
 * ```
 *
 * @typeParam V 出力の値の型。
 */
export class QueryPlan<V extends SpatialIdValue = SpatialIdValue> {
  /** 演算の木。 */
  public readonly node: QueryPlanNode;
  // 型引数の V を構造に残し、値の型の違う QueryPlan を区別させる
  declare private readonly value: V;

  private constructor(node: QueryPlanNode) {
    this.node = node;
  }

  /** {@link Query} の組み立てからも呼ぶので、constructor の代わりに使う。 */
  private static of<V extends SpatialIdValue>(
    node: QueryPlanNode,
  ): QueryPlan<V> {
    return new QueryPlan<V>(node);
  }

  /** 名前が `name` で値の型が `valueType` の入力を作る。 */
  public static input<const T extends DiskValueType>(
    name: string,
    valueType: T,
  ): QueryPlan<DiskValueOf<T>> {
    return QueryPlan.of({
      op: "input",
      name,
      valueType: QueryPlan.encodeValueType(valueType),
    });
  }

  /**
   * `JSON.stringify` で書き出した JSON から {@link QueryPlan} を作る。`json` には文字列か、それを `JSON.parse` した値を渡す。
   *
   * 形式の版と木全体の型を検証し、出力の値を `valueType` の値として扱えることを確かめる。
   *
   * @throws {@link QueryPlanError} 形式の版が違うとき、木の形や型が正しくないとき、出力の値の型が `valueType` でないとき
   */
  public static fromJSON<const T extends DiskValueType>(
    json: string | QueryPlanJson,
    valueType: T,
  ): QueryPlan<DiskValueOf<T>> {
    const text = typeof json === "string" ? json : JSON.stringify(json);
    QueryPlan.call(() => wasm().Query.validatePlan(text));
    const plan = QueryPlan.of<DiskValueOf<T>>(
      (JSON.parse(text) as QueryPlanJson).plan,
    );
    if (!QueryPlan.fits(plan.outputType(), valueType)) {
      throw new QueryPlanError({
        kind: "TypeMismatch",
        detail: "output value type does not match valueType",
      });
    }
    return plan;
  }

  // Wasm は値の型の誤りだけを TypeError で投げ、それ以外の誤りは Error で投げる
  private static call<T>(f: () => T): T {
    try {
      return f();
    } catch (e) {
      const detail = e instanceof Error ? e.message : String(e);
      throw new QueryPlanError(
        e instanceof TypeError
          ? { kind: "TypeMismatch", detail }
          : { kind: "InvalidPlan", detail },
      );
    }
  }

  /**
   * 値の型が `actual` の値を、値の型が `expected` の値として扱えるか。
   *
   * 列挙型は名前で照合するので、名前の並びが違っても、`actual` の名前がすべて `expected` にあれば扱える。
   */
  private static fits(actual: DiskValueType, expected: DiskValueType): boolean {
    const a = QueryPlan.encodeValueType(actual);
    const e = QueryPlan.encodeValueType(expected);
    if (typeof a === "string" || typeof e === "string") return a === e;
    return a.every((name) => e.includes(name));
  }

  private static encodeValueType(valueType: DiskValueType): PlanValueType {
    if (typeof valueType === "string") return valueType;
    if (Array.isArray(valueType)) return [...valueType];
    return Object.values(valueType);
  }

  private static toJsonValue(value: SpatialIdValue): PlanValue {
    return value === undefined ? null : value;
  }

  /** `JSON.stringify` で、形式の版を付けて {@link QueryPlan.node} を書き出す。 */
  public toJSON(): QueryPlanJson {
    return { version: 1, plan: this.node };
  }

  /**
   * 入力の名前と値の型の対応を返す。
   *
   * @throws {@link QueryPlanError} 値の型のない入力や、同じ名前で型の違う入力があるとき
   */
  public inputs(): Map<string, DiskValueType> {
    return new Map(
      QueryPlan.call(() =>
        wasm().Query.inputsOf(JSON.stringify(this.node)),
      ) as [string, DiskValueType][],
    );
  }

  /**
   * 木全体の型を検証し、出力の値の型を返す。
   *
   * @throws {@link QueryPlanError} 演算と値の型が合わないとき、木の形が正しくないとき
   */
  public outputType(): DiskValueType {
    return QueryPlan.call(() =>
      wasm().Query.outputTypeOf(JSON.stringify(this.node)),
    ) as DiskValueType;
  }

  /** {@link Query.shiftF} と同じ。 */
  public shiftF(z: number, index: number): QueryPlan<V> {
    return QueryPlan.of({ op: "shiftF", z, index, input: this.node });
  }

  /** {@link Query.shiftX} と同じ。 */
  public shiftX(z: number, index: number): QueryPlan<V> {
    return QueryPlan.of({ op: "shiftX", z, index, input: this.node });
  }

  /** {@link Query.shiftY} と同じ。 */
  public shiftY(z: number, index: number): QueryPlan<V> {
    return QueryPlan.of({ op: "shiftY", z, index, input: this.node });
  }

  /** {@link Query.zoomOutFxy} と同じ。 */
  public zoomOutFxy(z: number, policy: PolicyFor<V>): QueryPlan<V> {
    return QueryPlan.of({ op: "zoomOutFxy", z, policy, input: this.node });
  }

  /** {@link Query.extrudeF} と同じ。 */
  public extrudeF(
    z: number,
    start: number,
    end: number,
    policy: PolicyFor<V>,
  ): QueryPlan<V> {
    return QueryPlan.of({
      op: "extrudeF",
      z,
      start,
      end,
      policy,
      input: this.node,
    });
  }

  /** {@link Query.extrudeX} と同じ。 */
  public extrudeX(
    z: number,
    start: number,
    end: number,
    policy: PolicyFor<V>,
  ): QueryPlan<V> {
    return QueryPlan.of({
      op: "extrudeX",
      z,
      start,
      end,
      policy,
      input: this.node,
    });
  }

  /** {@link Query.extrudeY} と同じ。 */
  public extrudeY(
    z: number,
    start: number,
    end: number,
    policy: PolicyFor<V>,
  ): QueryPlan<V> {
    return QueryPlan.of({
      op: "extrudeY",
      z,
      start,
      end,
      policy,
      input: this.node,
    });
  }

  /** {@link Query.falloffF} と同じ。 */
  public falloffF(
    this: QueryPlan<number>,
    z: number,
    radius: number,
    policy: MergePolicy,
    options?: FalloffOptions,
  ): QueryPlan<number> {
    return QueryPlan.of({
      op: "falloffF",
      z,
      radius,
      direction: options?.direction,
      pattern: options?.pattern,
      policy,
      input: this.node,
    });
  }

  /** {@link Query.falloffX} と同じ。 */
  public falloffX(
    this: QueryPlan<number>,
    z: number,
    radius: number,
    policy: MergePolicy,
    options?: FalloffOptions,
  ): QueryPlan<number> {
    return QueryPlan.of({
      op: "falloffX",
      z,
      radius,
      direction: options?.direction,
      pattern: options?.pattern,
      policy,
      input: this.node,
    });
  }

  /** {@link Query.falloffY} と同じ。 */
  public falloffY(
    this: QueryPlan<number>,
    z: number,
    radius: number,
    policy: MergePolicy,
    options?: FalloffOptions,
  ): QueryPlan<number> {
    return QueryPlan.of({
      op: "falloffY",
      z,
      radius,
      direction: options?.direction,
      pattern: options?.pattern,
      policy,
      input: this.node,
    });
  }

  /**
   * {@link Query.remapOr} と同じ。変換後の値の型は `outputType` で指定する。
   *
   * 変換後の値が文字列・真偽値・`undefined` なら `outputType` を省ける。
   * 数値と列挙型は `uint8` や `int32` などを値から見分けられないので、省けない。
   */
  public remapOr<W extends string | boolean | undefined>(
    table: Iterable<readonly [V, W]>,
    defaultValue: W,
  ): QueryPlan<W extends string ? string : W>;
  public remapOr<const T extends DiskValueType>(
    table: Iterable<readonly [V, DiskValueOf<T>]>,
    defaultValue: DiskValueOf<T>,
    outputType: T,
  ): QueryPlan<DiskValueOf<T>>;
  public remapOr(
    table: Iterable<readonly [V, SpatialIdValue]>,
    defaultValue: SpatialIdValue,
    outputType?: DiskValueType,
  ): QueryPlan {
    return this.remap(
      table,
      defaultValue,
      QueryPlan.encodeValueType(
        outputType ?? QueryPlan.typeOfValue(defaultValue),
      ),
    );
  }

  private static typeOfValue(value: SpatialIdValue): DiskValueType {
    switch (typeof value) {
      case "string":
        return "string";
      case "boolean":
        return "boolean";
      case "undefined":
        return "empty";
      default:
        throw new TypeError("outputType is required for numeric values");
    }
  }

  /** `outputType` を省けるのは、値の型を持たない {@link Query} の木だけ。 */
  private remap<W extends SpatialIdValue>(
    table: Iterable<readonly [V, W]>,
    defaultValue: W,
    outputType: PlanValueType | undefined,
  ): QueryPlan<W> {
    const entries: [PlanValue, PlanValue][] = [];
    for (const [k, v] of table) {
      entries.push([QueryPlan.toJsonValue(k), QueryPlan.toJsonValue(v)]);
    }
    return QueryPlan.of<W>({
      op: "remapOr",
      outputType,
      table: entries,
      default: QueryPlan.toJsonValue(defaultValue),
      input: this.node,
    });
  }

  /** {@link Query.merge} と同じ。 */
  public merge(other: QueryPlan<V>, policy: PolicyFor<V>): QueryPlan<V> {
    return QueryPlan.of({
      op: "merge",
      policy,
      lhs: this.node,
      rhs: other.node,
    });
  }

  /**
   * 入力の名前ごとに `sources` のコレクションを結びつけ、評価できる {@link Query} を作る。
   *
   * `sources` がすべてメモリ上のマップなら {@link ReadSync}、HTTP のマップを含むと {@link ReadAsync} になる。
   * HTTP のマップは開いたときの値の型を入力の値の型と照合する。メモリ上のマップは値の型を持たないので、評価のときに確かめる。
   *
   * @throws {@link QueryPlanError} 型が合わないとき、結びつけていない入力があるとき、木にない名前の入力を渡したとき
   */
  public bind(
    sources: Readonly<Record<string, SpatialIdMap<SpatialIdValue>>>,
  ): Query<V, ReadSync>;
  public bind(
    sources: Readonly<
      Record<
        string,
        SpatialIdMap<SpatialIdValue> | HttpSpatialIdMap<SpatialIdValue>
      >
    >,
  ): Query<V, ReadAsync>;
  public bind(
    sources: Readonly<
      Record<
        string,
        SpatialIdMap<SpatialIdValue> | HttpSpatialIdMap<SpatialIdValue>
      >
    >,
  ): Query<V, ReadSync | ReadAsync> {
    this.outputType();
    const required = this.inputs();
    for (const name of required.keys()) {
      if (!Object.hasOwn(sources, name)) {
        throw new QueryPlanError({ kind: "UnboundInput", name });
      }
    }
    for (const [name, source] of Object.entries(sources)) {
      const expected = required.get(name);
      if (expected === undefined) {
        throw new QueryPlanError({ kind: "UnusedInput", name });
      }
      if (
        source instanceof HttpSpatialIdMap &&
        !QueryPlan.fits(source.valueType, expected)
      ) {
        throw new QueryPlanError({
          kind: "TypeMismatch",
          detail: `input '${name}' has a different value type`,
        });
      }
    }
    // biome-ignore lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない
    return Query["bound"](this, new Map(Object.entries(sources)));
  }
}
