import {
  type DiskValueType,
  SpatialIdMap as HttpSpatialIdMap,
} from "../collection/http/spatialIdMap.js";
import { SpatialIdIter } from "../collection/iter.js";
import {
  SpatialIdMap,
  type SpatialIdValue,
} from "../collection/mem/spatialIdMap.js";
import { SpatialIdSet } from "../collection/mem/spatialIdSet.js";
import { encodeId, type RawQuery, wasm } from "../collection/raw.js";
import type { FlexId } from "../spatial-id/flexId.js";
import type { SpatialId } from "../spatial-id/spatialId.js";
import { SpatialIdBase } from "../spatial-id/spatialIdBase.js";

/**
 * {@link DiskValueType} の値を JS で表す型。
 *
 * @inline
 */
type DiskValueOf<T extends DiskValueType> = T extends readonly (infer N extends
  string)[]
  ? N
  : T extends Readonly<Record<string, infer E extends string>>
    ? E
    : T extends "empty"
      ? undefined
      : T extends "boolean"
        ? boolean
        : T extends "string"
          ? string
          : number;

/**
 * 同じ場所に複数の値が重なったときに、1つにまとめる規則。
 *
 * - `overwrite`: 後から来た値を採る
 * - `keepExisting`: 先にあった値を採る
 * - `sum`: 和を採る
 * - `max`: 大きい方を採る
 * - `min`: 小さい方を採る
 * - `average`: 平均を採る。整数で割り、端数は切り捨てる
 * - `saturatingSub`: 先にあった値から後から来た値を引く。0 を下回るときは 0 にする
 *
 * `overwrite` と `keepExisting` のほかは、値が数値の {@link Query} でだけ使える。
 */
export type MergePolicy =
  | "overwrite"
  | "keepExisting"
  | "sum"
  | "max"
  | "min"
  | "average"
  | "saturatingSub";

/**
 * 減衰で、距離 `d` に応じて値を減らす割合。半径を `r` とする。
 *
 * - `linear`: `(r - d) / r`。距離に比例して減る
 * - `quadraticIn`: `1 - (d / r)²`。近くではゆっくり、遠くで急に減る
 * - `quadraticOut`: `((r - d) / r)²`。近くで急に、遠くではゆっくり減る
 */
export type FalloffPattern = "linear" | "quadraticIn" | "quadraticOut";

/**
 * 値が数値なら {@link MergePolicy} のすべて、そうでなければ値の型を問わない規則だけを受け付ける。
 *
 * @inline
 */
type PolicyFor<V> = [V] extends [number]
  ? MergePolicy
  : "overwrite" | "keepExisting";

/**
 * 評価する範囲。1つの ID か、ID の並び。省くと全体を評価する。
 *
 * @inline
 */
type Targets = SpatialId | Iterable<SpatialId> | undefined;

type EncodedValueType = string | string[];

/** Rust 側の `PlanNode` と同じ構造の JSON 表現。 */
type QueryPlanNode =
  | { op: "input"; name: string; valueType?: EncodedValueType | undefined }
  | {
      op: "shiftF" | "shiftX" | "shiftY";
      z: number;
      index: number;
      input: QueryPlanNode;
    }
  | {
      op: "zoomOutFxy";
      z: number;
      policy: MergePolicy;
      input: QueryPlanNode;
    }
  | {
      op: "extrudeF" | "extrudeX" | "extrudeY";
      z: number;
      start: number;
      end: number;
      policy: MergePolicy;
      input: QueryPlanNode;
    }
  | {
      op: "falloffF" | "falloffX" | "falloffY";
      z: number;
      radius: number;
      direction?: "upper" | "lower" | undefined;
      pattern?: FalloffPattern | undefined;
      policy: MergePolicy;
      input: QueryPlanNode;
    }
  | {
      op: "remapOr";
      outputType?: EncodedValueType | undefined;
      table: [unknown, unknown][];
      default: unknown;
      input: QueryPlanNode;
    }
  | {
      op: "merge";
      policy: MergePolicy;
      lhs: QueryPlanNode;
      rhs: QueryPlanNode;
    };

/** @inline */
type BoundSource = SpatialIdMap<SpatialIdValue> | AnyHttpMap;

/** @inline */
type BoundSources = Readonly<Record<string, BoundSource>>;

let nextInputId = 0;

/**
 * メモリ上のコレクションだけを入力にした {@link Query} の読み方。評価の結果をそのまま返す。
 */
