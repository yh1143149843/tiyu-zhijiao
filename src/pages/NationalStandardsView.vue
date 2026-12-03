<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { NButton, NSelect, NSpace, NTag, NSpin, useMessage } from "naive-ui";
import { api } from "../api";
import { STANDARD_GRADES } from "../utils/standard";
import type { Item, StandardRow } from "../types";
const items = ref<Item[]>([]);
const message = useMessage();
onMounted(async () => {
  try { items.value = await api.listItems(); await loadAllStandards(); }
  catch (error) { message.error(String(error)); }
});
// ---------- 标准总表(官方样式:等级/得分为行,各项目男/女为列) ----------
const SCORE_LEVELS: { level: string; scores: number[]; color: string }[] = [
  { level: "优秀", scores: [100, 95, 90], color: "#35705A" },
  { level: "良好", scores: [85, 80], color: "#4F6B9A" },
  { level: "及格", scores: [78, 76, 74, 72, 70, 68, 66, 64, 62, 60], color: "#9A6A2F" },
  { level: "不及格", scores: [50, 40, 30, 20, 10], color: "#A14E50" },
];
const tableGrade = ref<string>(STANDARD_GRADES[0]);
const stdByItem = ref<Record<number, StandardRow[]>>({});
const tableLoading = ref(false);
const tableLoaded = ref(false);

async function loadAllStandards() {
  if (tableLoaded.value) return;
  tableLoading.value = true;
  try {
    const map: Record<number, StandardRow[]> = {};
    for (const it of items.value) {
      map[it.id] = await api.listStandards(it.id);
    }
    stdByItem.value = map;
    tableLoaded.value = true;
  } catch (e) {
    message.error(String(e));
  } finally {
    tableLoading.value = false;
  }
}

interface TableRow {
  score: number;
  level: string;
  levelColor: string;
  cells: Record<string, StandardRow | null>; // `${itemId}_${gender}` -> 标准行
}

const tableRows = computed<TableRow[]>(() => {
  const rows: TableRow[] = [];
  for (const group of SCORE_LEVELS) {
    for (const score of group.scores) {
      const cells: Record<string, StandardRow | null> = {};
      for (const it of items.value) {
        for (const g of ["男", "女"] as const) {
          const hit = (stdByItem.value[it.id] ?? []).find(
            (s) => s.grade === tableGrade.value && s.gender === g && s.score === score
          );
          cells[`${it.id}_${g}`] = hit ?? null;
        }
      }
      rows.push({ score, level: group.level, levelColor: group.color, cells });
    }
  }
  return rows;
});

/**
 * 国家体测"该年级/该性别不测"规则(依据《国家学生体质健康标准(2014年修订)》)
 * 返回 true 表示此项国家规定该年级该性别不测试,总表显示"不测"而非"—"。
 */
function isNotTested(it: Item, gender: string): boolean {
  const idx = STANDARD_GRADES.indexOf(tableGrade.value);
  if (idx < 0) return false;
  const isPrimary = idx <= 5; // 一~六年级
  const isJuniorHigh = idx >= 6 && idx <= 8; // 初一~初三
  const isSeniorHigh = idx >= 9 && idx <= 11; // 高一~高三
  const gradeNo = idx + 1; // 1~12
  switch (it.name) {
    case "1分钟跳绳":
      return !isPrimary; // 仅小学一~六年级测试
    case "立定跳远":
      return isPrimary; // 仅初中、高中测试
    case "1分钟仰卧起坐":
      if (isPrimary) return gradeNo < 3; // 小学三~六年级测试(一、二年级不测)
      return gender === "男"; // 初中、高中仅女生测试(男生测引体向上)
    case "引体向上":
      return isPrimary || gender === "女"; // 初中、高中仅男生测试
    case "50米×8往返跑":
      return !(gradeNo === 5 || gradeNo === 6); // 仅小学五、六年级测试
    case "800米跑":
      return !(isJuniorHigh || isSeniorHigh) || gender === "男"; // 初中、高中仅女生测试
    case "1000米跑":
      return !(isJuniorHigh || isSeniorHigh) || gender === "女"; // 初中、高中仅男生测试
    default:
      return false; // BMI / 肺活量 / 50米跑 / 坐位体前屈:各年级男女均测
  }
}

/** 区间型显示 下限~上限;单侧档显示 ≤x / ≥x;国家不测显示"不测";双值项目(视力)显示"无标准" */
function cellText(it: Item, g: string, row: TableRow): string {
  if (it.multi_value === 1) return "无标准";
  if (isNotTested(it, g)) return "不测";
  const s = row.cells[`${it.id}_${g}`];
  if (!s) return "—";
  if (it.direction === "range") {
    if (s.low != null && s.threshold != null) return `${s.low}~${s.threshold}`;
    if (s.low == null && s.threshold != null) return `≤${s.threshold}`;
    if (s.low != null && s.threshold == null) return `≥${s.low}`;
    return "—";
  }
  return String(s.threshold);
}

const exporting = ref(false);
const hasGradeData = computed(() => tableRows.value.some(row => Object.values(row.cells).some(Boolean)));

