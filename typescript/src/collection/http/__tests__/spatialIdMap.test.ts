/// <reference types="node" />

import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import { SingleId } from "../../../spatial-id/singleId.js";
import type { SpatialIdValue } from "../../mem/spatialIdMap.js";
import { SpatialIdMap } from "../spatialIdMap.js";

const high = SingleId.create(12, 0, 10, 20);
const low = SingleId.create(12, 0, 11, 20);

// risk.spi は Rust の #[derive(DiskValue)] #[disk_value(rename_all = "lowercase")] enum Risk { Low, High } で、
// high に High、low に Low を書いたファイル
const file = await readFile(new URL("./risk.spi", import.meta.url));

/** Range リクエストに 206 で応え、risk.spi を配るサーバー。 */
const server = createServer((request, response) => {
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

beforeAll(async () => {
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  url = `http://127.0.0.1:${port}/risk.spi`;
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
    expect(map.variants).toEqual(["low", "high"]);
  });

  it("値が文字列の enum で開ける", async () => {
    enum Risk {
      High = "high",
      Low = "low",
    }
    using map = await SpatialIdMap.open(url, Risk);
    expect(await valueAt(map, high)).toBe(Risk.High);
  });

  it("enum で開くと、名前を知らなくても読め、一覧を variants で得られる", async () => {
    using map = await SpatialIdMap.open(url, "enum");
    expect(map.variants).toEqual(["low", "high"]);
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