export interface ReadSync {
  /** 読み方を型で区別するためだけにあり、値は持たない。 */
  readonly sync: true;
}

/**
 * HTTP のコレクションを入力に含む {@link Query} の読み方。評価の結果を Promise で返す。
 */
export interface ReadAsync {
  /** 読み方を型で区別するためだけにあり、値は持たない。 */
  readonly async: true;
}

/**
 * 入力源がまだ結びついていない {@link Query} の読み方。
 *
 * 評価はできず、{@link Query.toJson} で JSON へ変換したあと {@link Query.fromJson} で入力源を結びつけて評価する。
 */
export interface Template {
  /** 読み方を型で区別するためだけにあり、値は持たない。 */
  readonly template: true;
}

/** 入力源が結びついており、評価できる {@link ReadMode}。{@link ReadSync} か {@link ReadAsync}。 */
export type BoundMode = ReadSync | ReadAsync;

/** {@link Query} の読み方。{@link ReadSync}・{@link ReadAsync}・{@link Template} のどれか。 */
export type ReadMode = BoundMode | Template;

/**
 * 2つの読み方を組み合わせた読み方。どちらかが {@link Template} なら {@link Template}、そうでなくどちらかが {@link ReadAsync} なら {@link ReadAsync}。
 *
 * @inline
 */
type Join<A extends ReadMode, B extends ReadMode> = [A | B] extends [ReadSync]
  ? ReadSync
  : [A | B] extends [BoundMode]
    ? ReadAsync
    : Template;

/**
 * 読み方 `M` の Query を評価した結果。{@link ReadAsync} なら Promise で返す。
 *
 * @inline
 */
type Output<M extends BoundMode, T> = M extends ReadAsync ? Promise<T> : T;

/**
 * 値の型を問わない HTTP のマップ。
 *
 * @inline
 */
type AnyHttpMap = HttpSpatialIdMap<SpatialIdValue>;

/**
 * 二項演算の相手。{@link Query} か、そのまま {@link Query} の入力にできるコレクション。
 *
 * @inline
 */
type Source<V extends SpatialIdValue> =
  | Query<V, ReadMode>
  | SpatialIdMap<V>
  | HttpSpatialIdMap<V>;

/**
 * 二項演算の相手 `S` の読み方。
 *
 * @inline
 */
type ModeOf<S> =
  S extends Query<infer _, infer M>
    ? M
    : S extends AnyHttpMap
      ? ReadAsync
      : ReadSync;

/**
 * 評価のオプション。
 *
 * @inline
 */
interface EvaluateOptions {
  /**
   * 評価を中断するシグナル。中断されると `signal.reason` で失敗する。
   * {@link ReadSync} の Query は評価を始める前にだけ確かめる。
   */
  signal?: AbortSignal;
}

/**
 * {@link SpatialIdMap} を入力に、演算を組み合わせて変換するクエリ。
 *
 * コレクションの `query()` か {@link Query.from} で作り、演算のメソッドをつなげて組み立てる。
 * 演算のメソッドは新しい {@link Query} を返し、元の {@link Query} は変わらない。
 * {@link Query.get} や {@link Query.toMap} を呼んだときに評価し、入力のコレクションはその時点の中身を使う。
 *
 * ```ts
 * const risk = obstacles
 *   .query()
 *   .falloffX(20, 5, "max")
 *   .merge(weather, "sum")
 *   .toMap();
 * ```
 *
 * 数値の演算（{@link Query.falloffX} など）と、数値の規則（`sum` など）は、値が `number` のときだけ使える。
 * 評価の途中で `number` でない値に出会うと、`TypeError` を投げる。
 * 結果が安全な整数（`Number.isSafeInteger`）の範囲を超えたときは、`RangeError` を投げる。
 *
 * @typeParam V 値の型。
 * @typeParam M 読み方。HTTP のコレクションを入力に含むと {@link ReadAsync}、{@link Query.input} の未バインド入力を含むと {@link Template} になる。
 */
export class Query<
  V extends SpatialIdValue = SpatialIdValue,
  M extends ReadMode = ReadSync,
