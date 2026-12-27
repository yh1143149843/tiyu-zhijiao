<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  NButton,
  NCard,
  NCheckbox,
  NEmpty,
  NInput,
  NModal,
  NPopconfirm,
  NSelect,
  NSpace,
  NTag,
  useDialog,
  useMessage,
} from "naive-ui";
import WeeklySchedule from "../components/WeeklySchedule.vue";
import { recognizeGrid } from "../utils/schedulePhoto";
import { api } from "../api";
import { useFileDrop, type DropPayload } from "../composables/useFileDrop";
import type { ScheduleBlank, ScheduleCell, ScheduleCellPayload, ScheduleFile } from "../types";

const message = useMessage();
const dialog = useDialog();

const days = [
  { v: 1, label: "周一" },
  { v: 2, label: "周二" },
  { v: 3, label: "周三" },
  { v: 4, label: "周四" },
  { v: 5, label: "周五" },
  { v: 6, label: "周六" },
  { v: 7, label: "周日" },
];

const periodCount = ref(8);
const cells = ref<Record<string, ScheduleCellPayload>>({});
const files = ref<ScheduleFile[]>([]);
const fileUrls = ref<Record<string, string>>({});
const uploading = ref(false);
const parsing = ref(false);
const previewFile = ref<string | null>(null);
const emit = defineEmits<{ changed: [lessons: ScheduleCellPayload[]] }>();
const draft = ref<ScheduleCellPayload | null>(null);
type CellColors = { background: string; foreground: string };
const colorKey = "tiyu.schedule.cell-colors.v1";
const colorOptions = [
  { label:"默认", value:"" }, { label:"黄", value:"yellow" }, { label:"绿", value:"green" },
  { label:"蓝", value:"blue" }, { label:"红", value:"red" }, { label:"紫", value:"purple" },
];
const swatches: Record<string, [string, string]> = {
  yellow:["#fff0a8","#916100"], green:["#ccefd9","#215c37"], blue:["#d0e6ff","#254e91"],
  red:["#ffd8d9","#982e36"], purple:["#e9d8ff","#663a8d"],
};
const colors = ref<Record<string, CellColors>>({});
try { colors.value = JSON.parse(localStorage.getItem(colorKey) ?? "{}") ?? {}; } catch { /* defaults */ }
const draftColors = ref<CellColors>({ background: "", foreground: "" });
function styleKey(day: number, period: number, row?: ScheduleBlank) {
  return row ? JSON.stringify([day, period, row.text, row.cells ? "activity" : "note"]) : keyOf(day, period);
}
function cellStyle(day: number, period: number, row?: ScheduleBlank) {
  const value = isActiveCell(day, period, row) ? draftColors.value : colors.value[styleKey(day, period, row)];
  const bg = swatches[value?.background];
  const fg = swatches[value?.foreground];
  return { backgroundColor: bg?.[0], color: fg?.[bg ? 1 : document.documentElement.dataset.colorMode === "dark" ? 0 : 1] ?? (bg ? "#24301f" : undefined) };
}
function storeColors() { localStorage.setItem(colorKey, JSON.stringify(colors.value)); }
const rowDraft = ref<ScheduleBlank | null>(null);
function isActiveCell(day: number, period: number, row?: ScheduleBlank) {
  return editingCell.value && draft.value?.day_of_week === day && draft.value.period === period
    && rowDraft.value === (row ?? null);
}
const editingCell = ref(false);
const savingCell = ref(false);
const blankAfter = ref(1);
const showFiles = ref(false);
const clearing = ref(false);
const blanks = ref<ScheduleBlank[]>([]);
const dragging = ref(false);
const editing = ref(false);
const populated = computed(() => Object.values(cells.value).filter(c => c.subject.trim()));
const supported = (name: string) => /\.(csv|txt|xlsx|xls)$/i.test(name);
async function importSaved(file: ScheduleFile) {
  if (uploading.value || parsing.value || clearing.value) return;
  parsing.value = true;
  try {
    const path = await api.scheduleFilePath(file.stored_name);
    const result = await api.parseScheduleFile(path);
    if (result.cells.length) { editing.value = false; await load(); message.success(result.message); }
    else message.warning(result.message);
  } catch (e) { message.error(String(e)); }
  finally { parsing.value = false; }
}

