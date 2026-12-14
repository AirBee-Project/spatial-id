import { describe, expect, it } from "vitest";
import { SpatialIdMap as HttpSpatialIdMap } from "../../collection/http/spatialIdMap.js";
import { SpatialIdMap } from "../../collection/mem/spatialIdMap.js";
import { RangeId } from "../../spatial-id/rangeId.js";
import { SingleId } from "../../spatial-id/singleId.js";
import { Query, type ReadAsync } from "../query.js";

/** z=20 の f=0、y=0 の行の、x 番目の ID。 */
function at(x: number): SingleId {
  return SingleId.create(20, 0, x, 0);
}

/** z=20 の f=0、y=0 の行から、`x -> value` の対応を取り出す。 */
function row<V>(entries: Iterable<[RangeId, V]>): Map<number, V> {
  const out = new Map<number, V>();
  for (const [id, value] of entries) {
    for (const single of id.singleIds()) {
      if (single.z === 20 && single.f === 0 && single.y === 0) {
        out.set(single.x, value);
      }
    }
  }
  return new Map([...out].sort(([a], [b]) => a - b));
}

/** 分け方によらず比べられるよう、SingleId の文字列に展開して並べる。 */
function ids(entries: Iterable<[RangeId, unknown] | RangeId>): string[] {
  return [...entries]
    .flatMap((e) => [...(Array.isArray(e) ? e[0] : e).singleIds()].map(String))
    .sort();
}

function mapOf(entries: [number, number][]): SpatialIdMap<number> {
  return new SpatialIdMap(entries.map(([x, v]) => [at(x), v]));
}

describe("Query の単項演算", () => {
  it("shiftX は X 方向へ平行移動する", () => {
    const out = Query.from(mapOf([[100, 4]]))
      .shiftX(20, 3)
      .get();
    expect(row(out)).toEqual(new Map([[103, 4]]));
  });

  it("falloffX は距離に比例して値を減らす", () => {
    const out = Query.from(mapOf([[100, 4]]))
      .falloffX(20, 2, "sum")
      .get();
    expect(row(out)).toEqual(
      new Map([
        [98, 0],
        [99, 2],
        [100, 4],
        [101, 2],
        [102, 0],
      ]),
    );
  });

  it("falloffX は重なる値を policy でまとめる", () => {
    const map = mapOf([
      [100, 4],
      [102, 4],
    ]);
    expect(row(Query.from(map).falloffX(20, 2, "sum").get()).get(101)).toBe(4);
    expect(row(Query.from(map).falloffX(20, 2, "max").get()).get(101)).toBe(2);
  });

  it("falloffX は direction で片側にだけ広げる", () => {
    const out = Query.from(mapOf([[100, 4]]))
      .falloffX(20, 2, "sum", { direction: "upper" })
      .get();
    expect([...row(out).keys()]).toEqual([100, 101, 102]);
  });

  it("zoomOutFxy は子の値を policy でまとめる", () => {
    const children = [
      [0, 0, 0, 10],
      [0, 0, 1, 20],
      [0, 1, 0, 30],
      [0, 1, 1, 40],
      [1, 0, 0, 50],
      [1, 0, 1, 60],
      [1, 1, 0, 70],
      [1, 1, 1, 80],
    ] as const;
    const map = new SpatialIdMap<number>(
      children.map(([f, x, y, v]) => [SingleId.create(20, f, x, y), v]),
    );
    const parent = SingleId.create(19, 0, 0, 0);
    expect(
      [
        ...Query.from(map).zoomOutFxy(19, "average").toMap().get(parent),
      ][0]?.[1],
    ).toBe(45);
    expect(
      [...Query.from(map).zoomOutFxy(19, "max").toMap().get(parent)][0]?.[1],
    ).toBe(80);
  });

  it("zoomOutFxy は数値でない値も overwrite でまとめられる", () => {
    const map = new SpatialIdMap<string>([[SingleId.create(20, 0, 0, 0), "a"]]);
    const out = Query.from(map).zoomOutFxy(19, "overwrite").get();
    expect([...out].map(([id, v]) => [String(id), v])).toEqual([
      ["19/0/0/0", "a"],
    ]);
  });

  it("extrudeX は X の範囲へ引き延ばす", () => {
    const out = Query.from(mapOf([[100, 4]]))
      .extrudeX(20, 100, 102, "overwrite")
      .get();
    expect(row(out)).toEqual(
      new Map([
        [100, 4],
        [101, 4],
        [102, 4],
      ]),
    );
  });

  it("remapOr は対応表に従って値を変換し、表にない値は既定値にする", () => {
    const map = new SpatialIdMap<string>([
      [at(100), "road"],
      [at(101), "building"],
      [at(102), "park"],
    ]);
    const out = Query.from(map)
      .remapOr(
        new Map([
          ["road", 10],
          ["building", 30],
        ]),
        0,
      )
      .get();
    expect(row(out)).toEqual(
      new Map([
        [100, 10],
        [101, 30],
        [102, 0],
      ]),
    );
  });

  it("remapOr は重複キーで後の値を採る", () => {
    const out = Query.from(mapOf([[100, 1]]))
      .remapOr(
        [
          [1, 10],
          [1, 20],
        ],
        0,
      )
      .get();
    expect(row(out)).toEqual(new Map([[100, 20]]));
  });

  it("remapOr で数値へ変換したあと、数値の演算と合成をつなげられる", () => {
    const labels = new SpatialIdMap<string>([[at(100), "high"]]);
    const bonus = mapOf([[101, 5]]);
    const out = labels
      .query()
      .remapOr([["high", 10]], 0)
      .falloffX(20, 2, "max")
      .merge(bonus, "sum")
      .get();
    expect(row(out).get(100)).toBe(10);
    expect(row(out).get(101)).toBe(10);
  });

  it("数値の演算のあと、remapOr で数値以外の型へ変換できる", () => {
    const out = Query.from(mapOf([[100, 4]]))
      .falloffX(20, 1, "max")
      .remapOr(
        [
          [4, "peak"],
          [0, "edge"],
        ],
        "other",
      )
      .get();
    expect(row(out)).toEqual(
      new Map([
        [99, "edge"],
        [100, "peak"],
        [101, "edge"],
      ]),
    );
  });
});

