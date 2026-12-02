<script setup lang="ts">
import { computed, h, onMounted, onUnmounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  NButton,
  NDataTable,
  NEmpty,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NSelect,
  NSpace,
  NTag,
  useDialog,
  useMessage,
  type DataTableColumns,
} from "naive-ui";
import { api, type StudentParseRow, type StudentImportRow } from "../api";
import type { ClassItem, Student } from "../types";

const route = useRoute();
const router = useRouter();
const message = useMessage();
const dialog = useDialog();

const classId = Number(route.params.id);
const students = ref<Student[]>([]);
const classes = ref<ClassItem[]>([]);
const targetClassId = ref<number | null>(null);
const loading = ref(false);
const busy = ref(false);
const showModal = ref(false);
const saving = ref(false);
const editing = ref<Student | null>(null);
const form = ref({ student_no: "", name: "", gender: null as string | null, note: "" });

const classInfo = computed(() => classes.value.find((c) => c.id === classId) ?? null);

// ---- 文件导入(选择 / 拖拽)----
const dragging = ref(false);
const showImport = ref(false);
const importBusy = ref(false);
const importFileName = ref("");
const importPath = ref("");
const previewRows = ref<Array<StudentParseRow & { selected: boolean; _key: number }>>([]);

let unlistenDrag: (() => void) | null = null;

async function load() {
  loading.value = true;
  try {
    students.value = await api.listStudents(classId);
  } catch (e) {
    message.error(String(e));
  } finally {
    loading.value = false;
  }
}

async function loadClasses() {
  try {
    classes.value = await api.listClasses();
  } catch (e) {
    message.error(String(e));
  }
}

function openCreate() {
  editing.value = null;
  form.value = { student_no: "", name: "", gender: null, note: "" };
  showModal.value = true;
}

function openEdit(s: Student) {
  editing.value = s;
  form.value = { student_no: s.student_no ?? "", name: s.name, gender: s.gender, note: s.note ?? "" };
  showModal.value = true;
}

async function save() {
  if (!form.value.name.trim()) {
    message.warning("请输入学生姓名");
    return;
  }
  saving.value = true;
  try {
    const payload = {
      class_id: classId,
      student_no: form.value.student_no,
      name: form.value.name,
      gender: form.value.gender ?? "",
      note: form.value.note,
    };
    if (editing.value) {
      await api.updateStudent(editing.value.id, payload);
      message.success("学生信息已更新");
    } else {
      await api.createStudent(payload);
      message.success("学生已添加");
    }
    showModal.value = false;
    await load();
  } catch (e) {
    message.error(String(e));
  } finally {
    saving.value = false;
  }
}

async function exportStudents() {
  busy.value = true;
  try {
    const s = await api.exportStudentsCsv(classId);
    message.success(s);
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消导出") : message.error(msg);
  } finally {
    busy.value = false;
  }
}

/** 点击按钮选择名单文件(多格式) */
async function pickFile() {
  busy.value = true;
  try {
    const p = await api.pickStudentsFile();
    if (p) await openPreview(p);
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消选择") : message.error(msg);
  } finally {
    busy.value = false;
  }
}

/** 解析文件并打开预览(勾选/编辑/选择目标班级后确认导入) */
async function openPreview(path: string) {
  importBusy.value = true;
  try {
    const rows = await api.parseStudentsFile(path);
    if (!rows.length) {
      message.warning("文件中没有识别到学生行,请检查文件内容");
      return;
    }
    const name = path.split(/[\\/]/).pop() ?? path;
    importFileName.value = name;
    importPath.value = path;
    previewRows.value = rows.map((r, i) => ({ ...r, selected: r.ok, _key: i }));
    targetClassId.value = classId;
    showImport.value = true;
  } catch (e) {
    message.error(String(e));
  } finally {
    importBusy.value = false;
  }
}