const keyOf = (day: number, period: number) => `${day}-${period}`;

function cellDetails(day: number, period: number, row?: ScheduleBlank) {
  const cell = row ? row.cells?.find(item => item.day_of_week === day) : cells.value[keyOf(day, period)];
  return [cell?.location, cell?.note].filter(Boolean).join(" · ");
}

function openCell(day: number, period: number, row?: ScheduleBlank) {
  if (savingCell.value || uploading.value || parsing.value || clearing.value) return;
  rowDraft.value = row ?? null;
  const current = row ? row.cells?.find(cell => cell.day_of_week === day) : cells.value[keyOf(day, period)];
  draft.value = current ? { ...current } : {
    day_of_week: day, period, subject: day === 0 ? row?.text ?? "" : "", class_name: "", location: "", note: "",
  };
  draftColors.value = { ...(colors.value[styleKey(day, period, row)] ?? { background: "", foreground: "" }) };
  editingCell.value = true;
}

async function saveDraft(remove = false) {
  const current = draft.value;
  if (!current || savingCell.value) return;
  const cell = { ...current, subject: remove ? "" : current.subject.trim() };
  const previousStyleKey = styleKey(cell.day_of_week, cell.period, rowDraft.value ?? undefined);
  savingCell.value = true;
  try {
    if (rowDraft.value) {
      const row = rowDraft.value;
      const next = blanks.value.flatMap(item => {
        if (item !== row) return [item];
        if (cell.day_of_week === 0) return remove ? [] : [{ ...item, text: cell.subject }];
        const remaining = item.cells?.filter(value => value.day_of_week !== cell.day_of_week) ?? [];
        return [{ ...item, cells: cell.subject ? [...remaining, cell] : remaining }];
      });
      await api.saveScheduleBlanks(next);
      blanks.value = next;
    } else {
      const saved = await api.saveScheduleCell(cell).catch(error => {
        if (String(error).includes("__cleared")) return "__cleared" as const;
        throw error;
      });
      const key = keyOf(cell.day_of_week, cell.period);
      if (saved === "__cleared") delete cells.value[key];
      else cells.value[key] = saved;
      emit("changed", populated.value);
    }
    delete colors.value[previousStyleKey];
    if (!remove && (draftColors.value.background || draftColors.value.foreground)) {
      const row = rowDraft.value;
      const styledRow = row && cell.day_of_week === 0 ? { ...row, text: cell.subject } : row;
      colors.value[styleKey(cell.day_of_week, cell.period, styledRow ?? undefined)] = { ...draftColors.value };
    }
    storeColors();
    editingCell.value = false;
  } catch (error) {
    message.error(String(error));
  } finally {
    savingCell.value = false;
  }
}
function confirmClear() {
  dialog.warning({
    title: "清空所有课程",
    content: "将删除一周内的所有课程。已上传的附件和空白行设置会保留。清空后无法撤销。",
    positiveText: "清空所有课程",
    negativeText: "取消",
    async onPositiveClick() {
      if (uploading.value || parsing.value || savingCell.value || clearing.value || editing.value) return;
      clearing.value = true;
      try {
        const count = await api.clearScheduleCells();
        cells.value = {};
        colors.value = Object.fromEntries(Object.entries(colors.value).filter(([key]) => key.startsWith("[")));
        storeColors();
        emit("changed", []);
        message.success(`已清空 ${count} 节课程`);
      } catch (error) {
        message.error(String(error));
      } finally {
        clearing.value = false;
      }
    },
  });
}

async function insertBlank(after: number) {
  try {
    const next = [...blanks.value, { after, text: "" }];
    await api.saveScheduleBlanks(next);
    blanks.value = next;
    openCell(0, after, blanks.value[blanks.value.length - 1]);
  } catch (error) { message.error(String(error)); }
}

