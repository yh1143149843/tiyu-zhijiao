<script setup lang="ts">
import { useRoute } from "vue-router";
import AppearanceSettings from "../components/AppearanceSettings.vue";
import TeacherProfileView from "./TeacherProfileView.vue";
const route = useRoute();
import { orderedNavigation, savedNavigationOrder } from "../utils/navigation";
import { computed, h, onMounted, ref } from "vue";
import {
  NAlert,
  NButton,
  NDataTable,
  NForm,
  NFormItem,
  NInput,
  NInputNumber,
  NModal,
  NRadioGroup,
  NRadioButton,
  NSelect,
  NSpace,
  NSwitch,
  NTabPane,
  NTabs,
  NTag,
  useDialog,
  useMessage,
  type DataTableColumns,
} from "naive-ui";
import { api } from "../api";
import { STANDARD_GRADES } from "../utils/standard";
import type { Item, StandardRow } from "../types";

const message = useMessage();
const dialog = useDialog();

// ---------- 项目库 ----------
const items = ref<Item[]>([]);
const itemLoading = ref(false);
const itemForm = ref({
  name: "",
  unit: "",
  category: "自定义",
  direction: "up",
  multi_value: 0,
});
const itemSaving = ref(false);
const itemEditingId = ref<number | null>(null);
const showItemModal = ref(false);

async function loadItems() {
  itemLoading.value = true;
  try {
    items.value = await api.listItems();
  } catch (e) {
    message.error(String(e));
  } finally {
    itemLoading.value = false;
  }
}

function openAddItem() {
  itemEditingId.value = null;
  itemForm.value = { name: "", unit: "", category: "自定义", direction: "up", multi_value: 0 };
  showItemModal.value = true;
}

function openEditItem(row: Item) {
  itemEditingId.value = row.id;
  itemForm.value = {
    name: row.name,
    unit: row.unit ?? "",
    category: row.category ?? "自定义",
    direction: row.direction,
    multi_value: row.multi_value ?? 0,
  };
  showItemModal.value = true;
}

async function saveItem() {
  if (!itemForm.value.name.trim()) {
    message.warning("请输入项目名称");
    return;
  }
  itemSaving.value = true;
  try {
    if (itemEditingId.value != null) {
      await api.updateItem(itemEditingId.value, itemForm.value);
      message.success("项目已更新");
    } else {
      await api.createItem(itemForm.value);
      message.success("项目已添加");
    }
    showItemModal.value = false;
    await loadItems();
  } catch (e) {
    message.error(String(e));
  } finally {
    itemSaving.value = false;
  }
}

function confirmDeleteItem(row: Item) {
  dialog.warning({
    title: "删除项目",
    content: `确定删除项目"${row.name}"吗?`,
    positiveText: "删除",
    negativeText: "取消",
    onPositiveClick: async () => {
      try {
        await api.deleteItem(row.id);
        message.success("项目已删除");
        await loadItems();
      } catch (e) {
        message.error(String(e));
      }
    },
  });
}

// ---------- 评分标准弹窗 ----------
const showStdModal = ref(false);
const stdItem = ref<Item | null>(null);
const stdGrade = ref<string>(STANDARD_GRADES[0]);
const stdGender = ref<"男" | "女">("男");
const allStandards = ref<StandardRow[]>([]);
const stdLoading = ref(false);
const addForm = ref({
  score: 100,
  threshold: null as number | null,
  low: null as number | null,
});

const stdGradeOptions = computed(() => {
  const present = new Set(allStandards.value.map((s) => s.grade));
  const list = STANDARD_GRADES.filter((g) => present.has(g));
  if (!list.includes(stdGrade.value)) list.unshift(stdGrade.value);
  return list.map((g) => ({ label: g, value: g }));
});

const stdRows = computed(() =>
  allStandards.value
    .filter((s) => s.grade === stdGrade.value && s.gender === stdGender.value)
    .sort((a, b) => b.score - a.score)
);

