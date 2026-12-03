<script setup lang="ts">
import { computed, h, onMounted, onUnmounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  NAlert,
  NButton,
  NCheckbox,
  NDataTable,
  NDatePicker,
  NForm,
  NFormItem,
  NInput,
  NInputNumber,
  NModal,
  NSelect,
  NSpace,
  NTabPane,
  NTabs,
  NTag,
  NEmpty,
  useMessage,
  type DataTableColumns,
} from "naive-ui";
import { rosterScoreNames } from "../utils/rosterScores";
import type { Student } from "../types";
import { api } from "../api";
import { useAppStore } from "../stores/app";
import { evaluateScore, STANDARD_GRADES } from "../utils/standard";
import type {
  ClassItem,
  ClassScoreRow,
  Item,
  ScoreRecord,
  ScoreParseRow,
  ScoreSheetRow,
  StandardRow,
  ClassSheetAllRow,
} from "../types";
import TrendChart from "../components/TrendChart.vue";

const route = useRoute();
const router = useRouter();
const message = useMessage();
const store = useAppStore();

// ---------- 通用 ----------
const classes = ref<ClassItem[]>([]);
const items = ref<Item[]>([]);
const classId = ref<number | null>(
  store.selectedClassId ?? (route.query.classId ? Number(route.query.classId) : null)
);
const itemId = ref<number | null>(store.selectedItemId);
const standards = ref<StandardRow[]>([]);
/** 全部项目的标准(透视表用) */
const allStandards = ref<Map<number, StandardRow[]>>(new Map());

watch(classId, (v) => (store.selectedClassId = v));
watch(itemId, (v) => (store.selectedItemId = v));