async function load() {
  const list: ScheduleCell[] = await api.listScheduleCells();
  const map: Record<string, ScheduleCellPayload> = {};
  for (const c of list) {
    map[keyOf(c.day_of_week, c.period)] = {
      day_of_week: c.day_of_week,
      period: c.period,
      subject: c.subject,
      class_name: c.class_name,
      location: c.location,
      note: c.note,
    };
    const max = Math.max(c.period, periodCount.value);
    if (max > periodCount.value) periodCount.value = Math.min(max, 12);
  }
  cells.value = map;
  files.value = await api.listScheduleFiles();
  for (const f of files.value) {
    if (/(png|jpe?g|gif|bmp|webp|svg)$/i.test(f.file_name)) {
      try {
        const p = await api.scheduleFilePath(f.stored_name);
        fileUrls.value[f.stored_name] = convertFileSrc(p);
      } catch {
        /* ignore */
      }
    }
  }
  blanks.value = await api.getScheduleBlanks();
  emit("changed", populated.value);
}

async function openFile(f: ScheduleFile) {
  try {
    const p = await api.scheduleFilePath(f.stored_name);
    await api.openLocalFile(p);
  } catch (e) {
    window.alert(String(e));
  }
}

const photoDraft = ref<ReturnType<typeof recognizeGrid> | null>(null);
const reviewPhoto = ref(false);
const photoImage = ref("");
const replaceWeek = ref(false);
function addPhotoCell(day = 1, period = 1) {
  photoDraft.value?.cells.push({ day_of_week: day, period, subject: "", class_name: "", location: "", note: "" });
}

async function pickPhoto() {
  parsing.value = true;
  try {
    const [path] = await api.pickAnyFiles(false, "选择课表照片（PNG、JPEG 或 BMP）") ?? [];
    if (!path) return;
    if (!/\.(png|jpe?g|bmp)$/i.test(path)) {
      message.warning("请选择 PNG、JPEG 或 BMP 图片");
      return;
    }
    const extension = path.split(".").pop()?.toLowerCase();
    const mime = extension === "png" ? "image/png" : extension === "bmp" ? "image/bmp" : "image/jpeg";
    const [grid, image] = await Promise.all([api.recognizeSchedulePhoto(path), api.readFileBase64(path)]);
    const draft = recognizeGrid(grid);
    photoImage.value = grid.preview ? "data:image/jpeg;base64,"+grid.preview : `data:${mime};base64,${image}`;
    replaceWeek.value = false;
    if (!draft.cells.length) {
      message.warning("未识别出课程。请裁掉课表外的内容，使用正拍、边框完整的周课表照片或截图。");
    }
    photoDraft.value = draft;
    reviewPhoto.value = true;
  } catch (error) {
    message.error(String(error));
  } finally {
    parsing.value = false;
  }
}

async function importPhoto() {
  const draft = photoDraft.value;
  if (!draft || parsing.value) return;
  parsing.value = true;
  try {
    if(draft.cells.some(c=>!c.subject.trim())) {message.warning("请补齐空白课程名称或移除对应行");return;}
    await api.importSchedulePhoto(draft.cells, draft.blanks.filter(blank => blank.text.trim()), replaceWeek.value);
    reviewPhoto.value = false;
    editing.value = false;
    await load();
    message.success(`已导入 ${draft.cells.length} 项课程安排`);
  } catch (error) {
    message.error(String(error));
  } finally {
    parsing.value = false;
  }
}

async function pickFile() {
  const picked = await api.pickAnyFiles(false, "选择课表文件(图片 / Excel / Word / CSV 等)");
  if (!picked || picked.length === 0) return;
  await uploadPaths(picked);
}

async function removeFile(id: number) {
  await api.deleteScheduleFile(id);
  await load();
}

const previewVisible = computed({
  get: () => previewFile.value !== null,
  set: (v: boolean) => {
    if (!v) previewFile.value = null;
  },
});