const dirLabel = computed(() => {
  const d = stdItem.value?.direction;
  if (d === "down") return "成绩越低越好(≤达标线得分)";
  if (d === "range") return "区间达标:达标区间 [下限, 上限]";
  return "成绩越高越好(≥达标线得分)";
});

async function openStandards(row: Item) {
  stdItem.value = row;
  stdGrade.value = STANDARD_GRADES[0];
  stdGender.value = "男";
  showStdModal.value = true;
  stdLoading.value = true;
  try {
    allStandards.value = await api.listStandards(row.id);
    // 默认选中第一个有数据的年级
    if (allStandards.value.length) {
      stdGrade.value = allStandards.value[0].grade;
    }
  } catch (e) {
    message.error(String(e));
  } finally {
    stdLoading.value = false;
  }
}

async function saveThreshold(
  s: StandardRow,
  v: number | null,
  field: "threshold" | "low"
) {
  const isRange = stdItem.value?.direction === "range";
  if (v == null && !isRange) return; // 非区间型不允许清空
  try {
    const threshold = field === "threshold" ? v : s.threshold;
    const low = field === "low" ? v : s.low;
    await api.updateStandard(s.id, threshold, low);
    if (field === "threshold") s.threshold = v;
    else s.low = v;
    message.success(`已更新 ${s.grade} ${s.gender} ${s.score}分 达标线`);
  } catch (e) {
    message.error(String(e));
  }
}

async function addRow() {
  if (!stdItem.value) return;
  if (addForm.value.score == null) {
    message.warning("请填写得分档");
    return;
  }
  const isRange = stdItem.value.direction === "range";
  if (addForm.value.threshold == null && (isRange ? addForm.value.low == null : true)) {
    message.warning("请填写达标线(区间型至少填下限或上限)");
    return;
  }
  try {
    await api.addStandard({
      item_id: stdItem.value.id,
      grade: stdGrade.value,
      gender: stdGender.value,
      score: addForm.value.score,
      threshold: addForm.value.threshold as number,
      low: isRange ? addForm.value.low : null,
    });
    addForm.value = { score: 100, threshold: null, low: null };
    message.success("标准已添加");
    allStandards.value = await api.listStandards(stdItem.value.id);
  } catch (e) {
    message.error(String(e));
  }
}

function confirmDeleteStandard(s: StandardRow) {
  dialog.warning({
    title: "删除标准",
    content: `确定删除 ${s.grade} ${s.gender} ${s.score}分 的达标线吗?`,
    positiveText: "删除",
    negativeText: "取消",
    onPositiveClick: async () => {
      try {
        await api.deleteStandard(s.id);
        allStandards.value = allStandards.value.filter((x) => x.id !== s.id);
        message.success("标准已删除");
      } catch (e) {
        message.error(String(e));
      }
    },
  });
}

const stdColumns: DataTableColumns<StandardRow> = [
  {
    title: "得分",
    key: "score",
    width: 90,
    render(row) {
      const type =
        row.score >= 90 ? "success" : row.score >= 80 ? "info" : row.score >= 60 ? "warning" : "error";
      return h(NTag, { size: "small", type, bordered: false }, { default: () => `${row.score}分` });
    },
  },
  {
    title: "达标线",
    key: "threshold",
    width: 260,
    render(row) {
      const isRange = stdItem.value?.direction === "range";
      if (isRange) {
        return h(NSpace, { size: 4 }, {
          default: () => [
            h(NInputNumber, {
              value: row.low,
              "onUpdate:value": (v: number | null) => saveThreshold(row, v, "low"),
              placeholder: "下限",
              style: "width: 96px",
              size: "small",
              clearable: true,
            }),
            h("span", { style: "line-height: 30px; color: #5f6670" }, "~"),
            h(NInputNumber, {
              value: row.threshold,
              "onUpdate:value": (v: number | null) => saveThreshold(row, v, "threshold"),
              placeholder: "上限",
              style: "width: 96px",
              size: "small",
              clearable: true,
            }),
          ],
        });
      }
      return h(NInputNumber, {
        value: row.threshold,
        "onUpdate:value": (v: number | null) => saveThreshold(row, v, "threshold"),
        style: "width: 140px",
        size: "small",
      });
    },
  },
  {
    title: "操作",
    key: "actions",
    width: 90,
    render(row) {
      return h(
        NButton,
        {
          size: "small",
          type: "error",
          tertiary: true,
          onClick: () => confirmDeleteStandard(row),
        },
        { default: () => "删除" }
      );
    },
  },
];

