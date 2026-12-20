/// <reference types="node" />

import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { QueryPlan } from "../../../query/plan/plan.js";
import type { Query, ReadAsync } from "../../../query/query.js";
import { SingleId } from "../../../spatial-id/singleId.js";
import { AllowedIntervals } from "../../../time/allowedIntervals.js";
import { Interval } from "../../../time/interval.js";
import {
  SpatialIdMap as MemMap,
  type SpatialIdValue,
} from "../../mem/spatialIdMap.js";
import { SpatialIdMap } from "../spatialIdMap.js";

const high = SingleId.create(12, 0, 10, 20);
const low = SingleId.create(12, 0, 11, 20);

// risk.spi は Rust の #[derive(DiskValue)] #[disk_value(rename_all = "lowercase")] enum Risk { Low, High } で、
// high に High、low に Low を書いたファイル
const risk = await readFile(new URL("./risk.spi", import.meta.url));

// time.spi は Rust の disk の SpatialIdMap<u32> に、timeEntries を書いたファイル
const time = await readFile(new URL("./time.spi", import.meta.url));
const base = SingleId.create(20, 9, 931389, 412900);
const east = SingleId.create(20, 9, 931390, 412900);
const timeEntries: [SingleId, number][] = [
  [base.timeWith(Interval.HOUR, 491666), 30],
  [base.timeWith(Interval.HOUR, 491667), 30],
  [base.timeWith(Interval.HOUR, 491668), 80],
  [east.timeWith(Interval.DAY, 20480), 5],
  [east.timeWith(Interval.DAY, 20481), 5],
  [east.timeWith(Interval.DAY, 20482), 7],
  [east.timeWith(Interval.DAY, 20483), 5],
];

/** Range リクエストに 206 で応え、パスの名前のファイルを配るサーバー。 */
const server = createServer((request, response) => {
  const file = request.url?.endsWith("/time.spi") ? time : risk;
  const range = /^bytes=(\d+)-(\d+)$/.exec(request.headers.range ?? "");
  if (range === null) {
    response.end(file);
    return;
  }
  const start = Number(range[1]);
  const end = Math.min(Number(range[2]), file.length - 1);
  response.writeHead(206, {
    "Content-Range": `bytes ${start}-${end}/${file.length}`,
  });
  response.end(file.subarray(start, end + 1));
});
let url: string;
let timeUrl: string;

beforeAll(async () => {
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  url = `http://127.0.0.1:${port}/risk.spi`;
  timeUrl = `http://127.0.0.1:${port}/time.spi`;
});

afterAll(() => server.close());

async function valueAt<V extends SpatialIdValue>(
  map: SpatialIdMap<V>,
  id: SingleId,
): Promise<V | undefined> {
  for (const [, value] of await map.get(id)) {
    return value;
  }
  return undefined;
}

describe("SpatialIdMap.open の列挙型", () => {
  it("名前の配列で開くと、並びがファイルと違っても名前で読める", async () => {
    using map = await SpatialIdMap.open(url, ["high", "low", "medium"]);
    expect(await valueAt(map, high)).toBe("high");
    expect(await valueAt(map, low)).toBe("low");
  });

  it("値が文字列の enum で開ける", async () => {
    enum Risk {
      High = "high",
      Low = "low",
    }
    using map = await SpatialIdMap.open(url, Risk);
    expect(await valueAt(map, high)).toBe(Risk.High);
  });

  it("valueType で型を確認してからそのまま open できる", async () => {
    const valueType = await SpatialIdMap.valueType(url);
    expect(valueType).toEqual(["low", "high"]);
    using map = await SpatialIdMap.open(url, valueType);
    expect(await valueAt(map, low)).toBe("low");
  });

  it("ファイルの名前が欠けた一覧や、ほかの値の型では開けない", async () => {
    await expect(SpatialIdMap.open(url, ["low"])).rejects.toThrow(
      "value type mismatch",
    );
    await expect(SpatialIdMap.open(url, "uint8")).rejects.toThrow(
      "value type mismatch",
    );
  });

  it("DiskValueType でない値やバリアントの名前でない値は TypeError", async () => {
    await expect(SpatialIdMap.open(url, 1 as never)).rejects.toThrow(TypeError);
    await expect(SpatialIdMap.open(url, null as never)).rejects.toThrow(
      TypeError,
    );
    await expect(SpatialIdMap.open(url, new Date() as never)).rejects.toThrow(
      TypeError,
    );
    await expect(SpatialIdMap.open(url, [1] as never)).rejects.toThrow(
      TypeError,
    );
  });

  it("バリアント名が重複している一覧では開けない", async () => {
    await expect(
      SpatialIdMap.open(url, ["low", "high", "low"]),
    ).rejects.toThrow("incompatible");
  });
});