function openPreview(f: ScheduleFile) {
  if (fileUrls.value[f.stored_name]) previewFile.value = f.stored_name;
}



function onDrop(ev: DropPayload) {
  if (ev.type === "enter" || ev.type === "over") {
    dragging.value = true;
  } else if (ev.type === "leave") {
    dragging.value = false;
  } else if (ev.type === "drop") {
    dragging.value = false;
    const paths = ev.paths ?? [];
    if (!paths.length) return;
    uploadPaths(paths);
  }
}

const stopDrop = useFileDrop(onDrop);

async function uploadPaths(paths: string[]) {
  if (clearing.value) return;
  if (uploading.value || parsing.value) return;
  uploading.value = true;
  try {
    for (const p of paths) {
      await api.uploadScheduleFile(p);
      const ext = p.split(".").pop()?.toLowerCase() ?? "";
      if (ext === "csv" || ext === "txt" || ext === "xlsx" || ext === "xls") {
        parsing.value = true;
        try {
          const r = await api.parseScheduleFile(p);
          if (r.cells.length) editing.value = false;
          message.info(r.message);
        } finally {
          parsing.value = false;
        }
      } else {
        message.info("已保存为附件,请参照内容在下方网格手动填写。");
      }
    }
  } catch (e) {
    message.error(String(e));
  } finally {
    await load().catch(e => message.error(String(e)));
    uploading.value = false;
  }
}

onMounted(() => {
  load();
});

onUnmounted(() => {
  stopDrop();
});
</script>