> {
  private readonly plan: QueryPlanNode;
  private readonly sources: ReadonlyMap<string, BoundSource>;
  /** 型の `M` は実行時には残らないので、評価の仕方を選ぶために持つ。 */
  private readonly async: boolean;
  // 型引数の M を構造に残し、ReadSync・ReadAsync・Template の Query を区別させる
  declare private readonly mode: M;

  private constructor(
    plan: QueryPlanNode,
    sources: ReadonlyMap<string, BoundSource>,
    async: boolean,
  ) {
    this.plan = plan;
    this.sources = sources;
    this.async = async;
  }

  /**
   * 名前と型だけを持つ未バインドの入力から {@link Query} を作る。
   *
   * 演算をつなげて {@link Query.toJson} で JSON へ変換し、{@link Query.fromJson} で入力源を結びつけて評価する。
   */
  public static input<T extends DiskValueType>(
    name: string,
    valueType: T,
  ): Query<DiskValueOf<T>, Template> {
    return new Query<DiskValueOf<T>, Template>(
      { op: "input", name, valueType: Query.encodeValueType(valueType) },
      new Map(),
      false,
    );
  }

  /**
   * `source` を入力にした {@link Query} を作る。
   *
   * 評価は {@link Query.get} などを呼んだときに行い、その時点の中身を使う。
   * `name` と `valueType` を渡すと、そのまま評価できるうえ {@link Query.toJson} でも書き出せる。
   */
  public static from<V extends SpatialIdValue>(
    source: SpatialIdMap<V>,
  ): Query<V, ReadSync>;
  /** HTTP のマップを入力にした {@link Query} を作る。評価は Promise で返す。 */
  public static from<V extends SpatialIdValue>(
    source: HttpSpatialIdMap<V>,
  ): Query<V, ReadAsync>;
  /** 名前と型を付けた同期のマップから {@link Query} を作る。 */
  public static from<T extends DiskValueType>(
    source: SpatialIdMap<DiskValueOf<T>>,
    name: string,
    valueType: T,
  ): Query<DiskValueOf<T>, ReadSync>;
  /** 名前と型を付けた HTTP のマップから {@link Query} を作る。 */
  public static from<T extends DiskValueType>(
    source: HttpSpatialIdMap<DiskValueOf<T>>,
    name: string,
    valueType: T,
  ): Query<DiskValueOf<T>, ReadAsync>;
  public static from(
    source: BoundSource,
    name?: string,
    valueType?: DiskValueType,
  ): Query<SpatialIdValue, ReadMode> {
    if (name !== undefined && valueType !== undefined) {
      return new Query(
        { op: "input", name, valueType: Query.encodeValueType(valueType) },
        new Map([[name, source]]),
        source instanceof HttpSpatialIdMap,
      );
    }
    return Query.of(source);
  }

  /**
   * {@link Query.toJson} などで作った JSON 文字列から {@link Query} を復元し、`sources` の各入力源を名前で結びつける。
   *
   * `sources` がすべてメモリ上のマップなら {@link ReadSync}、HTTP のマップを含むと {@link ReadAsync} になる。
   */
  public static fromJson<V extends SpatialIdValue = SpatialIdValue>(
    json: string,
    sources: Readonly<Record<string, SpatialIdMap<SpatialIdValue>>>,
  ): Query<V, ReadSync>;
  /** HTTP のマップを含む入力源を結びつけて {@link ReadAsync} の {@link Query} を復元する。 */
  public static fromJson<V extends SpatialIdValue = SpatialIdValue>(
    json: string,
    sources: Readonly<
      Record<
        string,
        SpatialIdMap<SpatialIdValue> | HttpSpatialIdMap<SpatialIdValue>
      >
    >,
  ): Query<V, ReadAsync>;
  public static fromJson<V extends SpatialIdValue = SpatialIdValue>(
    json: string,
    sources: BoundSources,
  ): Query<V, BoundMode> {
    const planJson = wasm().Query.fromJson(json);
    const plan = JSON.parse(planJson) as QueryPlanNode;
    const required = new Set(wasm().Query.inputsOf(planJson));
    for (const name of required) {
      if (!(name in sources)) {
        throw new Error(`invalid query plan: unbound input: ${name}`);
      }
    }
    for (const name of Object.keys(sources)) {
      if (!required.has(name)) {
        throw new Error(`invalid query plan: unused input: ${name}`);
      }
    }
    const entries = Object.entries(sources);
    const isAsync = entries.some(([, src]) => src instanceof HttpSpatialIdMap);
    return new Query<V, BoundMode>(plan, new Map(entries), isAsync);
  }

  private static encodeValueType(valueType: DiskValueType): EncodedValueType {
    if (typeof valueType === "string") return valueType;
    if (Array.isArray(valueType)) return [...valueType];
    return Object.values(valueType);
  }

  private static inferValueType(value: SpatialIdValue): EncodedValueType {
    if (value === undefined) return "empty";
    if (typeof value === "boolean") return "boolean";
    if (typeof value === "number") return "int64";
    return "string";
  }

  private static of(
    source: Source<SpatialIdValue>,
  ): Query<SpatialIdValue, ReadMode> {
    if (source instanceof Query) return source;
    const name = `$${nextInputId++}`;
    return new Query(
      { op: "input", name },
      new Map([[name, source]]),
      source instanceof HttpSpatialIdMap,
    );
  }

  private static encodeTargets(targets: Targets): Float64Array | undefined {
    if (targets === undefined) return undefined;
    // RangeId などの ID 自身も FlexId の Iterable なので、ID かどうかを先に見る
    const ids = targets instanceof SpatialIdBase ? [targets] : [...targets];
    const out = new Float64Array(ids.length * 10);
    ids.forEach((id, n) => {
      out.set(encodeId(id), n * 10);
    });
    return out;
  }

  private static toJsonValue(value: SpatialIdValue): unknown {
    return value === undefined ? null : value;
  }

  private wrap<W extends SpatialIdValue = V>(plan: QueryPlanNode): Query<W, M> {
    return new Query<W, M>(plan, this.sources, this.async);
  }

  /** ズームレベル `z` のインデックスで、F 方向へ `index` 個分だけ平行移動する。 */
  public shiftF(z: number, index: number): Query<V, M> {
    return this.wrap({ op: "shiftF", z, index, input: this.plan });
  }

  /** ズームレベル `z` のインデックスで、X 方向へ `index` 個分だけ平行移動する。 */
  public shiftX(z: number, index: number): Query<V, M> {
    return this.wrap({ op: "shiftX", z, index, input: this.plan });
  }

  /** ズームレベル `z` のインデックスで、Y 方向へ `index` 個分だけ平行移動する。 */
  public shiftY(z: number, index: number): Query<V, M> {
    return this.wrap({ op: "shiftY", z, index, input: this.plan });
  }

  /**
   * 空間3軸（F・X・Y）をズームレベル `z` まで粗くし、同じ ID にまとまる値を `policy` で1つにする。
   *
   * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
   */
  public zoomOutFxy(z: number, policy: PolicyFor<V>): Query<V, M> {
    return this.wrap({ op: "zoomOutFxy", z, policy, input: this.plan });
  }

  /**
   * ズームレベル `z` の F の範囲 `[start, end]` へ引き延ばし、重なる値を `policy` で1つにする。
   *
   * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
   */
  public extrudeF(
    z: number,
    start: number,
    end: number,
    policy: PolicyFor<V>,
  ): Query<V, M> {
    return this.wrap({
      op: "extrudeF",
      z,
      start,
      end,
      policy,
      input: this.plan,
    });
  }

  /** {@link Query.extrudeF} と同じだが、X 方向へ引き延ばす。 */
  public extrudeX(
    z: number,
    start: number,
    end: number,
    policy: PolicyFor<V>,
  ): Query<V, M> {
    return this.wrap({
      op: "extrudeX",
      z,
      start,
      end,
      policy,
      input: this.plan,
    });
  }

  /** {@link Query.extrudeF} と同じだが、Y 方向へ引き延ばす。 */
  public extrudeY(
    z: number,
    start: number,
    end: number,
    policy: PolicyFor<V>,
  ): Query<V, M> {
    return this.wrap({
      op: "extrudeY",
      z,
      start,
      end,
      policy,
      input: this.plan,
    });
  }

  /**
   * ズームレベル `z` のインデックスで、F 方向へ値を減らしながら `radius` 個分だけ広げる。広げた値は距離 `radius` で 0 になる。
   * 重なる値は `policy` で1つにする。
   *
   * `options.pattern` で減らし方を選ぶ（既定は `linear`）。
   * `options.direction` に `upper`（座標の大きい側）か `lower`（小さい側）を渡すと、その側にだけ広げる。省くと両側に広げる。
   */
  public falloffF(
    this: Query<number, M>,
    z: number,
    radius: number,
    policy: MergePolicy,
    options?: FalloffOptions,
  ): Query<number, M> {
    return this.wrap({
      op: "falloffF",
      z,
      radius,
      direction: options?.direction,
      pattern: options?.pattern,
      policy,
      input: this.plan,
    });
  }

  /** {@link Query.falloffF} と同じだが、X 方向へ広げる。 */
  public falloffX(
    this: Query<number, M>,
    z: number,
    radius: number,
    policy: MergePolicy,
    options?: FalloffOptions,
  ): Query<number, M> {
    return this.wrap({
      op: "falloffX",
      z,
      radius,
      direction: options?.direction,
      pattern: options?.pattern,
      policy,
      input: this.plan,
    });
  }

  /** {@link Query.falloffF} と同じだが、Y 方向へ広げる。 */
  public falloffY(
    this: Query<number, M>,
    z: number,
    radius: number,
    policy: MergePolicy,
    options?: FalloffOptions,
  ): Query<number, M> {
    return this.wrap({
      op: "falloffY",
      z,
      radius,
      direction: options?.direction,
      pattern: options?.pattern,
      policy,
      input: this.plan,
    });
  }

  /**
   * 対応表 `table` に従って値を変換する。`table` にない値は `defaultValue` に変換する。
   *
   * `table` には `Map` や `[変換元, 変換先]` の配列など、組を返す任意の Iterable を渡せる。
   * 同じ変換元が複数あるときは、後の値が使われる。
   * `outputType` で変換後の型を明示でき、省くと `defaultValue` の型から自動補完する。
   */
  public remapOr<W extends SpatialIdValue>(
    table: Iterable<readonly [V, W]>,
    defaultValue: W,
    outputType?: DiskValueType,
  ): Query<W, M> {
    const entries: [unknown, unknown][] = [];
    for (const [k, v] of table) {
      entries.push([Query.toJsonValue(k), Query.toJsonValue(v)]);
    }
    return this.wrap<W>({
      op: "remapOr",
      outputType:
        outputType !== undefined
          ? Query.encodeValueType(outputType)
          : Query.inferValueType(defaultValue),
      table: entries,
      default: Query.toJsonValue(defaultValue),
      input: this.plan,
    });
  }

  /**
   * `other` と重ね合わせ、重なる部分の値を `policy` で1つにする。片側にしかない部分はそのまま残す。
   *
   * 値が数値でなければ、`policy` には `overwrite` か `keepExisting` だけを渡せる。
   * どちらかが {@link Template} なら {@link Template}、そうでなくどちらかが {@link ReadAsync} なら {@link ReadAsync} になる。
   */
  public merge<S extends Source<V>>(
    other: S,
    policy: PolicyFor<V>,
  ): Query<V, Join<M, ModeOf<S>>> {
    const rhs = Query.of(other);
    return new Query<V, Join<M, ModeOf<S>>>(
      { op: "merge", policy, lhs: this.plan, rhs: rhs.plan },
      new Map([...this.sources, ...rhs.sources]),
      this.async || rhs.async,
    );
  }

  /**
   * このクエリを JSON 文字列へ変換する。
   *
   * {@link Query.input} または名前と型を付けた {@link Query.from} だけで組み立てたクエリでのみ成功する。
   */
  public toJson(): string {
    return wasm().Query.toJson(JSON.stringify(this.plan));
  }

  /** Wasm の Query を作ってソースを結びつける。途中で失敗したら、作った Query を解放してから投げる。 */
  private build(): RawQuery {
    const raw = new (wasm().Query)(JSON.stringify(this.plan));
    try {
      // 公開型に Wasm の値の型を出すと、dist にない Wasm の型定義を .d.ts が参照してしまうので、private のまま読む
      /* biome-ignore-start lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない */
      for (const [name, source] of this.sources) {
        if (source instanceof HttpSpatialIdMap) {
          raw.bindHttpMap(name, source["owner"].raw);
        } else {
          raw.bindMap(name, source["owner"].raw);
        }
      }
      /* biome-ignore-end lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない */
    } catch (e) {
      raw.free();
      throw e;
    }
    return raw;
  }

  /**
   * 読み方に合わせて評価する。{@link ReadAsync} では、積む途中の失敗も Promise の失敗にする。
   *
   * Wasm の Query は評価すると解放されるので、評価のたびに作り直す。
   */
  private evaluate<T, BM extends BoundMode>(
    this: Query<V, BM>,
    options: EvaluateOptions | undefined,
    sync: (raw: RawQuery) => T,
    async: (raw: RawQuery, signal: AbortSignal | undefined) => Promise<T>,
  ): Output<BM, T> {
    if (this.async) {
      const signal = options?.signal;
      return Promise.resolve().then(() =>
        async(this.build(), signal),
      ) as Output<BM, T>;
    }
    options?.signal?.throwIfAborted();
    return sync(this.build()) as Output<BM, T>;
  }

  /** 演算のパラメーターがすべて正しいかを確かめる。正しくなければ例外を投げる。読み方によらず、入力は読まない。 */
  public validate(): void {
    this.build().validate();
  }

  /**
   * 評価し、`targets` の中にある部分を値と組にして返す。`targets` を省くと全体を返す。
   *
   * 結果は {@link collection!SpatialIdIter} で返す。{@link spatial-id!FlexId} や {@link spatial-id!SingleId} で受け取るには、
   * {@link collection!SpatialIdIter.flexIds} や {@link collection!SpatialIdIter.singleIds} を使う。
   * {@link ReadAsync} の Query は、評価に要る範囲だけを入力から取得し、Promise で返す。
   */
  public get<BM extends BoundMode>(
    this: Query<V, BM>,
    targets?: SpatialId | Iterable<SpatialId>,
    options?: EvaluateOptions,
  ): Output<BM, SpatialIdIter<[FlexId, V]>> {
    return this.evaluate(
      options,
      (raw) => new SpatialIdIter(raw.get(Query.encodeTargets(targets), false)),
      async (raw, signal) =>
        new SpatialIdIter(
          await raw.getAsync(Query.encodeTargets(targets), false, signal),
        ),
    );
  }

  /**
   * {@link Query.get} と同じく評価するが、返す要素を `targets` で切り取らない。
   * `targets` からはみ出した、より大きな ID が返ることがある。
   */
  public getOverlapping<BM extends BoundMode>(
    this: Query<V, BM>,
    targets?: SpatialId | Iterable<SpatialId>,
    options?: EvaluateOptions,
  ): Output<BM, SpatialIdIter<[FlexId, V]>> {
    return this.evaluate(
      options,
      (raw) => new SpatialIdIter(raw.get(Query.encodeTargets(targets), true)),
      async (raw, signal) =>
        new SpatialIdIter(
          await raw.getAsync(Query.encodeTargets(targets), true, signal),
        ),
    );
  }

  /** 全体を評価し、結果を {@link SpatialIdMap} にして返す。 */
  public toMap<BM extends BoundMode>(
    this: Query<V, BM>,
    options?: EvaluateOptions,
  ): Output<BM, SpatialIdMap<V>> {
    /* biome-ignore-start lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない */
    return this.evaluate(
      options,
      (raw) => SpatialIdMap["wrap"]<V>(raw.toMap()),
      async (raw, signal) =>
        SpatialIdMap["wrap"]<V>(await raw.toMapAsync(signal)),
    );
    /* biome-ignore-end lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない */
  }

  /** 全体を評価し、結果を値を持たない {@link SpatialIdSet} にして返す。 */
  public toSet<BM extends BoundMode>(
    this: Query<V, BM>,
    options?: EvaluateOptions,
  ): Output<BM, SpatialIdSet> {
    /* biome-ignore-start lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない */
    return this.evaluate(
      options,
      (raw) => SpatialIdSet["wrap"](raw.toSet()),
      async (raw, signal) => SpatialIdSet["wrap"](await raw.toSetAsync(signal)),
    );
    /* biome-ignore-end lint/complexity/useLiteralKeys: private は要素アクセスでしか読めない */
  }
}