describe("Query の二項演算", () => {
  const a = mapOf([
    [100, 7],
    [101, 3],
  ]);
  const b = mapOf([
    [101, 4],
    [102, 5],
  ]);

  it("merge は重なる部分を policy でまとめ、片側だけの部分を残す", () => {
    expect(row(Query.from(a).merge(Query.from(b), "sum").get())).toEqual(
      new Map([
        [100, 7],
        [101, 7],
        [102, 5],
      ]),
    );
  });

  it("merge にはコレクションをそのまま渡せる", () => {
    expect(row(Query.from(a).merge(b, "keepExisting").get()).get(101)).toBe(3);
  });
});

describe("Query の評価", () => {
  const map = mapOf([
    [100, 1],
    [101, 2],
  ]);

  it("同じ Query を何度でも評価し、分岐できる", () => {
    const base = Query.from(map).shiftX(20, 1);
    expect(row(base.get())).toEqual(row(base.get()));
    expect([...row(base.shiftX(20, 1).get()).keys()]).toEqual([102, 103]);
    expect([...row(base.get()).keys()]).toEqual([101, 102]);
  });

  it("入力のコレクションは評価した時点の中身を使う", () => {
    const source = mapOf([[0, 1]]);
    const query = Query.from(source);
    source.insert(at(1), 2);
    expect([...row(query.get()).keys()]).toEqual([0, 1]);
  });

  it("get は targets で切り取り、getOverlapping は切り取らない", () => {
    const wide = new SpatialIdMap<number>([
      [RangeId.create(20, 0, [0, 3], 0), 1],
    ]);
    expect(ids(Query.from(wide).get(at(1)))).toEqual(["20/0/1/0"]);
    expect(ids(Query.from(wide).getOverlapping(at(1)))).toEqual(
      ids(Query.from(wide).get()),
    );
    expect(ids(Query.from(wide).get([at(0), at(3)]))).toEqual([
      "20/0/0/0",
      "20/0/3/0",
    ]);
  });

  it("toSet は値を捨てた集合を返す", () => {
    expect(ids(Query.from(map).toSet())).toEqual(ids(Query.from(map).get()));
  });

  it("validate は不正なパラメーターで例外を投げる", () => {
    expect(() => Query.from(map).shiftX(31, 1).validate()).toThrow();
    expect(() => Query.from(map).shiftX(20, 1).validate()).not.toThrow();
  });

  it("数値の演算で、number でない値は TypeError を投げる", () => {
    const strings = Query.from(new SpatialIdMap<string>([[at(0), "1"]]));
    expect(() =>
      // @ts-expect-error 文字列の Query では falloff を使えない
      strings.falloffX(20, 2, "sum").get(),
    ).toThrow(TypeError);
  });

  it("数値演算の結果が安全な整数を超えると RangeError で評価を打ち切る", () => {
    const parent = new SpatialIdMap<number>([
      [SingleId.create(20, 0, 0, 0), Number.MAX_SAFE_INTEGER],
      [SingleId.create(20, 0, 0, 1), 1],
    ]);
    expect(() => Query.from(parent).zoomOutFxy(19, "sum").get()).toThrow(
      RangeError,
    );
  });

  it("解放したコレクションの Query は評価で例外を投げる", () => {
    const source = mapOf([[0, 1]]);
    const query = Query.from(source);
    source[Symbol.dispose]();
    expect(() => query.get()).toThrow();
  });
});