<template>
  <div>
    <header class="schedule-header">
      <strong>周课表</strong>
      <n-space :size="6" justify="end" aria-label="周课表操作">
      <n-button size="small" :loading="uploading" :disabled="parsing || clearing || editing" @click="pickFile">导入课表</n-button>
      <n-button size="small" :loading="parsing" :disabled="uploading || editing || clearing" @click="pickPhoto">照片识别课表</n-button>
      <n-button size="small" type="error" secondary :loading="clearing" :disabled="!populated.length || uploading || parsing || editing" @click="confirmClear">一键清空课表</n-button>
      <n-button size="small" type="primary" :disabled="clearing || uploading || parsing" @click="editing = !editing">{{ editing ? "完成编辑" : "编辑课表" }}</n-button>
      </n-space>
    </header>
    <n-space v-if="editing" align="center" size="small" style="margin-bottom:10px">
      <span>点击格子修改</span>
      <n-select v-model:value="periodCount" :options="Array.from({length:12},(_,i)=>({label:(i+1)+'节',value:i+1}))" style="width:80px" />
      <n-select v-model:value="blankAfter" :options="Array.from({length:periodCount},(_,i)=>({label:'第'+(i+1)+'节后',value:i+1}))" style="width:104px" />
      <n-button size="small" @click="insertBlank(blankAfter)">添加空白行</n-button>
    </n-space>
    <WeeklySchedule :lessons="populated" :blanks="blanks" :editing="editing" :periods="periodCount" :cell-style="cellStyle" @edit="openCell"
      v-slot:cell="{ day, period, row }">
      <form v-if="isActiveCell(day, period, row) && draft" class="inline-cell" @submit.prevent="saveDraft()" @keydown.esc.stop="editingCell = false">
        <input v-model="draft.subject" :aria-label="day ? '科目' : '行备注'" :placeholder="day ? '科目' : '行备注'" autofocus />
        <template v-if="day">
          <input v-model="draft.class_name" aria-label="班级" placeholder="班级" />
          <input v-model="draft.location" aria-label="地点" placeholder="地点" />
          <input v-model="draft.note" aria-label="时间或备注" placeholder="时间或备注" />
        </template>
        <label>背景<select v-model="draftColors.background" aria-label="背景颜色"><option v-for="option in colorOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label>
        <label>文字<select v-model="draftColors.foreground" aria-label="字体颜色"><option v-for="option in colorOptions" :key="option.value" :value="option.value">{{ option.label }}</option></select></label>
        <div class="inline-actions">
          <button type="submit" aria-label="保存此格" title="保存此格" :disabled="savingCell">✓</button>
          <button type="button" aria-label="取消编辑" title="取消编辑" :disabled="savingCell" @click="editingCell = false">×</button>
          <button type="button" aria-label="清空此格" title="清空此格" :disabled="savingCell" @click="saveDraft(true)">清</button>
        </div>
      </form>
      <template v-else>
        <button class="schedule-hit" type="button" :aria-label="day ? `${days[day - 1].label}${row?.text || '第' + period + '节'}` : `编辑第${period}节后备注`" @click="openCell(day, period, row)" />
        <template v-if="day && (row ? row.cells?.find(cell => cell.day_of_week === day) : cells[keyOf(day, period)])?.subject">
          <div class="inline-lesson" :class="{ colored: cellStyle(day, period, row).backgroundColor }" :style="{ color: cellStyle(day, period, row).color }">
            <strong>{{ (row ? row.cells?.find(cell => cell.day_of_week === day) : cells[keyOf(day, period)])?.subject }}</strong>
            <span>{{ (row ? row.cells?.find(cell => cell.day_of_week === day) : cells[keyOf(day, period)])?.class_name }}</span>
            <span>{{ cellDetails(day, period, row) }}</span>
          </div>
        </template>
        <span v-else-if="day" class="inline-empty">—</span>
        <span v-else>{{ row?.text.trim() || "—" }}</span>
      </template>
    </WeeklySchedule>

    <n-modal v-model:show="reviewPhoto" preset="card" title="核对照片识别结果" style="width:min(1200px, 95vw)">
      <div v-if="photoDraft" class="photo-review">
        <figure><img :src="photoImage" alt="课表照片" /><div inert><WeeklySchedule :lessons="photoDraft.cells" :blanks="photoDraft.blanks" /></div></figure>
        <div class="photo-rows">
        <p>识别到 {{ photoDraft.cells.length }} 节课，请对照原图核对星期、节次、科目、班级与时间。</p>
        <n-checkbox v-model:checked="replaceWeek">按照片替换整张周课表（清除原课表，保留照片中的空白和间隔）</n-checkbox>
        <p v-if="!replaceWeek">当前模式只更新已列出的星期和节次，其余课程会保留。</p>
        <n-button size="small" @click="addPhotoCell()">补一节课程</n-button>
        <n-space v-for="(cell, index) in photoDraft.cells" :key="index" style="margin-bottom:8px" :wrap="true">
          <n-select v-model:value="cell.day_of_week" :options="days.map(day => ({ value: day.v, label: day.label }))" style="width:94px" aria-label="星期" />
          <input v-model.number="cell.period" type="number" min="1" max="99" aria-label="节次" style="width:56px" />
          <n-input v-model:value="cell.subject" placeholder="课程" style="width:120px" />
          <n-input v-model:value="cell.class_name" placeholder="班级" style="width:110px" />
          <n-input v-model:value="cell.note" placeholder="时间或备注" style="width:150px" />
          <n-button size="small" quaternary @click="photoDraft.cells.splice(index, 1)">移除</n-button>
        </n-space>
        <n-space v-for="(blank, index) in photoDraft.blanks" :key="'break-' + index" style="margin-top:8px">
          <span>{{blank.after ? "第 "+blank.after+" 节后" : "第 1 节前"}}</span>
          <n-input v-model:value="blank.text" placeholder="间隔安排" />
        </n-space>
        </div>
      </div>
      <template #footer>
        <n-space justify="end">
          <n-button :disabled="parsing" @click="reviewPhoto = false">取消</n-button>
          <n-button type="primary" :loading="parsing" :disabled="!photoDraft?.cells.length" @click="importPhoto">确认导入</n-button>
        </n-space>
      </template>
    </n-modal>

    <n-button v-if="files.length" text style="margin-top:8px" @click="showFiles = !showFiles">{{ showFiles ? "收起课表附件" : `课表附件（${files.length}）` }}</n-button>
    <n-card v-if="showFiles" size="small" title="课表文件(附件)" style="margin-bottom: 16px">
      <n-empty v-if="files.length === 0" description="还没有上传课表文件(可点击上传或直接拖入窗口)" style="padding: 16px 0" />
      <n-space :size="10">
        <div v-for="f in files" :key="f.id" style="display: flex; align-items: center; gap: 8px; border: 1px solid #eee; border-radius: 8px; padding: 8px 12px">
          <n-tag size="small" :bordered="false">{{ f.file_type || "文件" }}</n-tag>
          <span style="font-size: 13px">{{ f.file_name }}</span>
          <n-button v-if="fileUrls[f.stored_name]" size="tiny" @click="openPreview(f)">预览</n-button>
          <n-button v-if="supported(f.file_name)" size="tiny" :loading="parsing" @click="importSaved(f)">生成课表</n-button>
          <n-button size="tiny" @click="openFile(f)">打开</n-button>
          <n-popconfirm @positive-click="removeFile(f.id)">
            <template #trigger>
              <n-button size="tiny" type="error" quaternary>删除</n-button>
            </template>
            删除该附件吗?
          </n-popconfirm>
        </div>
      </n-space>
    </n-card>

    <n-modal v-model:show="previewVisible" preset="card" title="课表预览" style="width: 720px">
      <img
        v-if="previewFile && fileUrls[previewFile]"
        :src="fileUrls[previewFile]"
        style="width: 100%; border-radius: 6px"
        alt="课表"
      />
      <template #footer>
        <n-button @click="previewFile = null">关闭</n-button>
      </template>
    </n-modal>

    <!-- 拖拽提示层 -->
    <div
      v-if="dragging"
      style="position: fixed; inset: 0; z-index: 9999; background: rgba(53, 112, 90, 0.12); display: flex; align-items: center; justify-content: center; pointer-events: none; border: 3px dashed #35705a;"
    >
      <div style="background: #fff; padding: 24px 40px; border-radius: 8px; font-size: 16px; font-weight: 600; color: #35705a; box-shadow: 0 4px 20px rgba(0,0,0,0.15)">
        松开鼠标,添加课表文件
      </div>
    </div>
  </div>