// ---------- 表格列 ----------
const itemColumns: DataTableColumns<Item> = [
  {
    title: "启用",
    key: "enabled",
    width: 80,
    render(row) {
      return h(NSwitch, {
        size: "small",
        value: row.enabled === 1,
        "onUpdate:value": async (v: boolean) => {
          try {
            const updated = await api.setItemEnabled(row.id, v);
            row.enabled = updated.enabled;
            message.success(v ? `已启用「${row.name}」` : `已停用「${row.name}」(成绩与标准保留,可随时恢复)`);
          } catch (e) {
            message.error(String(e));
          }
        },
      });
    },
  },
  { title: "项目", key: "name", minWidth: 140 },
  { title: "单位", key: "unit", width: 90 },
  { title: "类别", key: "category", width: 100 },
  {
    title: "评分方向",
    key: "direction",
    width: 110,
    render(row) {
      if (row.direction === "down") return "越低越好";
      if (row.direction === "range") return "区间达标";
      return "越高越好";
    },
  },
  {
    title: "操作",
    key: "actions",
    width: 200,
    render(row) {
      return h(NSpace, { size: 6 }, {
        default: () => [
          h(
            NButton,
            { size: "small", type: "primary", onClick: () => openStandards(row) },
            { default: () => "评分标准" }
          ),
          h(
            NButton,
            { size: "small", secondary: true, onClick: () => openEditItem(row) },
            { default: () => "编辑" }
          ),
          h(
            NButton,
            { size: "small", type: "error", tertiary: true, onClick: () => confirmDeleteItem(row) },
            { default: () => "删除" }
          ),
        ],
      });
    },
  },
];

// ---------- 备份恢复 ----------
const backupResult = ref("");

async function exportBackup() {
  try {
    const p = await api.exportBackup();
    backupResult.value = `备份已导出到:${p}`;
    message.success("导出成功");
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消导出") : message.error(msg);
  }
}

async function importBackup() {
  try {
    const s = await api.importBackup();
    backupResult.value = s;
    message.success("恢复完成");
    await loadItems();
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消恢复") : message.error(msg);
  }
}

// ---------- 导航排序 ----------
const menuOrder = ref<string[]>([]);
const menuOrderLoading = ref(false);
const menuOrderSaving = ref(false);
async function loadMenuOrder() {
  menuOrderLoading.value = true;
  try {
    menuOrder.value = await api.getMenuOrder();
  } catch (e) {
    message.error(String(e));
  } finally {
    menuOrderLoading.value = false;
  }
}

const menuOrderRows = computed(() =>
  orderedNavigation(menuOrder.value).flatMap(group =>
    group.entries.map(entry => ({ ...entry, group: group.label }))
  )
);

function moveMenu(row: { key: string }, dir: -1 | 1) {
  const idx = menuOrderRows.value.findIndex((r) => r.key === row.key);
  const target = idx + dir;
  if (menuOrderRows.value[target]?.group !== menuOrderRows.value[idx]?.group) return;
  const arr = menuOrderRows.value.map((r) => r.key);
  const [item] = arr.splice(idx, 1);
  arr.splice(target, 0, item);
  menuOrder.value = arr;
}