describe("コレクションの query()", () => {
  it("SpatialIdMap の query() は Query.from と同じ結果になる", () => {
    const map = mapOf([
      [100, 4],
      [101, 7],
    ]);
    expect(row(map.query().shiftX(20, 3).get())).toEqual(
      row(Query.from(map).shiftX(20, 3).get()),
    );
  });

  it("HTTP のコレクションにも query() があり、ReadAsync の Query を返す", () => {
    // 評価しないので、型の検査だけを確かめる
    const fromMap = (m: HttpSpatialIdMap<number>): Query<number, ReadAsync> =>
      m.query();
    expect(fromMap).toBeTypeOf("function");
    expect(HttpSpatialIdMap.prototype.query).toBeTypeOf("function");
  });
});

describe("Query の型", () => {
  it("値が数値でない Query には、数値の演算と規則を使えない", () => {
    // 評価しないので、型の検査だけを確かめる
    const names = Query.from(new SpatialIdMap<string>());
    // @ts-expect-error 数値の規則は数値の Query でだけ使える
    names.zoomOutFxy(19, "sum");
    // @ts-expect-error 減衰は数値の Query でだけ使える
    names.falloffX(20, 1, "max");
    names.zoomOutFxy(19, "keepExisting");
  });

  it("SpatialIdMap の値型はプリミティブに限られる", () => {
    // @ts-expect-error オブジェクト型は SpatialIdMap の値にできない
    () => new SpatialIdMap<{ a: number }>();
  });

  it("Template の Query は評価できない", () => {
    const unbound = Query.input("a", "uint32");
    // @ts-expect-error 未バインドのまま評価はできない
    () => unbound.get();
    // @ts-expect-error 未バインドのまま評価はできない
    () => unbound.toMap();
  });
});

describe("Query の JSON 変換", () => {
  it("Query.input で組み立てたクエリを JSON 化し、fromJson で復元して評価できる", () => {
    const recipe = Query.input("labels", "string")
      .remapOr([["high", 10]], 0, "uint32")
      .falloffX(20, 2, "max")
      .merge(Query.input("bonus", "uint32"), "sum");

    const json = recipe.toJson();
    const parsed = JSON.parse(json) as { version: number; query: unknown };
    expect(parsed.version).toBe(1);

    const labels = new SpatialIdMap<string>([[at(100), "high"]]);
    const bonus = mapOf([[101, 5]]);
    const out = Query.fromJson<number>(json, { labels, bonus }).get();
    expect(row(out).get(100)).toBe(10);
    expect(row(out).get(101)).toBe(10);
  });

  it("uint8 の飽和加算が JSON 復元後も再現される", () => {
    const json = Query.input("a", "uint8")
      .merge(Query.input("b", "uint8"), "sum")
      .toJson();
    const out = Query.fromJson<number>(json, {
      a: mapOf([[100, 200]]),
      b: mapOf([[100, 100]]),
    }).get();
    expect(row(out).get(100)).toBe(255);
  });

  it("名前と型を付けた Query.from は評価と toJson の両方できる", () => {
    const map = mapOf([[100, 7]]);
    const named = Query.from(map, "src", "uint32").shiftX(20, 1);
    const json = named.toJson();
    expect(row(named.get())).toEqual(
      row(Query.fromJson<number>(json, { src: map }).get()),
    );
    expect(() => map.query().shiftX(20, 1).toJson()).toThrow();
  });

  it("未バインド・余剰入力・未知バージョンは例外を投げる", () => {
    const json = Query.input("a", "uint32").toJson();
    const map = mapOf([[100, 1]]);
    expect(() => Query.fromJson(json, {})).toThrow();
    expect(() => Query.fromJson(json, { a: map, extra: map })).toThrow();
    expect(() =>
      Query.fromJson(json.replace('"version":1', '"version":99'), { a: map }),
    ).toThrow();
  });
});