// collection から query を import すると依存が循環し、collection だけを使うバンドルにも Query が入るので、
// query() は query の側から各クラスへ足す。query を読み込んだときだけ使える。
declare module "../collection/mem/spatialIdMap.js" {
  interface SpatialIdMap<V extends SpatialIdValue> {
    /** このマップを入力にした {@link Query} を作る。{@link Query.from} と同じ。 */
    query(): Query<V, ReadSync>;
  }
}

declare module "../collection/http/spatialIdMap.js" {
  interface SpatialIdMap<V extends SpatialIdValue> {
    /** このマップを入力にした {@link Query} を作る。{@link Query.from} と同じ。 */
    query(): Query<V, ReadAsync>;
  }
}

SpatialIdMap.prototype.query = function <V extends SpatialIdValue>(
  this: SpatialIdMap<V>,
) {
  return Query.from(this);
};
HttpSpatialIdMap.prototype.query = function <V extends SpatialIdValue>(
  this: HttpSpatialIdMap<V>,
) {
  return Query.from(this);
};

/**
 * 減衰の演算のオプション。
 *
 * @inline
 */
interface FalloffOptions {
  /** 値の減らし方。既定は `linear`。 */
  pattern?: FalloffPattern;
  /** 広げる向き。`upper` は座標の大きい側、`lower` は小さい側。省くと両側に広げる。 */
  direction?: "upper" | "lower";
}