// 拖拽排序(直接按住上下拖动)
const dragIndex = ref<number>(-1);
const dragOverIndex = ref<number>(-1);
function onDragStart(i: number) {
  dragIndex.value = i;
  dragOverIndex.value = -1;
}
function onDragOver(i: number) {
  if (dragIndex.value < 0 || i === dragOverIndex.value) return;
  dragOverIndex.value = i;
}
function onDropAt(i: number) {
  const from = dragIndex.value;
  if (from < 0 || from === i || menuOrderRows.value[from]?.group !== menuOrderRows.value[i]?.group) {
    dragIndex.value = -1;
    dragOverIndex.value = -1;
    return;
  }
  const arr = menuOrderRows.value.map((r) => r.key);
  const [item] = arr.splice(from, 1);
  arr.splice(i, 0, item);
  menuOrder.value = arr;
  dragIndex.value = -1;
  dragOverIndex.value = -1;
}
function onDragEnd() {
  dragIndex.value = -1;
  dragOverIndex.value = -1;
}

async function saveMenuOrder() {
  menuOrderSaving.value = true;
  try {
    await api.saveMenuOrder(menuOrderRows.value.map(row => row.key));
    savedNavigationOrder.value = menuOrderRows.value.map(row => row.key);
    message.success("导航顺序已保存，侧栏已更新");
  } catch (e) {
    message.error(String(e));
  } finally {
    menuOrderSaving.value = false;
  }
}

onMounted(() => {
  loadItems();
  loadMenuOrder();
});

