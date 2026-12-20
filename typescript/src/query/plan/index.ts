/**
 * 入力源から切り離した、クエリの演算の木。
 *
 * {@link QueryPlan} は入力を名前と値の型だけで持つので、JSON に保存したり、{@link QueryPlan.node} で木を辿って表示したりできる。
 * 評価するときは {@link QueryPlan.bind} で入力源を結びつけて {@link query!Query} にする。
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
 * 検証に失敗すると {@link QueryPlanError} を投げる。`info.kind` で種類を判別できる。
 *
 * @disableGroups
 * @sortStrategy documents-first
 * @module
 */

// biome-ignore assist/source/organizeImports: @sortStrategy documents-first はドキュメント以外を並べ替えないので、docs はこの export の順に並ぶ
export { QueryPlan, type QueryPlanJson, type QueryPlanNode } from "./plan.js";
export { QueryPlanError, type QueryPlanErrorInfo } from "./error.js";