function toggleRow(key: number) {
  const row = previewRows.value.find((r) => r._key === key);
  if (row) row.selected = !row.selected;
}

function removeRow(key: number) {
  previewRows.value = previewRows.value.filter((r) => r._key !== key);
}

/** 确认导入(只导入勾选且有效的行;可导入到当前或其它班级) */
async function confirmImport() {
  if (!targetClassId.value) {
    message.warning("请选择导入的目标班级");
    return;
  }
  const rows: StudentImportRow[] = previewRows.value
    .filter((r) => r.selected && r.ok && r.name.trim())
    .map((r) => ({
      student_no: r.student_no?.trim() || null,
      name: r.name.trim(),
      gender: r.gender?.trim() || null,
      note: r.note?.trim() || null,
      status: r.status?.trim() || null,
    }));
  if (!rows.length) {
    message.warning("请至少勾选一条可识别的学生记录");
    return;
  }
  importBusy.value = true;
  try {
    const r = await api.importStudentsRows(targetClassId.value, rows);
    message.success(r.message);
    showImport.value = false;
    await load();
  } catch (e) {
    message.error(String(e));
  } finally {
    importBusy.value = false;
  }
}

/** 拖拽:文件进入窗口时显示提示层 */
function initDragDrop() {
  const wv = getCurrentWebview();
  wv
    .onDragDropEvent((event: any) => {
      const t = event.payload?.type;
      if (t === "enter" || t === "over") {
        dragging.value = true;
        event.preventDefault?.();
      } else if (t === "leave") {
        dragging.value = false;
      } else if (t === "drop") {
        dragging.value = false;
        event.preventDefault?.();
        const paths: string[] = event.payload?.paths ?? [];
        if (!paths.length) return;
        const p = paths[0];
        if (importBusy.value) return;
        openPreview(p);
      }
    })
    .then((fn) => {
      unlistenDrag = fn;
    })
    .catch((e) => console.warn("拖拽监听未生效:", e));
}

function confirmDelete(s: Student) {
  dialog.warning({
    title: "删除学生",
    content: `确定删除学生"${s.name}"吗?其全部成绩将一并删除,此操作不可恢复。`,
    positiveText: "删除",
    negativeText: "取消",
    onPositiveClick: async () => {
      try {
        await api.deleteStudent(s.id);
        message.success("学生已删除");
        await load();
      } catch (e) {
        message.error(String(e));
      }
    },
  });
}

const columns: DataTableColumns<Student> = [
  { title: "学号", key: "student_no", width: 110 },
  { title: "姓名", key: "name", minWidth: 120 },
  {
    title: "性别",
    key: "gender",
    width: 80,
    render(row) {
      return row.gender ? h(NTag, { size: "small", bordered: false }, { default: () => row.gender }) : "";
    },
  },
  { title: "状态", key: "status", width: 80 },
  { title: "备注", key: "note", minWidth: 160 },
  {
    title: "操作",
    key: "actions",
    width: 230,
    render(row) {
      return h(NSpace, { size: 6 }, {
        default: () => [
          h(
            NButton,
            {
              size: "small",
              type: "primary",
              onClick: () => router.push({ path: `/student/${row.id}`, query: { classId } }),
            },
            { default: () => "成绩与趋势" }
          ),
          h(
            NButton,
            { size: "small", secondary: true, onClick: () => openEdit(row) },
            { default: () => "编辑" }
          ),
          h(
            NButton,
            { size: "small", type: "error", tertiary: true, onClick: () => confirmDelete(row) },
            { default: () => "删除" }
          ),
        ],
      });
    },
  },
];

onMounted(() => {
  load();
  loadClasses();
  initDragDrop();
});

onUnmounted(() => {
  unlistenDrag?.();
});
</script>