</script>
<template>
  <div>
    <h2 style="margin-top: 0">设置</h2>

    <n-tabs :key="String(route.query.tab ?? 'items')" :default-value="route.query.tab === 'profile' ? 'profile' : 'items'" type="line" animated>
      <n-tab-pane name="appearance" tab="外观"><AppearanceSettings /></n-tab-pane>
      <n-tab-pane name="profile" tab="教师资料"><TeacherProfileView /></n-tab-pane>
      <n-tab-pane name="items" tab="项目库">
        <n-alert type="info" :show-icon="false" style="margin-bottom: 12px">
          内置国家体测全部项目:体重指数(BMI)、肺活量、50米跑、坐位体前屈、1分钟跳绳、立定跳远、
          1分钟仰卧起坐、引体向上、50米×8往返跑、800米跑、1000米跑,已按《国家学生体质健康标准(2014年修订)》
          内置各年级男女评分标准(小学一年级至高中三年级)。
          <b>小学不涉及的项目(如引体向上、800米/1000米跑)可用「启用」开关停用</b>:停用后不再出现在成绩录入和
          成绩单中,但成绩与标准全部保留,随时可重新启用。也可添加自定义项目(如排球垫球)并自行定义标准;
          已有成绩记录的项目禁止删除。
        </n-alert>
        <n-space style="margin-bottom: 12px">
          <n-button type="primary" @click="openAddItem">添加项目</n-button>
          <span style="color: #5f6670; font-size: 12px; align-self: center">
            点击「评分标准」查看/编辑各年级达标线
          </span>
        </n-space>
        <n-data-table
          :columns="itemColumns"
          :data="items"
          :loading="itemLoading"
          :row-key="(r: Item) => r.id"
          :bordered="false"
        />
      </n-tab-pane>



      <n-tab-pane name="menu" tab="导航排序">
        <n-alert type="info" :show-icon="false" style="margin-bottom: 12px">
          在同一分类内拖动条目或使用上下按钮。保存后侧栏立即更新。
        </n-alert>
        <n-space vertical style="max-width: 560px">
          <template v-for="(row, i) in menuOrderRows" :key="row.key">
            <strong v-if="menuOrderRows[i - 1]?.group !== row.group">{{ row.group }}</strong>
            <n-card
              size="small"
              :bordered="true"
              style="margin-bottom: 0; cursor: grab; user-select: none"
              draggable="true"
              :class="{ 'drag-over-row': dragOverIndex === i }"
              @dragstart="onDragStart(i)"
              @dragover.prevent="onDragOver(i)"
              @drop.prevent="onDropAt(i)"
              @dragend="onDragEnd"
            >
              <n-space align="center" justify="space-between">
                <span style="font-weight: 600">≡ {{ i + 1 }}. {{ row.label }}</span>
                <n-space>
                  <n-button
                    size="small"
                    tertiary
                    :disabled="menuOrderRows[i - 1]?.group !== row.group"
                    @click="moveMenu(row, -1)"
                  >↑ 上移</n-button>
                  <n-button
                    size="small"
                    tertiary
                    :disabled="menuOrderRows[i + 1]?.group !== row.group"
                    @click="moveMenu(row, 1)"
                  >↓ 下移</n-button>
                </n-space>
              </n-space>
            </n-card>
          </template>
          <n-button type="primary" :loading="menuOrderSaving" @click="saveMenuOrder" style="width: 160px">
            保存导航顺序
          </n-button>
        </n-space>
      </n-tab-pane>

      <n-tab-pane name="backup" tab="备份与恢复">
        <n-alert type="warning" :show-icon="false" style="margin-bottom: 12px">
          数据默认保存在本机应用数据目录(无需手动管理)。建议定期导出 JSON 备份文件;
          恢复备份会用备份内容覆盖当前数据,恢复前请确认。
        </n-alert>
        <n-space>
          <n-button type="primary" @click="exportBackup">导出备份</n-button>
          <n-button secondary @click="importBackup">从备份恢复</n-button>
        </n-space>
        <p v-if="backupResult" style="color: #5f6670; font-size: 13px; margin-top: 12px">
          {{ backupResult }}
        </p>
      </n-tab-pane>

      <n-tab-pane name="about" tab="关于">
        <n-alert type="info" :show-icon="false" style="margin-bottom: 12px">
          <strong>《体育智教》v0.2.0 — 中小学体育教师轻量化工作台</strong>
          <br />
          技术栈:Tauri 2 + Vue 3 + TypeScript + SQLite,本地部署、数据优先保存在本机,离线可用。
        </n-alert>
        <n-card title="它为你做什么" size="small" style="margin-bottom: 12px">
          <ul style="margin: 0; padding-left: 18px; line-height: 1.9">
            <li><b>管班级和学生档案</b>:快速创建班级,维护学生名单(支持 Word / Excel / CSV 名单导入、手动添加、编辑与转出)。</li>
            <li><b>录成绩、算标准分</b>:按班级+项目+日期录入成绩(如跳绳、50米跑、肺活量、立定跳远、引体向上、1000米跑等),
              系统按《国家学生体质健康标准(2014年修订)》自动折算标准分与等级(优秀/良好/及格/不及格),减轻查表负担。</li>
            <li><b>看进步、留历史</b>:同一学生同一项目的历次成绩自动留档,进步趋势可视化,方便学期对比、家校沟通。</li>
            <li><b>导入导出</b>:成绩和名单支持 CSV / Excel / Word / 文本多格式导入,也可导出 CSV,与学校既有表格无缝衔接。</li>
            <li><b>标准可调</b>:内置国家体测全项目评分标准(小学一年级~高中三年级),也支持自定义项目(如排球垫球)与自定义标准,贴合本校实际。</li>
            <li><b>数据自己管</b>:所有数据保存在本机应用数据目录,不联网、不上传;提供一键备份与恢复,换电脑也能带走。</li>
          </ul>
        </n-card>
        <n-card title="目前包含哪些项目" size="small" style="margin-bottom: 12px">
          <p style="margin: 0; line-height: 1.9">
            国家体测:体重指数(BMI)、肺活量、50米跑、坐位体前屈、1分钟跳绳、立定跳远、
            1分钟仰卧起坐、引体向上、50米×8往返跑、800米跑、1000米跑。
            <br />
            自定义:可根据教学需要添加任意项目与评分标准(如排球垫球、篮球运球等)。
          </p>
        </n-card>
        <n-card title="规划中模块" size="small">
          <p style="margin: 0; line-height: 1.9">
            扬长课(如排球)、训练队(如篮球、排球、足球)、数据中心与班级对比报表、Excel 全量导入导出、云端同步。
          </p>
        </n-card>
      </n-tab-pane>
    </n-tabs>

    <!-- 项目编辑弹窗 -->
    <n-modal v-model:show="showItemModal" preset="card" :title="itemEditingId != null ? '编辑项目' : '添加项目'" style="max-width: 460px">
      <n-form label-placement="left" label-width="80">
        <n-form-item label="名称" required>
          <n-input v-model:value="itemForm.name" placeholder="如:立定跳远" />
        </n-form-item>
        <n-form-item label="单位">
          <n-input v-model:value="itemForm.unit" placeholder="如:厘米 / 秒 / 次" />
        </n-form-item>
        <n-form-item label="类别">
          <n-select
            v-model:value="itemForm.category"
            :options="[
              { label: '自定义', value: '自定义' },
              { label: '国家体测', value: '国家体测' },
            ]"
          />
        </n-form-item>
        <n-form-item label="评分方向">
          <n-select
            v-model:value="itemForm.direction"
            :options="[
              { label: '越高越好(成绩≥达标线得分)', value: 'up' },
              { label: '越低越好(成绩≤达标线得分)', value: 'down' },
              { label: '区间型(达标区间,如 BMI)', value: 'range' },
            ]"
          />
        </n-form-item>
        <n-form-item label="双值录入">
          <n-checkbox
            :checked="itemForm.multi_value === 1"
            @update:checked="(v: boolean) => (itemForm.multi_value = v ? 1 : 0)"
            style="align-self: center"
          >
            左右双值(如视力左眼/右眼,一次录两个数,无标准分)
          </n-checkbox>
        </n-form-item>
      </n-form>
      <template #footer>
        <n-space justify="end">
          <n-button @click="showItemModal = false">取消</n-button>
          <n-button type="primary" :loading="itemSaving" @click="saveItem">保存</n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 评分标准弹窗 -->
    <n-modal
      v-model:show="showStdModal"
      preset="card"
      :title="`${stdItem?.name ?? ''} · 评分标准`"
      style="max-width: 720px"
    >
      <template v-if="stdItem">
        <n-space align="center" style="margin-bottom: 12px">
          <n-select v-model:value="stdGrade" :options="stdGradeOptions" style="width: 140px" />
          <n-radio-group v-model:value="stdGender">
            <n-radio-button value="男">男生</n-radio-button>
            <n-radio-button value="女">女生</n-radio-button>
          </n-radio-group>
          <n-tag size="small" :bordered="false">{{ dirLabel }}</n-tag>
          <span style="color: #5f6670; font-size: 12px">依据《国家学生体质健康标准(2014年修订)》</span>
        </n-space>

        <n-data-table
          :columns="stdColumns"
          :data="stdRows"
          :loading="stdLoading"
          :row-key="(r: StandardRow) => r.id"
          :bordered="false"
          :max-height="420"
        />

        <n-space align="center" style="margin-top: 12px">
          <n-input-number v-model:value="addForm.score" placeholder="得分档" style="width: 100px" :min="0" :max="100" />
          <template v-if="stdItem?.direction === 'range'">
            <n-input-number v-model:value="addForm.low" placeholder="下限" style="width: 100px" clearable />
            <span style="color: #5f6670">~</span>
            <n-input-number v-model:value="addForm.threshold" placeholder="上限" style="width: 100px" clearable />
          </template>
          <n-input-number
            v-else
            v-model:value="addForm.threshold"
            placeholder="达标线"
            style="width: 120px"
          />
          <n-button secondary @click="addRow">添加一行标准</n-button>
          <span style="color: #5f6670; font-size: 12px">
            {{ stdItem?.direction === "range" ? "区间型:填下限与上限;仅填上限表示 ≤,仅填下限表示 ≥" : "达标线可直接在表格中修改;50米跑等越低越好的项目,填写达标秒数" }}
          </span>
        </n-space>
      </template>
    </n-modal>
  </div>
</template>

<style scoped>
.drag-over-row {
  outline: 2px dashed #35705a;
  outline-offset: -2px;
}
</style>
