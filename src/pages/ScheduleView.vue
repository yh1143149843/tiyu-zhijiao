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
const savingAll = ref(false);
const clearing = ref(false);
const pendingCellSaves = new Set<ReturnType<typeof api.saveScheduleCell>>();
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

function cellAt(day: number, period: number): ScheduleCellPayload {
  const k = keyOf(day, period);
  if (!cells.value[k]) {
    cells.value[k] = { day_of_week: day, period, subject: "", class_name: "", location: "", note: "" };
  }
  return cells.value[k];
}

/** 输入失焦后自动保存;科目为空则删除该格 */
async function saveCell(day: number, period: number) {
  if (clearing.value) return;
  const c = cellAt(day, period);
  const saving = api.saveScheduleCell({ ...c });
  pendingCellSaves.add(saving);
  try {
    await saving;
  } catch (e) {
    const msg = String(e);
    if (msg.includes("__cleared")) {
      delete cells.value[keyOf(day, period)];
    } else {
      message.error(String(e));
    }
  } finally {
    pendingCellSaves.delete(saving);
  }
}

function confirmClear() {
  dialog.warning({
    title: "清空所有课程",
    content: "将删除一周内的所有课程。已上传的附件和空白行设置会保留。清空后无法撤销。",
    positiveText: "清空所有课程",
    negativeText: "取消",
    async onPositiveClick() {
      if (uploading.value || parsing.value || savingAll.value || clearing.value || editing.value) return;
      clearing.value = true;
      try {
        await Promise.allSettled(pendingCellSaves);
        const count = await api.clearScheduleCells();
        cells.value = {};
        message.success(`已清空 ${count} 节课程`);
      } catch (error) {
        message.error(String(error));
      } finally {
        clearing.value = false;
      }
    },
  });
}

/** 保存全部:遍历所有非空格子批量落库 */
async function saveAll() {
  savingAll.value = true;
  try {
    let count = 0;
    for (const k of Object.keys(cells.value)) {
      const c = cells.value[k];
      if (c.subject.trim()) {
        await api.saveScheduleCell({ ...c });
        count++;
      }
    }
    await saveBlanks();
    message.success(`已保存 ${count} 节课表(空格备注同步保存)`);
  } catch (e) {
    message.error(String(e));
  } finally {
    savingAll.value = false;
  }
}

// ---- 空格行(两节之间插入空白行,填写其他安排) ----
async function loadBlanks() {
  try {
    blanks.value = await api.getScheduleBlanks();
  } catch {
    blanks.value = [];
  }
}

async function saveBlanks() {
  try {
    await api.saveScheduleBlanks(blanks.value.filter((b) => b.after >= 0 && b.after <= periodCount.value));
  } catch (e) {
    message.error(String(e));
  }
}

function insertBlank(after: number) {
  blanks.value.push({ after, text: "" });
  saveBlanks();
}

function updateBlank(idx: number, text: string) {
  blanks.value[idx].text = text;
  saveBlanks();
}

function removeBlank(idx: number) {
  blanks.value.splice(idx, 1);
  saveBlanks();
}

const blanksAfter = (p: number) =>
  blanks.value.filter((b) => b.after === p);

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
  await loadBlanks();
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
    photoImage.value = `data:${mime};base64,${image}`;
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

