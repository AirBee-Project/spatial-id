/**
 * {@link QueryPlanError} の種類。`kind` で判別する。
 *
 * @inline
 * @hidden
 */
export type QueryPlanErrorInfo =
  | {
      /** 木の形が正しくない、形式の版が違う、または値の型のない入力がある。 */
      kind: "InvalidPlan";
      /** 何が正しくないか。 */
      detail: string;
    }
  | {
      /** 演算・入力・出力の値の型が合わない。 */
      kind: "TypeMismatch";
      /** 何が合わないか。 */
      detail: string;
    }
  | {
      /** 入力源を結びつけていない入力がある。 */
      kind: "UnboundInput";
      /** 入力の名前。 */
      name: string;
    }
  | {
      /** 木にない名前の入力に、入力源を結びつけた。 */
      kind: "UnusedInput";
      /** 渡した名前。 */
      name: string;
    };

/** {@link QueryPlan} の読み込み・検証・入力源の結びつけで発生するエラー。 */
export class QueryPlanError extends Error {
  /** エラーの種類。 */
  public readonly info: QueryPlanErrorInfo;

  constructor(info: QueryPlanErrorInfo) {
    super(QueryPlanError.formatMessage(info));
    this.name = "QueryPlanError";
    this.info = info;
  }

  private static formatMessage(info: QueryPlanErrorInfo): string {
    switch (info.kind) {
      case "InvalidPlan":
        return `invalid query plan: ${info.detail}`;
      case "TypeMismatch":
        return `query plan type mismatch: ${info.detail}`;
      case "UnboundInput":
        return `unbound query input: ${info.name}`;
      case "UnusedInput":
        return `unused query input: ${info.name}`;
    }
  }
}