async function downloadGrade() {
  if (exporting.value || !hasGradeData.value) return;
  const grade = tableGrade.value;
  const header = ["年级", "等级", "单项得分", ...items.value.flatMap(it =>
    ["男", "女"].map(g => `${it.name}（${[g, it.unit].filter(Boolean).join("，")}）`)
  )];
  const records = tableRows.value.map(row => [
    grade, row.level, String(row.score),
    ...items.value.flatMap(it => ["男", "女"].map(g => cellText(it, g, row))),
  ]);
  const csv = [header, ...records].map(record => record.map(value =>
    '"' + (/^[=+@\-]/.test(value) ? "'" : "") + value.replaceAll('"', '""') + '"'
  ).join(",")).join("\r\n");
  exporting.value = true;
  try {
    const saved = await api.saveTextFile(csv, `国家体育标准-${grade}.csv`);
    if (saved) message.success(`已保存${grade}标准`);
  } catch (error) {
    if (!String(error).includes("取消")) message.error(String(error));
  } finally {
    exporting.value = false;
  }
}

/** 总表单元格文字颜色:不测/—/无标准 用浅灰弱化 */
function cellColor(it: Item, g: string, row: TableRow): string {
  const t = cellText(it, g, row);
  if (t === "不测" || t === "无标准") return "#a8a8a8";
  if (t === "—") return "#c4c4c4";
  return "#1A1B1C";
}

</script>
<template>
<div>
<h2 style="margin-top:0">国家体育标准</h2>
<n-spin :show="tableLoading">

        <n-space align="center" style="margin-bottom: 12px">
          <n-select
            v-model:value="tableGrade"
            :options="STANDARD_GRADES.map((g) => ({ label: g, value: g }))"
            style="width: 140px"
            @update:value="loadAllStandards"
          />
          <n-button :disabled="tableLoading || !hasGradeData" :loading="exporting" @click="downloadGrade">下载{{ tableGrade }}标准（CSV）</n-button>
          <n-tag size="small" :bordered="false">《国家学生体质健康标准(2014年修订)》</n-tag>
          <span style="color: #5f6670; font-size: 12px">
            达标线可直接在「项目库 → 评分标准」中微调;总表仅展示
          </span>
        </n-space>

        <div style="overflow: auto; max-height: 62vh; border: 1px solid #e4e3dd; border-radius: 6px">
          <table style="border-collapse: collapse; width: 100%; min-width: 860px; font-size: 13px">
            <thead>
              <tr style="background: #f7f7f5">
                <th style="padding: 8px 10px; border: 1px solid #e4e3dd; text-align: center; width: 70px">等级</th>
                <th style="padding: 8px 10px; border: 1px solid #e4e3dd; text-align: center; width: 76px">单项得分</th>
                <template v-for="it in items" :key="it.id">
                  <th
                    :colspan="2"
                    style="padding: 6px 8px; border: 1px solid #e4e3dd; text-align: center; min-width: 108px"
                  >
                    {{ it.name }}<span style="color: #5f6670; font-weight: 400"> ({{ it.unit ?? "" }})</span>
                  </th>
                </template>
              </tr>
              <tr style="background: #fafaf9">
                <th style="padding: 4px; border: 1px solid #e4e3dd"></th>
                <th style="padding: 4px; border: 1px solid #e4e3dd"></th>
                <template v-for="it in items" :key="it.id">
                  <th style="padding: 4px; border: 1px solid #e4e3dd; text-align: center; color: #35705a; font-weight: 500">男</th>
                  <th style="padding: 4px; border: 1px solid #e4e3dd; text-align: center; color: #9a6a9a; font-weight: 500">女</th>
                </template>
              </tr>
            </thead>
            <tbody>
              <template v-for="row in tableRows" :key="row.score">
                <tr>
                  <td
                    v-if="row.score === 100 || row.score === 85 || row.score === 78 || row.score === 50"
                    :rowspan="row.score === 100 ? 3 : row.score === 85 ? 2 : row.score === 78 ? 10 : 5"
                    :style="{
                      padding: '8px 10px',
                      border: '1px solid #e4e3dd',
                      textAlign: 'center',
                      color: row.levelColor,
                      fontWeight: 600,
                    }"
                  >
                    {{ row.level }}
                  </td>
                  <td style="padding: 6px 10px; border: 1px solid #e4e3dd; text-align: center; font-weight: 600">
                    {{ row.score }}
                  </td>
                  <template v-for="it in items" :key="it.id">
                    <td style="padding: 6px 8px; border: 1px solid #e4e3dd; text-align: center" :style="{ color: cellColor(it, '男', row) }">
                      {{ cellText(it, "男", row) }}
                    </td>
                    <td style="padding: 6px 8px; border: 1px solid #e4e3dd; text-align: center" :style="{ color: cellColor(it, '女', row) }">
                      {{ cellText(it, "女", row) }}
                    </td>
                  </template>
                </tr>
              </template>
            </tbody>
          </table>
        </div>
        <div style="margin-top: 8px; font-size: 12px; color: #5f6670; line-height: 1.7">
          图例:<span style="color: #a8a8a8">不测</span> = 按《国家学生体质健康标准》该年级/该性别不测试此项
          (例如:初中高中男生测引体向上、女生测仰卧起坐;小学不测立定跳远、800米、1000米;一、二年级不测仰卧起坐);
          <span style="color: #c4c4c4">—</span> = 暂无该档标准数据,可到「项目库 → 评分标准」中补充;
          总表只读,达标线修改请在「项目库 → 评分标准」中进行。
        </div>
      </n-spin>
</div>
</template>