/** 非同期イテレーターの要素を、ID の文字列と値の組にして集める。 */
async function strings(
  entries: AsyncIterable<readonly [{ toString(): string }, unknown]>,
): Promise<[string, unknown][]> {
  const collected: [string, unknown][] = [];
  for await (const [id, value] of entries) {
    collected.push([id.toString(), value]);
  }
  return collected;
}

/** 同期のイテレーターの要素を、ID の文字列と値の組にする。 */
function syncStrings(
  entries: Iterable<readonly [{ toString(): string }, unknown]>,
): [string, unknown][] {
  return Array.from(entries, ([id, value]) => [id.toString(), value]);
}

describe("SpatialIdMap.iter", () => {
  const calendar = AllowedIntervals.calendar();

  it("mem と同じ要素を、同じ形の切り替えで返す", async () => {
    using map = await SpatialIdMap.open(timeUrl, "uint32");
    const mem = new MemMap(timeEntries);
    expect(await strings(map.iter())).toEqual(syncStrings(mem.iter()));
    expect(await strings(map.iter().flexIds())).toEqual(
      syncStrings(mem.iter().flexIds()),
    );
    expect(await strings(map.iter().singleIdsAtZoom(20))).toEqual(
      syncStrings(mem.iter().singleIdsAtZoom(20)),
    );
  });

  it("timeInterval は問い合わせながら mem と同じに結合する", async () => {
    using map = await SpatialIdMap.open(timeUrl, "uint32");
    const mem = new MemMap(timeEntries);
    const merged = await strings(map.iter().timeInterval(calendar));
    expect(merged).toEqual(syncStrings(mem.iter().timeInterval(calendar)));
    expect(merged).toHaveLength(5);
    expect(
      await strings(map.iter().timeInterval(calendar).singleIds()),
    ).toEqual(syncStrings(mem.iter().timeInterval(calendar).singleIds()));
  });

  it("途中で抜けても、次に回すと最初から読む", async () => {
    using map = await SpatialIdMap.open(timeUrl, "uint32");
    const iter = map.iter();
    for await (const _ of iter) {
      break;
    }
    expect(await strings(iter)).toHaveLength(
      (await strings(map.iter())).length,
    );
  });

  it("for await で直接回すと iter() と同じ要素を返し、途中で抜けても再度読める", async () => {
    using map = await SpatialIdMap.open(timeUrl, "uint32");
    for await (const _ of map) {
      break;
    }
    expect(await strings(map)).toEqual(await strings(map.iter()));
  });

  it("結合した列の flexIds と範囲外のズームは呼んだ時点で投げる", async () => {
    using map = await SpatialIdMap.open(timeUrl, "uint32");
    const merged = map.iter().timeInterval(calendar);
    // @ts-expect-error 結合した列の要素は FlexId ではない
    expect(() => merged.flexIds()).toThrow(TypeError);
    expect(() => map.iter().singleIdsAtZoom(99)).toThrow();
  });
});

describe("QueryPlan.bind の HTTP のマップ", () => {
  it("列挙型を名前で照合し、ReadAsync の Query にする", async () => {
    using map = await SpatialIdMap.open(url, ["high", "low"]);
    const query: Query<number, ReadAsync> = QueryPlan.input("risk", [
      "low",
      "high",
      "medium",
    ])
      .remapOr([["high", 10]], 0, "uint32")
      .bind({ risk: map });
    const out = await query.get(high);
    expect([...out].map(([, value]) => value)).toEqual([10]);
  });

  it("値の型が入力と合わないマップは結びつけない", async () => {
    using map = await SpatialIdMap.open(url, ["low", "high"]);
    expect(() => QueryPlan.input("risk", "uint8").bind({ risk: map })).toThrow(
      expect.objectContaining({
        info: expect.objectContaining({ kind: "TypeMismatch" }),
      }),
    );
    expect(() => QueryPlan.input("risk", ["low"]).bind({ risk: map })).toThrow(
      expect.objectContaining({
        info: expect.objectContaining({ kind: "TypeMismatch" }),
      }),
    );
  });
});