const gridStyle = (day: number, period: number) => {
  const s = cellAt(day, period);
  return s.subject ? { background: "#E4F2E9" } : {};
};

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
    <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px">
      <div>
        <h2 style="margin: 0">我的课表</h2>
        <p style="color: #5f6670; margin: 4px 0 0; font-size: 13px">
          导入 Excel 或 CSV，自动按星期和节次生成周课表。
        </p>
      </div>
      <n-space>
        <n-button :loading="uploading" :disabled="parsing || clearing" @click="pickFile">导入课表</n-button>
        <n-button :loading="parsing" :disabled="uploading || editing || clearing" @click="pickPhoto">照片识别课表</n-button>
        <n-button v-if="!editing" type="error" secondary :loading="clearing" :disabled="!populated.length || uploading || parsing || savingAll" @click="confirmClear">一键清空课表</n-button>
        <n-button :disabled="clearing" @click="editing = !editing">{{ editing ? "返回周课表" : "编辑课表" }}</n-button>
        <n-button v-if="editing" type="primary" :loading="savingAll" @click="saveAll">保存全部课表</n-button>
      </n-space>
    </div>

    <n-modal v-model:show="reviewPhoto" preset="card" title="核对照片识别结果" style="width:min(1200px, 95vw)">
      <div v-if="photoDraft" class="photo-review">
        <figure><img :src="photoImage" alt="待识别的原始课表照片" /></figure>
        <div class="photo-rows">
        <p>对照原图，补齐漏识别的课程，核对科目、班级与时间。</p>
        <n-checkbox v-model:checked="replaceWeek">替换整张周课表（包含间隔）</n-checkbox>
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
          <span>第 {{ blank.after }} 节后</span>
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

    <n-card v-if="!editing" size="small" title="周课表" style="margin-bottom:16px">
      <WeeklySchedule :lessons="populated" :blanks="blanks" />
    </n-card>

    <n-card size="small" title="课表文件(附件)" style="margin-bottom: 16px">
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

    <n-card v-if="editing" size="small">
      <template #header>
        <div style="display: flex; align-items: center; justify-content: space-between">
          <span>课表编排(点击格子填写科目,留空并移出即删除该格;每节后可插入空白行)</span>
          <n-space align="center" :size="8">
            <span style="font-size: 13px; color: #5f6670">节次:</span>
            <n-select
              v-model:value="periodCount"
              :options="[4,5,6,7,8,9,10,11,12].map((n) => ({ label: n + '节', value: n }))"
              style="width: 96px"
            />
          </n-space>
        </div>
      </template>

      <div style="overflow-x: auto">
        <table style="width: 100%; border-collapse: collapse; min-width: 760px">
          <thead>
            <tr>
              <th style="width: 64px; padding: 8px; border: 1px solid #eee; background: #fafafa">节次</th>
              <th v-for="d in days" :key="d.v" style="padding: 8px; border: 1px solid #eee; background: #fafafa">
                {{ d.label }}
              </th>
            </tr>
          </thead>
          <tbody>
            <template v-for="p in periodCount" :key="p">
              <tr>
                <td style="text-align: center; padding: 8px; border: 1px solid #eee; color: #5f6670; font-size: 13px">
                  第{{ p }}节
                </td>
                <td v-for="d in days" :key="d.v" style="padding: 4px; border: 1px solid #eee" :style="gridStyle(d.v, p)">
                  <n-input
                    :value="cellAt(d.v, p).subject"
                    size="small"
                    placeholder="科目"
                    @update:value="(v) => { cellAt(d.v, p).subject = v ?? '' }"
                    @blur="saveCell(d.v, p)"
                  />
                  <n-input
                    :value="cellAt(d.v, p).class_name"
                    size="tiny"
                    placeholder="班级(选填)"
                    style="margin-top: 2px"
                    @update:value="(v) => { cellAt(d.v, p).class_name = v ?? '' }"
                    @blur="saveCell(d.v, p)"
                  />
                  <n-input
                    :value="cellAt(d.v, p).location"
                    size="tiny"
                    placeholder="地点(选填)"
                    style="margin-top: 2px"
                    @update:value="(v) => { cellAt(d.v, p).location = v ?? '' }"
                    @blur="saveCell(d.v, p)"
                  />
                </td>
              </tr>
              <!-- 空格行:第 p 节之后的空白行 -->
              <tr v-for="(b, bi) in blanksAfter(p)" :key="'blank-' + p + '-' + bi" style="background: #fbfaf7">
                <td style="text-align: center; padding: 4px; border: 1px solid #eee; color: #9a6a2f; font-size: 12px">
                  空档
                </td>
                <td colspan="7" style="padding: 4px; border: 1px solid #eee">
                  <n-space align="center" :size="6">
                    <span style="font-size: 12px; color: #9a6a2f; white-space: nowrap">第{{ p }}节后</span>
                    <n-input
                      :value="b.text"
                      size="small"
                      placeholder="填写其他安排,如:课间操 / 眼保健操 / 大课间……"
                      style="flex: 1"
                      @update:value="(v) => updateBlank(bi, v ?? '')"
                    />
                    <n-button size="tiny" type="error" quaternary @click="removeBlank(bi)">删除空行</n-button>
                  </n-space>
                </td>
              </tr>
              <!-- 插入空行按钮 -->
              <tr v-if="p < periodCount" :key="'addblank-' + p">
                <td></td>
                <td colspan="7" style="padding: 2px; border: 1px solid #eee">
                  <n-button size="tiny" text type="info" @click="insertBlank(p)" style="padding-left: 8px">
                    + 在第{{ p }}节后插入空行
                  </n-button>
                </td>
              </tr>
            </template>
          </tbody>
        </table>
      </div>
      <div style="color: #a0a4a0; font-size: 12px; margin-top: 10px">
        提示:输入内容后点其它格子或点「保存全部课表」都会落库;空格行文字自动保存。修改节次数量只会增减显示的行,已保存课程不受影响。
      </div>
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
.photo-review { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,1.25fr); gap:12px; }
.photo-review figure, .photo-rows { margin:0; max-height:60vh; overflow:auto; }
.photo-review img { display:block; width:100%; min-width:300px; }
</style>
