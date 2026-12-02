import type { Item, StandardRow } from "../types";

/** 国家体测标准覆盖的年级(与种子数据一致) */
export const STANDARD_GRADES = [
  "一年级",
  "二年级",
  "三年级",
  "四年级",
  "五年级",
  "六年级",
  "初一",
  "初二",
  "初三",
  "高一",
  "高二",
  "高三",
];

export interface EvalResult {
  score: number;
  level: "优秀" | "良好" | "及格" | "不及格";
  hasStandard: boolean;
}

/**
 * 按《国家学生体质健康标准》计算单项标准分(含加分)。
 * - direction=up:成绩 >= 阈值得分,取最高档
 * - direction=down:成绩 <= 阈值得分,取最高档
 * - direction=range:区间型(如 BMI),在 [low, threshold] 区间内得分;
 *   low 为空表示 <=threshold,threshold 为空表示 >=low
 * - 超过 100 分档后按 bonus_interval 加分,上限 bonus_max(如跳绳每多2次加1分,上限20)
 * - 未达 10 分档计 0 分(不及格)
 */
export function evaluateScore(
  value: number | null,
  gender: string | null,
  grade: string | null,
  item: Item | undefined,
  standards: StandardRow[]
): EvalResult | null {
  if (value == null || !gender || !grade || !item) return null;
  const rows = standards.filter((s) => s.grade === grade && s.gender === gender);
  if (!rows.length) {
    return { score: 0, level: "不及格", hasStandard: false };
  }

  let hit: StandardRow | undefined;
  if (item.direction === "range") {
    // 区间型(如 BMI):按分数档降序找第一个满足条件的
    const sorted = [...rows].sort((a, b) => b.score - a.score);
    hit = sorted.find((r) => {
      const lo = r.low;
      const hi = r.threshold;
      if (lo != null && hi != null) return value >= lo - 1e-9 && value <= hi + 1e-9;
      if (lo == null && hi != null) return value <= hi + 1e-9; // 低体重等:<=上限
      if (lo != null && hi == null) return value >= lo - 1e-9; // 肥胖等:>=下限
      return false;
    });
  } else {
    hit = rows.find((r) =>
      item.direction === "down"
        ? value <= (r.threshold as number) + 1e-9
        : value >= (r.threshold as number) - 1e-9
    );
  }
  const base = hit ? hit.score : 0;

  let total = base;
  if (base >= 100 && item.bonus_interval && item.bonus_max) {
    const t100 = rows.find((r) => r.score === 100);
    if (t100) {
      const diff =
        item.direction === "down"
          ? (t100.threshold as number) - value
          : value - (t100.threshold as number);
      if (diff > 0) {
        total += Math.min(item.bonus_max, Math.floor(diff / item.bonus_interval));
      }
    }
  }
  const level = total >= 90 ? "优秀" : total >= 80 ? "良好" : total >= 60 ? "及格" : "不及格";
  return { score: total, level, hasStandard: true };
}