<template>
  <div style="position: relative">
    <n-space align="center" style="margin-bottom: 4px">
      <n-button quaternary @click="router.push('/classes')">← 返回班级列表</n-button>
      <h2 style="margin: 0">班级详情</h2>
      <n-button
        type="primary"
        @click="router.push({ path: '/scores', query: { classId } })"
      >
        去录成绩
      </n-button>
      <n-button secondary @click="openCreate" type="primary">手动添加学生</n-button>
      <n-button secondary :loading="busy" @click="pickFile">导入名单文件(Excel/Word/CSV)</n-button>
      <n-button secondary :loading="busy" @click="exportStudents">导出名单CSV</n-button>
    </n-space>
    <div v-if="classInfo" style="margin: 0 0 12px; font-size: 13px; color: #555">
      班主任:<b>{{ classInfo.teacher_name || "—" }}</b>
      <span v-if="classInfo.teacher_phone" style="margin-left: 6px">{{ classInfo.teacher_phone }}</span>
      <span style="margin: 0 12px">|</span>
      辅导员:<b>{{ classInfo.counselor_name || "—" }}</b>
      <span v-if="classInfo.counselor_phone" style="margin-left: 6px">{{ classInfo.counselor_phone }}</span>
    </div>

    <n-data-table
      :columns="columns"
      :data="students"
      :loading="loading"
      :row-key="(r: Student) => r.id"
      :bordered="false"
    />
    <n-empty
      v-if="!loading && !students.length"
      description="暂无学生:点「手动添加学生」逐个录入,或将 Excel / Word / CSV 名单文件直接拖进本窗口批量导入(按表头只录入:学号,姓名,性别,状态,备注,其它列忽略)"
      style="margin-top: 16px"
    />

    <n-modal
      v-model:show="showModal"
      preset="card"
      :title="editing ? '编辑学生' : '添加学生'"
      style="max-width: 480px"
    >
      <n-form label-placement="left" label-width="70">
        <n-form-item label="学号">
          <n-input v-model:value="form.student_no" placeholder="如:20260101(可留空)" />
        </n-form-item>
        <n-form-item label="姓名" required>
          <n-input v-model:value="form.name" placeholder="学生姓名" />
        </n-form-item>
        <n-form-item label="性别">
          <n-select
            v-model:value="form.gender"
            :options="[
              { label: '男', value: '男' },
              { label: '女', value: '女' },
            ]"
            clearable
            placeholder="选择性别"
          />
        </n-form-item>
        <n-form-item label="备注">
          <n-input v-model:value="form.note" placeholder="如:体委 / 免修申请等(可留空)" />
        </n-form-item>
      </n-form>
      <template #footer>
        <n-space justify="end">
          <n-button @click="showModal = false">取消</n-button>
          <n-button type="primary" :loading="saving" @click="save">保存</n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 导入预览弹窗:勾选 / 修改内容后确认导入 -->
    <n-modal
      v-model:show="showImport"
      preset="card"
      title="导入学生名单 - 预览确认"
      style="max-width: 860px"
    >
      <div style="margin-bottom: 10px; font-size: 13px; color: #555">
        文件:<b>{{ importFileName }}</b> → 导入到班级
        <n-select
          v-model:value="targetClassId"
          :options="classes.map((c) => ({ label: c.name, value: c.id }))"
          style="width: 200px; display: inline-flex; vertical-align: middle; margin: 0 4px"
          size="small"
        />
        (可修改目标班级)。可勾选要导入的行、直接修改学号 / 姓名 / 性别 / 状态 / 备注;
        <span style="color: #b00020">标红行无法识别</span>,确认后按学号自动更新已有学生,其余新增。
        <div style="margin-top: 4px; color: #888">
          按表头列名只录入:学号 · 姓名 · 性别 · 状态 · 备注,表格里的其它列一律不录入。
        </div>
      </div>
      <div style="max-height: 400px; overflow: auto; border: 1px solid #e0e0e0; border-radius: 6px">
        <table style="width: 100%; border-collapse: collapse; font-size: 13px">
          <thead>
            <tr style="background: #f5f7fa; position: sticky; top: 0">
              <th style="padding: 8px; text-align: center; border-bottom: 1px solid #e0e0e0">勾选</th>
              <th style="padding: 8px; border-bottom: 1px solid #e0e0e0">学号</th>
              <th style="padding: 8px; border-bottom: 1px solid #e0e0e0">姓名</th>
              <th style="padding: 8px; border-bottom: 1px solid #e0e0e0">性别</th>
              <th style="padding: 8px; border-bottom: 1px solid #e0e0e0">状态</th>
              <th style="padding: 8px; border-bottom: 1px solid #e0e0e0">备注</th>
              <th style="padding: 8px; border-bottom: 1px solid #e0e0e0"></th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="row in previewRows"
              :key="row._key"
              :style="{ background: row.ok ? '#fff' : '#fff0f0' }"
            >
              <td style="padding: 4px 8px; text-align: center">
                <input type="checkbox" :checked="row.selected" :disabled="!row.ok" @change="toggleRow(row._key)" />
              </td>
              <td style="padding: 4px 8px">
                <input
                  v-model="row.student_no"
                  style="width: 100px; padding: 4px; border: 1px solid #d9d9d9; border-radius: 4px"
                  placeholder="可留空"
                />
              </td>
              <td style="padding: 4px 8px">
                <input
                  v-model="row.name"
                  style="width: 120px; padding: 4px; border: 1px solid #d9d9d9; border-radius: 4px"
                />
              </td>
              <td style="padding: 4px 8px">
                <select
                  v-model="row.gender"
                  style="width: 72px; padding: 4px; border: 1px solid #d9d9d9; border-radius: 4px"
                >
                  <option value="">-</option>
                  <option value="男">男</option>
                  <option value="女">女</option>
                </select>
              </td>
              <td style="padding: 4px 8px">
                <select
                  v-model="row.status"
                  style="width: 76px; padding: 4px; border: 1px solid #d9d9d9; border-radius: 4px"
                >
                  <option value="">-</option>
                  <option value="在班">在班</option>
                  <option value="转出">转出</option>
                </select>
              </td>
              <td style="padding: 4px 8px">
                <input
                  v-model="row.note"
                  style="width: 140px; padding: 4px; border: 1px solid #d9d9d9; border-radius: 4px"
                  placeholder="可留空"
                />
              </td>
              <td style="padding: 4px 8px">
                <span v-if="row.ok" style="color: #18a058">可识别</span>
                <span v-else style="color: #b00020">无法识别</span>
              </td>
              <td style="padding: 4px 8px; text-align: center">
                <a href="javascript:;" style="color: #d03050" @click="removeRow(row._key)">移除</a>
              </td>
            </tr>
          </tbody>
        </table>
      </div>
      <template #footer>
        <n-space justify="end">
          <n-button @click="showImport = false">取消</n-button>
          <n-button type="primary" :loading="importBusy" @click="confirmImport">
            导入勾选的 {{ previewRows.filter((r) => r.selected && r.ok).length }} 人
          </n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 拖拽提示层 -->
    <div
      v-if="dragging"
      style="
        position: fixed; inset: 0; z-index: 2000;
        background: rgba(24, 160, 88, 0.08);
        border: 3px dashed #18a058;
        display: flex; align-items: center; justify-content: center;
        pointer-events: none;
      "
    >
      <div style="background: #fff; padding: 28px 48px; border-radius: 12px; box-shadow: 0 8px 30px rgba(0,0,0,.15); text-align: center">
        <div style="font-size: 34px">📄</div>
        <div style="font-size: 16px; font-weight: 600; margin-top: 8px">松开鼠标,导入学生名单</div>
        <div style="font-size: 13px; color: #888; margin-top: 4px">支持 Excel / Word / CSV / 文本,导入前可预览和修改</div>
      </div>
    </div>
  </div>
</template>