function fmtDate(ts: number): string {
  const d = new Date(ts);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

const classOptions = () => classes.value.map((c) => ({ label: `${c.name}`, value: c.id }));
const itemOptions = () =>
  items.value
    .filter((i) => i.enabled !== 0)
    .map((i) => ({ label: i.name + (i.unit ? ` (${i.unit})` : ""), value: i.id }));

/** 启用中的项目(成绩录入/成绩单/趋势只显示这些) */
const enabledItems = computed(() => items.value.filter((i) => i.enabled !== 0));

const selectedClass = computed(() => classes.value.find((c) => c.id === classId.value));
const selectedItem = computed(() => items.value.find((i) => i.id === itemId.value));
const classGrade = computed(() => selectedClass.value?.grade ?? null);

/** 某学生按国家体测标准的得分(无标准/缺年级/缺性别时为空) */
function evalFor(row: ScoreSheetRow) {
  const r = evaluateScore(
    row.value ?? null,
    row.gender ?? null,
    classGrade.value,
    selectedItem.value,
    standards.value
  );
  if (!r) return null;
  return r;
}

async function loadStandards() {
  if (!itemId.value) return;
  standards.value = await api.listStandards(itemId.value).catch(() => []);
}

/** 加载全部项目的标准(班级成绩单透视表用) */
async function loadAllStandards() {
  const map = new Map<number, StandardRow[]>();
  const list = await Promise.all(items.value.map((i) => api.listStandards(i.id).catch(() => [])));
  items.value.forEach((i, idx) => map.set(i.id, list[idx] ?? []));
  allStandards.value = map;
}

watch(itemId, loadStandards);

// ---------- 标签1:成绩录入 ----------
const entryDateTs = ref<number>(Date.now());
/** 测试轮次:第1次、第2次… */
const entryRound = ref<number>(1);
const sheet = ref<ScoreSheetRow[]>([]);
const sheetLoading = ref(false);
const entryStudents = ref<Record<number, Student>>({});
const otherResults = ref<Record<number, Record<number, number | null>>>({});
let sheetRequest = 0;
const rosterItems = computed(() => rosterScoreNames.map(names => ({
  name: names[0],
  item: names.map(name => items.value.find(item => item.name === name)).find(Boolean),
})));
/** 录入值:双值项目(视力)存 {v1:左眼, v2:右眼},单值项目用 v1 */
const editingValues = ref<Record<number, { v1: number | null; v2: number | null }>>({});
/** 标准分等级筛选:all=全部 */
const filterLevel = ref<"all" | "优秀" | "良好" | "及格" | "不及格" | "无标准" | "未录入">("all");

async function loadSheet() {
  if (!classId.value || !itemId.value) return;
  const request = ++sheetRequest;
  const cls = classId.value;
  const selected = itemId.value;
  const date = fmtDate(entryDateTs.value);
  const round = entryRound.value;
  sheetLoading.value = true;
  try {
    const [rows, students, results] = await Promise.all([
      api.listClassSheet(cls, selected, date, round),
      api.listStudents(cls),
      Promise.all(rosterItems.value.filter(({ item }) => item && item.id !== selected).map(async ({ item }) => {
        const data = await api.listClassSheet(cls, item!.id, date, round);
        return [item!.id, Object.fromEntries(data.map(row => [row.student_id, row.value]))] as const;
      })),
    ]);
    if (request !== sheetRequest) return;
    entryStudents.value = Object.fromEntries(students.map(student => [student.id, student]));
    const rank = new Map(students.map((student, i) => [student.id, i]));
    sheet.value = [...rows].sort((a, b) => (rank.get(a.student_id) ?? 0) - (rank.get(b.student_id) ?? 0));
    otherResults.value = Object.fromEntries(results);
    editingValues.value = Object.fromEntries(rows.map(row => [row.student_id, { v1: row.value, v2: row.value2 ?? null }]));
  } catch (e) {
    if (request === sheetRequest) message.error(String(e));
  } finally {
    if (request === sheetRequest) sheetLoading.value = false;
  }
}

/** 按标准分等级筛选后的录入表格 */
const filteredSheet = computed(() => {
  if (filterLevel.value === "all") return sheet.value;
  return sheet.value.filter((r) => {
    const ev = evalFor(r);
    if (filterLevel.value === "未录入") return r.value == null;
    if (filterLevel.value === "无标准") return ev != null && !ev.hasStandard;
    if (filterLevel.value === "不及格") return ev != null && ev.hasStandard && ev.level === "不及格";
    return ev != null && ev.hasStandard && ev.level === filterLevel.value;
  });
});

async function saveAll() {
  if (!classId.value || !itemId.value) {
    message.warning("请选择班级和项目");
    return;
  }
  const multi = selectedItem.value?.multi_value === 1;
  const date = fmtDate(entryDateTs.value);
  const entries = sheet.value
    .filter((r) => {
      const e = editingValues.value[r.student_id];
      return e && (e.v1 != null || (multi && e.v2 != null));
    })
    .map((r) => {
      const e = editingValues.value[r.student_id];
      return {
        student_id: r.student_id,
        item_id: itemId.value as number,
        score_date: date,
        value: e.v1 ?? e.v2 ?? 0,
        value2: multi ? e.v2 : null,
        note: "",
        round: entryRound.value,
      };
    });
  if (!entries.length) {
    message.warning("还没有录入任何成绩");
    return;
  }
  try {
    const n = await api.saveScores(entries);
    message.success(`已保存 ${n} 条成绩(同一日期同一轮次重复录入自动覆盖)`);
    await loadSheet();
  } catch (e) {
    message.error(String(e));
  }
}

const entryColumns = computed<DataTableColumns<ScoreSheetRow>>(() => {
  const base: DataTableColumns<ScoreSheetRow> = [
    { title: "序号", key: "index", width: 65, render: row => sheet.value.indexOf(row) + 1 },
    { title: "姓名", key: "student_name", width: 105 },
    { title: "性别", key: "gender", width: 65 },
    { title: "身份证号码", key: "identity_number", width: 135, render(row) {
      const value = entryStudents.value[row.student_id]?.identity_number;
      return value ? `••••••${value.slice(-4)}` : "—";
    } },
    { title: "身高 (cm)", key: "height_cm", width: 90, render: row => entryStudents.value[row.student_id]?.height_cm ?? "—" },
    { title: "体重 (kg)", key: "weight_kg", width: 90, render: row => entryStudents.value[row.student_id]?.weight_kg ?? "—" },
  ];
  function entryValue(row: ScoreSheetRow) {
    const e = editingValues.value[row.student_id] ?? { v1: null, v2: null };
    return h(NInputNumber, {
      value: e.v1,
      "onUpdate:value": (v: number | null) => { editingValues.value[row.student_id] = { v1: v, v2: null }; },
      placeholder: "输入成绩", size: "small", clearable: true, min: 0,
    });
  }
  const cols: DataTableColumns<ScoreSheetRow> = [...base, ...rosterItems.value.map(({ name, item }) => ({
    title: name, key: name, width: 124,
    render: (row: ScoreSheetRow) => item && item.id === itemId.value
      ? entryValue(row) : item ? otherResults.value[item.id]?.[row.student_id] ?? "—" : "—",
  }))];
  if (selectedItem.value?.multi_value === 1) {
    // 视力等双值项目:左眼 / 右眼两个独立列,方便看清
    cols.push(
      {
        title: "左眼",
        key: "v1",
        width: 120,
        render(row) {
          const e = editingValues.value[row.student_id] ?? { v1: null, v2: null };
          return h(NInputNumber, {
            value: e.v1,
            "onUpdate:value": (v: number | null) => {
              editingValues.value[row.student_id] = { v1: v, v2: e.v2 };
            },
            placeholder: "如 5.0",
            style: "width: 100px",
            clearable: true,
            min: 0,
            max: 10,
            step: 0.1,
          });
        },
      },
      {
        title: "右眼",
        key: "v2",
        width: 120,
        render(row) {
          const e = editingValues.value[row.student_id] ?? { v1: null, v2: null };
          return h(NInputNumber, {
            value: e.v2,
            "onUpdate:value": (v: number | null) => {
              editingValues.value[row.student_id] = { v1: e.v1, v2: v };
            },
            placeholder: "如 5.0",
            style: "width: 100px",
            clearable: true,
            min: 0,
            max: 10,
            step: 0.1,
          });
        },
      }
    );
  } else if (selectedItem.value && !rosterItems.value.some(({ item }) => item?.id === itemId.value)) {
    cols.push({ title: selectedItem.value.name, key: "selected-score", width: 135, render: entryValue });
  }
  return cols;
});

// ---------- 批量粘贴成绩 ----------
const showPasteDlg = ref(false);
const pasteText = ref("");

async function doPaste() {
  if (!classId.value || !itemId.value) {
    message.warning("请选择班级和项目");
    return;
  }
  const lines = pasteText.value
    .split(/\r?\n/)
    .map((l) => l.trim())
    .filter((l) => l.length > 0);
  if (!lines.length) {
    message.warning("粘贴内容为空");
    return;
  }
  // 解析:每行 学号 成绩(可带姓名/备注,成绩取最后一个数字;视力等双值项目取最后两个数=左眼/右眼)
  const multi = selectedItem.value?.multi_value === 1;
  type Parsed = { student_no: string; value: number; value2?: number | null };
  const parsed: Parsed[] = [];
  let bad = 0;
  for (const line of lines) {
    const tokens = line.split(/[\s,，、\t|]+/).filter((t) => t.length > 0);
    if (tokens.length < 2) {
      bad++;
      continue;
    }
    const nums: number[] = [];
    for (const t of tokens) {
      const n = Number(t);
      if (!Number.isNaN(n) && t.trim() !== "") nums.push(n);
      else {
        const t2 = t.replace(/['’"]/g, ":").replace(/分/g, ":").replace(/秒/g, "");
        const parts = t2.split(":");
        if (parts.length === 2) {
          const m = Number(parts[0]);
          const s = Number(parts[1]);
          if (!Number.isNaN(m) && !Number.isNaN(s) && s >= 0 && s < 60) nums.push(m * 60 + s);
        }
      }
    }
    if (nums.length < (multi ? 2 : 1)) {
      bad++;
      continue;
    }
    // 学号 = 第一个 token(纯数字)
    const noTok = tokens.find((t) => /^\d+$/.test(t));
    if (!noTok) {
      bad++;
      continue;
    }
    if (multi) {
      // 左眼 = 倒数第二个数,右眼 = 最后一个数
      parsed.push({ student_no: noTok, value: nums[nums.length - 2], value2: nums[nums.length - 1] });
    } else {
      parsed.push({ student_no: noTok, value: nums[nums.length - 1] });
    }
  }
  if (!parsed.length) {
    message.warning(`没有解析出可用的行,请按「学号 ${multi ? "左眼 右眼" : "成绩"}」每行一条粘贴`);
    return;
  }
  // 学号 -> student_id 映射
  const students = await api.listStudents(classId.value);
  const noMap = new Map<string, number>();
  for (const s of students) {
    if (s.student_no) noMap.set(s.student_no, s.id);
  }
  const date = fmtDate(entryDateTs.value);
  const entries = parsed
    .filter((p) => noMap.has(p.student_no))
    .map((p) => ({
      student_id: noMap.get(p.student_no) as number,
      item_id: itemId.value as number,
      score_date: date,
      value: p.value,
      value2: multi ? p.value2 ?? null : null,
      note: "",
      round: entryRound.value,
    }));
  const missing = parsed.length - entries.length;
  try {
    const n = await api.saveScores(entries);
    message.success(`粘贴导入完成:保存 ${n} 条${missing ? `,${missing} 行学号未找到已跳过` : ""}`);
    showPasteDlg.value = false;
    pasteText.value = "";
    await loadSheet();
  } catch (e) {
    message.error(String(e));
  }
}

// ---------- 成绩文档导入(拖拽/选择 → 预览 → 确认) ----------
const csvBusy = ref(false);
const dragOver = ref(false);
let unlistenDrag: (() => void) | undefined;

// 导入设置弹窗(班级/项目/日期/轮次)
const showImportDlg = ref(false);
const pendingImportPath = ref("");
const importDlgDate = ref<number>(Date.now());
const importDlgRound = ref<number>(1);

// 成绩预览编辑弹窗
const showPreviewDlg = ref(false);
interface PreviewRow extends ScoreParseRow {
  _key: number;
}
const previewRows = ref<PreviewRow[]>([]);
const previewSelected = ref<Set<number>>(new Set());

const previewColumns: DataTableColumns<PreviewRow> = [
  {
    title: "导入",
    key: "pick",
    width: 52,
    render(row) {
      return h(NCheckbox, {
        checked: previewSelected.value.has(row._key),
        disabled: !row.ok,
        "onUpdate:checked": (v: boolean) => {
          if (v) previewSelected.value.add(row._key);
          else previewSelected.value.delete(row._key);
          previewSelected.value = new Set(previewSelected.value);
        },
      });
    },
  },
  { title: "学号", key: "student_no", width: 110 },
  {
    title: "姓名",
    key: "student_name",
    minWidth: 90,
    render(row) {
      return row.student_name ?? (row.ok ? "—" : h("span", { style: "color:#d03050" }, "未找到"));
    },
  },
  { title: "性别", key: "gender", width: 60 },
  {
    title: "成绩",
    key: "value",
    width: 150,
    render(row) {
      return h(NInputNumber, {
        value: row.value,
        size: "small",
        style: "width: 120px",
        min: 0,
        "onUpdate:value": (v: number | null) => {
          if (v != null) row.value = v;
        },
      });
    },
  },
  {
    title: "备注",
    key: "note",
    minWidth: 140,
    render(row) {
      return h(NInput, {
        value: row.note ?? "",
        size: "small",
        placeholder: "选填",
        "onUpdate:value": (v: string) => {
          row.note = v || null;
        },
      });
    },
  },
  {
    title: "状态",
    key: "status",
    width: 150,
    render(row) {
      return row.ok
        ? h(NTag, { size: "small", type: "success", bordered: false }, { default: () => "可导入" })
        : h(
            NTag,
            { size: "small", type: "error", bordered: false },
            { default: () => row.reason ?? "无法识别" }
          );
    },
  },
];

function toggleAllPreview(checked: boolean) {
  const next = new Set<number>();
  if (checked) {
    previewRows.value.forEach((r) => {
      if (r.ok) next.add(r._key);
    });
  }
  previewSelected.value = next;
}

function removeSelectedPreview() {
  previewRows.value = previewRows.value.filter((r) => !previewSelected.value.has(r._key));
  previewSelected.value = new Set();
  message.info("已移除选中的行");
}

async function doImportPreview() {
  if (!classId.value || !itemId.value) {
    message.warning("请选择班级和项目");
    return;
  }
  const rows = previewRows.value
    .filter((r) => r.ok && previewSelected.value.has(r._key))
    .map((r) => ({ student_no: r.student_no, value: r.value, note: r.note }));
  if (!rows.length) {
    message.warning("请至少勾选一行可导入的成绩");
    return;
  }
  csvBusy.value = true;
  try {
    const r = await api.importScoresRows(
      classId.value,
      itemId.value,
      fmtDate(importDlgDate.value),
      rows,
      importDlgRound.value
    );
    message.success(r.message);
    showPreviewDlg.value = false;
    await loadSheet();
  } catch (e) {
    message.error(String(e));
  } finally {
    csvBusy.value = false;
  }
}

/** 完成文件导入:先解析为预览行,再打开编辑确认弹窗 */
async function doImportFile() {
  const path = pendingImportPath.value;
  if (!path) return;
  if (!classId.value || !itemId.value) {
    message.warning("请选择班级和项目");
    return;
  }
  csvBusy.value = true;
  try {
    const rows = await api.parseScoresFile(classId.value, path);
    if (!rows.length) {
      message.warning("文档中没有解析出「学号+成绩」的数据行");
      return;
    }
    previewRows.value = rows.map((r, i) => ({ ...r, _key: i }));
    toggleAllPreview(true);
    showPreviewDlg.value = true;
  } catch (e) {
    message.error(String(e));
  } finally {
    csvBusy.value = false;
  }
}

function goCreateClass() {
  showImportDlg.value = false;
  router.push("/classes");
}

/**
 * 拖入/选择成绩文件后的统一入口:
 * 班级与项目都已就绪 → 解析预览;否则先弹设置窗口选班级/项目/日期。
 */
function prepareImport(path: string) {
  pendingImportPath.value = path;
  importDlgDate.value = entryDateTs.value;
  importDlgRound.value = entryRound.value;
  if (!classId.value && classes.value.length) classId.value = classes.value[0].id;
  if (!itemId.value && items.value.length) itemId.value = items.value[0].id;
  if (classId.value && itemId.value) {
    doImportFile();
  } else {
    showImportDlg.value = true;
  }
}

/** 点击拖拽区域:弹出文件选择框 */
async function pickAndImport() {
  csvBusy.value = true;
  try {
    const p = await api.pickImportFile();
    if (p == null) {
      message.info("已取消导入");
      return;
    }
    prepareImport(p);
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消导入") : message.error(msg);
  } finally {
    csvBusy.value = false;
  }
}

async function exportScores() {
  if (!classId.value || !itemId.value) return;
  csvBusy.value = true;
  try {
    const s = await api.exportScoresCsv(
      classId.value,
      itemId.value,
      fmtDate(entryDateTs.value),
      entryRound.value
    );
    message.success(s);
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消导出") : message.error(msg);
  } finally {
    csvBusy.value = false;
  }
}

// ---------- 标签2:班级成绩单(全项目透视表) ----------
const sheetAll = ref<ClassSheetAllRow[]>([]);
const sheetAllLoading = ref(false);
/** 成绩单轮次:null=每个项目取最近一次;数字=只看第N次 */
const sheetRound = ref<number | null>(null);

async function loadSheetAll() {
  if (!classId.value) return;
  sheetAllLoading.value = true;
  try {
    sheetAll.value = await api.listClassSheetAll(classId.value, sheetRound.value);
    if (!allStandards.value.size) await loadAllStandards();
  } catch (e) {
    message.error(String(e));
  } finally {
    sheetAllLoading.value = false;
  }
}

/** 透视表行:学生信息 + 每项目 {value, value2, note, date} */
interface PivotRow {
  student_id: number;
  student_no: string | null;
  student_name: string;
  gender: string | null;
  cells: Record<
    number,
    { value: number | null; value2: number | null; note: string | null; date: string | null }
  >;
}

const pivotRows = computed<PivotRow[]>(() => {
  const map = new Map<number, PivotRow>();
  for (const r of sheetAll.value) {
    let row = map.get(r.student_id);
    if (!row) {
      row = {
        student_id: r.student_id,
        student_no: r.student_no,
        student_name: r.student_name,
        gender: r.gender,
        cells: {},
      };
      map.set(r.student_id, row);
    }
    row.cells[r.item_id] = { value: r.value, value2: r.value2 ?? null, note: r.note, date: r.score_date };
  }
  return [...map.values()];
});

// 成绩单筛选:项目(全部/指定)+ 标准分等级(全部/优秀/良好/及格/不及格/未录入)
const sheetFilterItemId = ref<number | null>(null);
const sheetFilterLevel = ref<"all" | "优秀" | "良好" | "及格" | "不及格" | "未录入">("all");

/** 按筛选条件过滤后的成绩单行 */
const filteredPivotRows = computed<PivotRow[]>(() => {
  if (sheetFilterLevel.value === "all" && sheetFilterItemId.value == null) return pivotRows.value;
  return pivotRows.value.filter((row) => {
    // 指定项目:只看该项目是否达到等级
    if (sheetFilterItemId.value != null) {
      const item = enabledItems.value.find((i) => i.id === sheetFilterItemId.value);
      const cell = item ? row.cells[item.id] : undefined;
      if (sheetFilterLevel.value === "未录入") return !cell || cell.value == null;
      if (!cell || cell.value == null) return false;
      const ev = item ? pivotEval(cell, item, row.gender) : null;
      return ev != null && typeof ev === "object" && ev.level === sheetFilterLevel.value;
    }
    // 全部项目:任一启用项目达到等级;未录入=所有项目都没有成绩
    if (sheetFilterLevel.value === "未录入") {
      return enabledItems.value.every((it) => !row.cells[it.id] || row.cells[it.id].value == null);
    }
    return enabledItems.value.some((it) => {
      const cell = row.cells[it.id];
      if (!cell || cell.value == null) return false;
      const ev = pivotEval(cell, it, row.gender);
      return ev != null && typeof ev === "object" && ev.level === sheetFilterLevel.value;
    });
  });
});

/** 透视表某格的标准分:返回 {score,level} | 原因文案 | null(无成绩);双值项目(视力)无评分标准 */
function pivotEval(
  cell: { value: number | null } | undefined,
  item: Item,
  gender: string | null
): { score: number; level: string } | string | null {
  if (!cell || cell.value == null) return null;
  if (item.multi_value === 1) return "无标准";
  if (!gender) return "缺性别";
  if (!classGrade.value || !STANDARD_GRADES.includes(classGrade.value)) return "缺年级";
  const std = allStandards.value.get(item.id) ?? [];
  const r = evaluateScore(cell.value, gender, classGrade.value, item, std);
  if (!r) return "无档";
  return { score: r.score, level: r.level };
}

/** 双值项目(视力)成绩显示"左/右",单值项目直接显示 */
function fmtMultiValue(item: Item, cell: { value: number | null; value2: number | null } | undefined): string {
  if (!cell || cell.value == null) return "";
  if (item.multi_value === 1) return `${cell.value}${cell.value2 != null ? "/" + cell.value2 : ""}`;
  return String(cell.value);
}

function fmtValue(item: Item, value: number): string {
  if (item.unit === "秒" || item.name.includes("跑") || item.name.includes("往返") || item.name.includes("肺活量")) {
    return String(value);
  }
  return String(value);
}

// ---------- 标签3:进步趋势 ----------
const studentsMap = ref<Record<number, string>>({});
const trendStudentId = ref<number | null>(null);
const history = ref<ScoreRecord[]>([]);
const historyLoading = ref(false);

async function loadStudentsForTrend() {
  if (!classId.value) return;
  try {
    const list = await api.listStudents(classId.value);
    studentsMap.value = Object.fromEntries(list.map((s) => [s.id, s.name]));
    if (list.length && (trendStudentId.value == null || !studentsMap.value[trendStudentId.value])) {
      trendStudentId.value = list[0].id;
    } else if (!list.length) {
      trendStudentId.value = null;
    }
  } catch (e) {
    message.error(String(e));
  }
}

async function loadHistory() {
  if (!trendStudentId.value || !itemId.value) {
    history.value = [];
    return;
  }
  historyLoading.value = true;
  try {
    history.value = await api.listStudentHistory(trendStudentId.value, itemId.value);
  } catch (e) {
    message.error(String(e));
  } finally {
    historyLoading.value = false;
  }
}

const historyColumns: DataTableColumns<ScoreRecord> = [
  { title: "日期", key: "score_date", width: 120 },
  {
    title: "测试",
    key: "round",
    width: 90,
    render(row) {
      return `第${row.round}次`;
    },
  },
  { title: "成绩", key: "value", width: 110 },
  { title: "备注", key: "note", minWidth: 120 },
];

/** 趋势轮次筛选:null=全部测试;数字=只看第N次 */
const trendRound = ref<number | null>(null);

const filteredHistory = computed(() =>
  trendRound.value == null ? history.value : history.value.filter((s) => s.round === trendRound.value)
);

// ---------- 标签4:班级进步趋势 ----------
const classTrendItemId = ref<number | null>(null);
const classTrendData = ref<ClassScoreRow[]>([]);
const classTrendLoading = ref(false);

async function loadClassTrend() {
  if (!classId.value || !classTrendItemId.value) {
    classTrendData.value = [];
    return;
  }
  classTrendLoading.value = true;
  try {
    if (!allStandards.value.size) await loadAllStandards();
    classTrendData.value = await api.listClassScores(classId.value, classTrendItemId.value);
  } catch (e) {
    message.error(String(e));
  } finally {
    classTrendLoading.value = false;
  }
}

/** 班级某项目某次测试的聚合(仅统计能算出标准分的学生) */
interface ClassTrendPoint {
  date: string;
  round: number;
  count: number;
  avg: number;
  excellent: number;
  good: number;
  pass: number;
  fail: number;
}

const classTrendPoints = computed<ClassTrendPoint[]>(() => {
  const item = items.value.find((i) => i.id === classTrendItemId.value);
  if (!item) return [];
  const std = allStandards.value.get(item.id) ?? [];
  const groups = new Map<string, { date: string; round: number; scores: number[]; excellent: number; good: number; pass: number; fail: number }>();
  for (const r of classTrendData.value) {
    if (!r.gender || !classGrade.value || !STANDARD_GRADES.includes(classGrade.value)) continue;
    const ev = evaluateScore(r.value, r.gender, classGrade.value, item, std);
    if (!ev) continue;
    const key = `${r.score_date}#${r.round}`;
    let g = groups.get(key);
    if (!g) {
      g = { date: r.score_date, round: r.round, scores: [], excellent: 0, good: 0, pass: 0, fail: 0 };
      groups.set(key, g);
    }
    g.scores.push(ev.score);
    if (ev.level === "优秀") g.excellent++;
    else if (ev.level === "良好") g.good++;
    else if (ev.level === "及格") g.pass++;
    else if (ev.level === "不及格") g.fail++;
  }
  return [...groups.values()]
    .sort((a, b) => (a.date === b.date ? a.round - b.round : a.date < b.date ? -1 : 1))
    .map((g) => ({
      date: g.date,
      round: g.round,
      count: g.scores.length,
      avg: Math.round((g.scores.reduce((s, v) => s + v, 0) / g.scores.length) * 10) / 10,
      excellent: g.excellent,
      good: g.good,
      pass: g.pass,
      fail: g.fail,
    }));
});

const classTrendColumns: DataTableColumns<ClassTrendPoint> = [
  { title: "日期", key: "date", width: 120 },
  {
    title: "测试",
    key: "round",
    width: 80,
    render(row) {
      return `第${row.round}次`;
    },
  },
  { title: "参考人数", key: "count", width: 90 },
  {
    title: "平均标准分",
    key: "avg",
    width: 100,
    render(row) {
      return h("b", { style: "color:#1a1b1c" }, { default: () => String(row.avg) });
    },
  },
  { title: "优秀", key: "excellent", width: 70 },
  { title: "良好", key: "good", width: 70 },
  { title: "及格", key: "pass", width: 70 },
  { title: "不及格", key: "fail", width: 70 },
];

/** 导出班级成绩单(当前筛选条件)为 CSV */
async function exportSheetCsv() {
  if (!classId.value) {
    message.warning("请先选择班级");
    return;
  }
  if (!filteredPivotRows.value.length) {
    message.warning("没有可导出的学生数据");
    return;
  }
  const cls = classes.value.find((c) => c.id === classId.value);
  const itemList = enabledItems.value;
  const escape = (v: string | number) => {
    const s = String(v ?? "");
    return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const header = ["学号", "姓名", "性别", ...itemList.flatMap((i) => [`${i.name}成绩`, `${i.name}标准分`])];
  const lines = filteredPivotRows.value.map((row) => [
    row.student_no ?? "",
    row.student_name,
    row.gender ?? "",
    ...itemList.flatMap((i) => {
      const cell = row.cells[i.id];
      if (!cell || cell.value == null) return ["", ""];
      // 双值项目(视力):成绩列显示"左/右"
      const valText =
        i.multi_value === 1
          ? `${cell.value}${cell.value2 != null ? "/" + cell.value2 : ""}`
          : String(cell.value);
      const ev = pivotEval(cell, i, row.gender);
      const stdText = ev && typeof ev === "object" ? `${ev.score}·${ev.level}` : typeof ev === "string" ? ev : "";
      return [valText, stdText];
    }),
  ]);
  const content = [header, ...lines].map((r) => r.map(escape).join(",")).join("\r\n");
  const roundTag = sheetRound.value == null ? "最近" : `第${sheetRound.value}次`;
  const dateTag = fmtDate(entryDateTs.value);
  try {
    const s = await api.saveTextFile(content, `班级成绩单_${cls?.name ?? "班级"}_${roundTag}_${dateTag}.csv`);
    message.success(s);
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消导出") : message.error(msg);
  }
}

watch([classId, itemId], () => {
  if (classId.value && itemId.value) {
    loadSheet();
    loadStudentsForTrend();
  }
  if (classId.value) {
    loadSheetAll();
  }
});
watch([trendStudentId, itemId], loadHistory);
watch(sheetRound, () => {
  if (classId.value) loadSheetAll();
});
watch([classId, classTrendItemId], () => {
  if (classId.value && classTrendItemId.value) loadClassTrend();
});

onMounted(async () => {
  try {
    unlistenDrag = await getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "over") {
        dragOver.value = true;
      } else if (event.payload.type === "leave") {
        dragOver.value = false;
      } else if (event.payload.type === "drop") {
        dragOver.value = false;
        const paths = event.payload.paths;
        if (paths && paths.length) {
          prepareImport(paths[0]);
        }
      }
    });
  } catch {
    // 非 Tauri 环境(如纯浏览器预览)忽略拖拽监听
  }
  try {
    const [c, i] = await Promise.all([api.listClasses(), api.listItems()]);
    classes.value = c;
    items.value = i;
    if (c.length && (classId.value == null || !c.some((x) => x.id === classId.value))) {
      classId.value = c[0].id;
    }
    if (i.length) {
      itemId.value = i[0].id;
      classTrendItemId.value = i[0].id;
    }
    if (classId.value) await loadSheetAll();
  } catch (e) {
    message.error(String(e));
  }
});

onUnmounted(() => {
  unlistenDrag?.();
});
</script>

<template>
  <div>
    <h2 style="margin-top: 0">成绩记录</h2>

    <n-alert v-if="!classes.length" type="info" :show-icon="true" style="margin-bottom: 12px">
      还没有班级,成绩无法导入。请先创建班级并导入学生名单:
      <n-button size="tiny" type="primary" style="margin-left: 8px" @click="router.push('/classes')">
        去创建班级
      </n-button>
    </n-alert>

    <n-space style="margin-bottom: 12px">
      <n-select
        v-model:value="classId"
        :options="classOptions()"
        placeholder="选择班级"
        style="width: 200px"
      />
      <n-select
        v-model:value="itemId"
        :options="itemOptions()"
        placeholder="选择项目"
        style="width: 200px"
      />
    </n-space>

    <n-tabs type="line" animated>
      <n-tab-pane name="entry" tab="成绩录入">
        <n-space style="margin-bottom: 10px" wrap>
          <n-date-picker v-model:value="entryDateTs" :clearable="false" style="width: 150px" />
          <n-select
            v-model:value="entryRound"
            :options="[1,2,3,4,5,6,7,8,9,10].map((r) => ({ label: `第${r}次测试`, value: r }))"
            style="width: 120px"
          />
          <n-select
            v-model:value="filterLevel"
            :options="[
              { label: '全部学生', value: 'all' },
              { label: '优秀', value: '优秀' },
              { label: '良好', value: '良好' },
              { label: '及格', value: '及格' },
              { label: '不及格', value: '不及格' },
              { label: '无标准', value: '无标准' },
              { label: '未录入', value: '未录入' },
            ]"
            style="width: 130px"
          />
          <n-button type="primary" @click="saveAll">保存全部</n-button>
          <n-button secondary @click="pickAndImport">导入成绩</n-button>
          <details class="score-tools">
            <summary>更多操作</summary>
            <n-space>
              <n-button secondary @click="showPasteDlg = true">批量粘贴</n-button>
              <n-button secondary @click="loadSheet">刷新</n-button>
              <n-button secondary :loading="csvBusy" @click="exportScores">导出 CSV</n-button>
            </n-space>
            <small>也可拖入 CSV、Excel、Word 或文本，核对后导入。</small>
          </details>
        </n-space>
        <n-alert v-if="selectedItem?.multi_value === 1" type="info" style="margin-bottom: 10px">
          当前为健康检查项目(视力等):在「左眼」「右眼」列录入数值(如 5.0)后点「保存全部」即可,无评分标准,保存后可在班级成绩单查看。
        </n-alert>
        <p style="color: #5f6670">表格显示所选日期和轮次的成绩，切换上方项目可编辑对应列。</p>
        <n-data-table
          :columns="entryColumns"
          :scroll-x="1350"
          :data="filteredSheet"
          :loading="sheetLoading"
          :row-key="(r: ScoreSheetRow) => r.student_id"
          :bordered="false"
          :max-height="480"
        />
        <n-empty v-if="!sheetLoading && !filteredSheet.length" description="该班级暂无学生,或筛选条件下没有匹配的学生" />
      </n-tab-pane>

      <n-tab-pane name="sheet" tab="班级成绩单">
        <n-space style="margin-bottom: 10px" wrap>
          <n-select
            v-model:value="sheetRound"
            :options="[{ label: '最近一次测试', value: null }, ...[1,2,3,4,5,6,7,8,9,10].map((r) => ({ label: `第${r}次测试`, value: r }))] as any"
            style="width: 150px"
          />
          <n-select
            v-model:value="sheetFilterItemId"
            :options="[{ label: '全部项目', value: null }, ...enabledItems.map((i) => ({ label: i.name, value: i.id }))] as any"
            style="width: 140px"
          />
          <n-select
            v-model:value="sheetFilterLevel"
            :options="[
              { label: '全部学生', value: 'all' },
              { label: '优秀', value: '优秀' },
              { label: '良好', value: '良好' },
              { label: '及格', value: '及格' },
              { label: '不及格', value: '不及格' },
              { label: '未录入', value: '未录入' },
            ]"
            style="width: 130px"
          />
          <n-button secondary @click="loadSheetAll">刷新</n-button>
          <n-button type="primary" secondary :loading="csvBusy" @click="exportSheetCsv">
            导出/下载CSV
          </n-button>
          <span style="color: #5f6670; font-size: 12px; align-self: center">
            轮次=最近一次时每个项目取最近测试;选具体轮次则只看该次测试;标准分按《国家学生体质健康标准》实时计算;导出含全部标准分
          </span>
        </n-space>
        <div style="overflow: auto; max-height: 560px">
          <table style="width: 100%; border-collapse: collapse; font-size: 13px" class="pivot-table">
            <thead>
              <tr style="background: #f5f7fa">
                <th style="padding: 6px 8px; border: 1px solid #e5e7eb; position: sticky; top: 0; background: #f5f7fa">学号</th>
                <th style="padding: 6px 8px; border: 1px solid #e5e7eb; position: sticky; top: 0; background: #f5f7fa">姓名</th>
                <th style="padding: 6px 8px; border: 1px solid #e5e7eb; position: sticky; top: 0; background: #f5f7fa">性别</th>
                <template v-for="item in enabledItems" :key="item.id">
                  <th style="padding: 6px 8px; border: 1px solid #e5e7eb; min-width: 96px; position: sticky; top: 0; background: #f5f7fa">
                    {{ item.name }}
                  </th>
                  <th style="padding: 6px 8px; border: 1px solid #e5e7eb; min-width: 92px; background: #eef3fb; position: sticky; top: 0">
                    标准分
                  </th>
                </template>
              </tr>
            </thead>
            <tbody>
              <tr v-for="row in filteredPivotRows" :key="row.student_id" style="border-bottom: 1px solid #eef0f2">
                <td style="padding: 5px 8px; border: 1px solid #eef0f2; white-space: nowrap">{{ row.student_no ?? "—" }}</td>
                <td style="padding: 5px 8px; border: 1px solid #eef0f2; white-space: nowrap">{{ row.student_name }}</td>
                <td style="padding: 5px 8px; border: 1px solid #eef0f2; white-space: nowrap">{{ row.gender ?? "—" }}</td>
                <template v-for="item in enabledItems" :key="item.id">
                  <td style="padding: 5px 8px; border: 1px solid #eef0f2; white-space: nowrap; text-align: center">
                    <template v-if="row.cells[item.id]?.value != null">
                      {{ fmtMultiValue(item, row.cells[item.id]!) }}
                    </template>
                    <template v-else>—</template>
                  </td>
                  <td style="padding: 5px 8px; border: 1px solid #eef0f2; white-space: nowrap; text-align: center">
                    <template v-if="row.cells[item.id]?.value != null">
                      <n-tag
                        v-if="typeof pivotEval(row.cells[item.id], item, row.gender) === 'object'"
                        size="small"
                        :type="(pivotEval(row.cells[item.id], item, row.gender) as any).level === '优秀' ? 'success' : (pivotEval(row.cells[item.id], item, row.gender) as any).level === '良好' ? 'info' : (pivotEval(row.cells[item.id], item, row.gender) as any).level === '及格' ? 'warning' : 'error'"
                        bordered
                        style="margin: 0"
                      >
                        {{ (pivotEval(row.cells[item.id], item, row.gender) as any).score }}分·{{ (pivotEval(row.cells[item.id], item, row.gender) as any).level }}
                      </n-tag>
                      <span v-else :style="pivotEval(row.cells[item.id], item, row.gender) === '无标准' ? 'color: #909399; font-size: 12px' : 'color: #d03050; font-size: 12px'">
                        {{ pivotEval(row.cells[item.id], item, row.gender) }}
                      </span>
                    </template>
                    <template v-else>—</template>
                  </td>
                </template>
              </tr>
            </tbody>
          </table>
          <n-empty v-if="!sheetAllLoading && !filteredPivotRows.length" description="该班级暂无学生,或没有符合筛选条件的学生" />
        </div>
      </n-tab-pane>

      <n-tab-pane name="trend" tab="个人进步趋势">
        <n-space style="margin-bottom: 10px" wrap>
          <n-select
            v-model:value="trendStudentId"
            :options="Object.entries(studentsMap).map(([k, v]) => ({ label: v, value: Number(k) }))"
            placeholder="选择学生"
            style="width: 200px"
          />
          <n-select
            v-model:value="trendRound"
            :options="[{ label: '全部测试', value: null }, ...[1,2,3,4,5,6,7,8,9,10].map((r) => ({ label: `第${r}次测试`, value: r }))] as any"
            style="width: 140px"
          />
          <span style="color: #5f6670; font-size: 12px; align-self: center">
            默认显示全部测试;选「第N次」则只看每次的第N轮成绩
          </span>
        </n-space>
        <template v-if="trendStudentId && itemId">
          <TrendChart
            :data="filteredHistory.map((s) => ({ date: s.round > 1 ? `${s.score_date}·第${s.round}次` : s.score_date, value: s.value }))"
            :name="items.find((i) => i.id === itemId)?.name ?? '成绩'"
            :unit="items.find((i) => i.id === itemId)?.unit"
          />
          <n-data-table
            :columns="historyColumns"
            :data="filteredHistory"
            :loading="historyLoading"
            :row-key="(r: ScoreRecord) => r.id"
            :bordered="false"
            style="margin-top: 12px"
          />
          <n-empty
            v-if="!historyLoading && !filteredHistory.length"
            description="该学生还没有符合条件的成绩。先在「成绩录入」保存成绩,这里会自动画出进步趋势"
          />
        </template>
        <n-empty v-else description="请先在上方选择班级和项目,再选择一个学生查看个人进步趋势" />
      </n-tab-pane>

      <n-tab-pane name="classTrend" tab="班级进步趋势">
        <n-space style="margin-bottom: 10px" wrap>
          <n-select
            v-model:value="classTrendItemId"
            :options="itemOptions()"
            placeholder="选择项目"
            style="width: 220px"
          />
          <n-button secondary :loading="classTrendLoading" @click="loadClassTrend">刷新</n-button>
          <span style="color: #5f6670; font-size: 12px; align-self: center">
            按历次测试统计全班标准分:平均标准分与各等级人数(未录成绩的轮次不显示;缺性别/年级的学生不计入)
          </span>
        </n-space>
        <template v-if="classTrendItemId">
          <TrendChart
            v-if="classTrendPoints.length"
            :data="classTrendPoints.map((p) => ({ date: p.round > 1 ? `${p.date}·第${p.round}次` : p.date, value: p.avg }))"
            :name="`${items.find((i) => i.id === classTrendItemId)?.name ?? ''} 全班平均标准分`"
            :unit="'分'"
          />
          <n-data-table
            :columns="classTrendColumns"
            :data="classTrendPoints"
            :loading="classTrendLoading"
            :row-key="(r: ClassTrendPoint) => r.date + '#' + r.round"
            :bordered="false"
            style="margin-top: 12px"
          />
          <n-empty
            v-if="!classTrendLoading && !classTrendPoints.length"
            description="该班级此项目还没有成绩,或缺少可评分的学生。先在「成绩录入」保存成绩"
          />
        </template>
        <n-empty v-else description="请先在上方选择班级和项目" />
      </n-tab-pane>
    </n-tabs>

    <!-- 导入设置弹窗:文件已就绪,但缺班级/项目 -->
    <n-modal
      v-model:show="showImportDlg"
      preset="card"
      title="导入成绩文档"
      style="max-width: 480px"
    >
      <n-alert v-if="!classes.length" type="warning" :show-icon="false" style="margin-bottom: 10px">
        还没有班级,无法导入成绩。请先「去创建班级」并导入学生名单,再回来导入成绩。
      </n-alert>
      <n-alert v-else-if="!items.length" type="warning" :show-icon="false" style="margin-bottom: 10px">
        还没有测试项目,请先到「设置 → 项目库」添加项目。
      </n-alert>
      <n-form label-placement="left" label-width="70">
        <n-form-item label="班级">
          <n-select v-model:value="classId" :options="classOptions()" placeholder="选择班级" style="width: 100%" />
        </n-form-item>
        <n-form-item label="项目">
          <n-select v-model:value="itemId" :options="itemOptions()" placeholder="选择项目" style="width: 100%" />
        </n-form-item>
        <n-form-item label="日期">
          <n-date-picker v-model:value="importDlgDate" :clearable="false" style="width: 100%" />
        </n-form-item>
        <n-form-item label="轮次">
          <n-select
            v-model:value="importDlgRound"
            :options="[1,2,3,4,5,6,7,8,9,10].map((r) => ({ label: `第${r}次测试`, value: r }))"
            style="width: 100%"
          />
        </n-form-item>
      </n-form>
      <div style="font-size: 12px; color: #5f6670">
        文件:{{ pendingImportPath.split(/[\\/]/).pop() }}
      </div>
      <template #footer>
        <n-space justify="end">
          <n-button v-if="!classes.length" type="primary" @click="goCreateClass">
            去创建班级
          </n-button>
          <n-button @click="showImportDlg = false">取消</n-button>
          <n-button
            type="primary"
            :loading="csvBusy"
            :disabled="!classes.length || !items.length"
            @click="doImportFile"
          >
            下一步:预览
          </n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 成绩预览编辑弹窗 -->
    <n-modal
      v-model:show="showPreviewDlg"
      preset="card"
      title="确认导入成绩"
      style="max-width: 960px"
    >
      <div style="margin-bottom: 8px; font-size: 13px; color: #5f6670">
        文件:{{ pendingImportPath.split(/[\\/]/).pop() }} · 解析出 {{ previewRows.length }} 行,其中
        {{ previewRows.filter((r) => r.ok).length }} 行可导入。可修改成绩/备注、取消勾选或删除不需要的行。
      </div>
      <n-space style="margin-bottom: 8px">
        <n-button size="small" @click="toggleAllPreview(true)">全选可导入</n-button>
        <n-button size="small" @click="toggleAllPreview(false)">全不选</n-button>
        <n-button size="small" type="warning" secondary @click="removeSelectedPreview">
          删除选中行
        </n-button>
      </n-space>
      <n-data-table
        :columns="previewColumns"
        :data="previewRows"
        :row-key="(r: PreviewRow) => r._key"
        :bordered="false"
        size="small"
        :max-height="420"
      />
      <template #footer>
        <n-space justify="end">
          <n-button @click="showPreviewDlg = false">取消</n-button>
          <n-button type="primary" :loading="csvBusy" @click="doImportPreview">
            导入勾选的 {{ previewSelected.size }} 条
          </n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 批量粘贴成绩弹窗 -->
    <n-modal v-model:show="showPasteDlg" preset="card" title="批量粘贴成绩" style="max-width: 520px">
      <div style="font-size: 12px; color: #5f6670; margin-bottom: 8px">
        从 Excel 复制后粘贴到下面,每行一条:「学号 成绩」(可带姓名、备注,成绩支持 3'55" 时间格式)。
        将保存到当前班级/项目/日期/第 {{ entryRound }} 次测试。
      </div>
      <n-input
        v-model:value="pasteText"
        type="textarea"
        :rows="8"
        placeholder="示例:
20260101 张三 135
20260102 李四 142"
      />
      <template #footer>
        <n-space justify="end">
          <n-button @click="showPasteDlg = false">取消</n-button>
          <n-button type="primary" @click="doPaste">确认粘贴导入</n-button>
        </n-space>
      </template>
    </n-modal>
  </div>
</template>

<style scoped>.score-tools { color:#3b5a4c; padding: 6px; } .score-tools summary { cursor:pointer; } .score-tools small { display:block; margin-top:6px; }</style>