</template>

<style scoped>
.schedule-header { display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:8px; margin-bottom:12px; }
.schedule-header > .n-space { margin-left:auto; }
.schedule-hit { position:absolute; inset:0; width:100%; border:0; background:transparent; cursor:pointer; }
.schedule-hit:hover,.schedule-hit:focus-visible { outline:2px solid var(--ty-accent); outline-offset:-2px; }
.inline-lesson { background:var(--ty-tint); color:var(--ty-text); border-radius:6px; padding:clamp(2px,.3vh,4px) 6px; display:grid; gap:0; line-height:1.1; overflow-wrap:anywhere; }
.inline-lesson > span { min-height:1em; }
.inline-lesson.colored { background:transparent; }
.inline-cell label { display:flex; align-items:center; justify-content:space-between; gap:2px; }
.inline-cell select { min-width:0; max-width:100%; font:inherit; color:var(--ty-text); }
.inline-lesson span { font-size:.84em; }
.inline-empty { display:block; text-align:center; padding:4px 0; opacity:.7; }
.inline-cell { display:grid; grid-template-columns:minmax(0,1fr); gap:3px; }
.inline-cell input { box-sizing:border-box; min-width:0; width:100%; font:inherit; color:var(--ty-text); background:var(--ty-surface); border:1px solid var(--ty-border); border-radius:3px; padding:2px 3px; }
.inline-actions { display:flex; flex-wrap:wrap; gap:2px; }
.inline-actions button { font:inherit; color:var(--ty-text); background:var(--ty-tint); border:1px solid var(--ty-border); cursor:pointer; padding:1px 4px; }

.photo-review { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,1.25fr); gap:12px; }
.photo-review figure, .photo-rows { margin:0; max-height:60vh; overflow:auto; }
.photo-review img { display:block; width:100%; min-width:300px; }
</style>
