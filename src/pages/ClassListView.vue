<script setup lang="ts">
import { h, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  NButton,
  NDataTable,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NSelect,
  NSpace,
  useDialog,
  useMessage,
  type DataTableColumns,
} from "naive-ui";
import { api } from "../api";
import { STANDARD_GRADES } from "../utils/standard";
import type { ClassItem } from "../types";

const router = useRouter();
const message = useMessage();
const dialog = useDialog();

const rows = ref<ClassItem[]>([]);
const loading = ref(false);
const showModal = ref(false);
const saving = ref(false);
const editing = ref<ClassItem | null>(null);
const form = ref({
  name: "",
  grade: "",
  semester: "",
  teacher_name: "",
  teacher_phone: "",
  counselor_name: "",
  counselor_phone: "",
});

async function load() {
  loading.value = true;
  try {
    rows.value = await api.listClasses();
  } catch (e) {
    message.error(String(e));
  } finally {
    loading.value = false;
  }
}

const gradeOptions = () => [
  { label: "未设置(标准分无法计算)", value: "" },
  ...STANDARD_GRADES.map((g) => ({ label: g, value: g })),
];

function openCreate() {
  editing.value = null;
  form.value = {
    name: "",
    grade: "",
    semester: "",
    teacher_name: "",
    teacher_phone: "",
    counselor_name: "",
    counselor_phone: "",
  };
  showModal.value = true;
}

function openEdit(row: ClassItem) {
  editing.value = row;
  form.value = {
    name: row.name,
    grade: row.grade ?? "",
    semester: row.semester ?? "",
    teacher_name: row.teacher_name ?? "",
    teacher_phone: row.teacher_phone ?? "",
    counselor_name: row.counselor_name ?? "",
    counselor_phone: row.counselor_phone ?? "",
  };
  showModal.value = true;
}

async function save() {
  if (!form.value.name.trim()) {
    message.warning("请输入班级名称");
    return;
  }
  saving.value = true;
  try {
    if (editing.value) {
      await api.updateClass(editing.value.id, form.value);
      message.success("班级已更新");
    } else {
      await api.createClass(form.value);
      message.success("班级已创建");
    }
    showModal.value = false;
    await load();
  } catch (e) {
    message.error(String(e));
  } finally {
    saving.value = false;
  }
}

function confirmDelete(row: ClassItem) {
  dialog.warning({
    title: "删除班级",
    content: `确定删除"${row.name}"吗?该班学生及其全部成绩将一并删除,此操作不可恢复。`,
    positiveText: "删除",
    negativeText: "取消",
    onPositiveClick: async () => {
      try {
        await api.deleteClass(row.id);
        message.success("班级已删除");
        await load();
      } catch (e) {
        message.error(String(e));
      }
    },
  });
}

const columns: DataTableColumns<ClassItem> = [
  { title: "班级", key: "name", width: "10%" },
  {
    title: "年级",
    key: "grade",
    width: "9%",
    render(row) {
      const g = row.grade ?? "";
      if (!g) return h("span", { style: "color:#d03050" }, "未设置");
      if (!STANDARD_GRADES.includes(g)) {
        return h("span", { style: "color:#d03050" }, `⚠ ${g}(无法算标准分)`);
      }
      return g;
    },
  },
  { title: "学期", key: "semester", width: "10.5%" },
  { title: "在班人数", key: "student_count", width: "9.5%" },
  {
    title: "班主任",
    key: "teacher",
    render(row) {
      const t = row.teacher_name ?? "";
      const p = row.teacher_phone ?? "";
      if (!t && !p) return h("span", { style: "color:#bbb" }, "—");
      return h("div", [t, p ? h("small", { style: "display:block;font-size:12px" }, p) : null]);
    },
  },
  {
    title: "辅导员",
    key: "counselor",
    render(row) {
      const t = row.counselor_name ?? "";
      const p = row.counselor_phone ?? "";
      if (!t && !p) return h("span", { style: "color:#bbb" }, "—");
      return h("div", [t, p ? h("small", { style: "display:block;font-size:12px" }, p) : null]);
    },
  },
  { title: "最近录入", key: "last_score_date", width: "13.5%" },
  {
    title: "操作",
    key: "actions",
    width: 182,
    render(row) {
      return h(NSpace, { size: 5, wrap: false }, {
        default: () => [
          h(
            NButton,
            { size: "small", type: "primary", onClick: () => router.push(`/classes/${row.id}`) },
            { default: () => "学生名单" }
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

onMounted(load);
</script>

<template>
  <div>
    <n-space justify="space-between" align="center" style="margin-bottom: 14px">
      <h2 style="margin: 0">我的班级</h2>
      <n-button type="primary" @click="openCreate">新建班级</n-button>
    </n-space>

    <n-data-table
      class="class-table"
      size="small"
      table-layout="fixed"
      :columns="columns"
      :data="rows"
      :loading="loading"
      :row-key="(r: ClassItem) => r.id"
      :bordered="false"
    />

    <n-modal v-model:show="showModal" preset="card" :title="editing ? '编辑班级' : '新建班级'" style="max-width: 520px">
      <n-form label-placement="left" label-width="100">
        <n-form-item label="班级名称" required>
          <n-input v-model:value="form.name" placeholder="如:初二(3)班" />
        </n-form-item>
        <n-form-item label="年级">
          <n-select
            v-model:value="form.grade"
            :options="gradeOptions()"
            placeholder="选择年级(用于按国家体测标准算分)"
            style="width: 100%"
          />
        </n-form-item>
        <n-form-item label="学期">
          <n-input v-model:value="form.semester" placeholder="如:2026秋" />
        </n-form-item>
        <n-form-item label="班主任姓名">
          <n-input v-model:value="form.teacher_name" placeholder="可留空" />
        </n-form-item>
        <n-form-item label="班主任电话">
          <n-input v-model:value="form.teacher_phone" placeholder="可留空" />
        </n-form-item>
        <n-form-item label="辅导员姓名">
          <n-input v-model:value="form.counselor_name" placeholder="可留空" />
        </n-form-item>
        <n-form-item label="辅导员电话">
          <n-input v-model:value="form.counselor_phone" placeholder="可留空" />
        </n-form-item>
      </n-form>
      <template #footer>
        <n-space justify="end">
          <n-button @click="showModal = false">取消</n-button>
          <n-button type="primary" :loading="saving" @click="save">保存</n-button>
        </n-space>
      </template>
    </n-modal>
  </div>
</template>

<style scoped>
.class-table :deep(.n-data-table-th),
.class-table :deep(.n-data-table-td) {
  padding: 10px 6px;
  overflow-wrap: anywhere;
}
.class-table :deep(.n-button) {
  padding: 0 8px;
  font-size: 13px;
}
.class-table :deep(.n-data-table-td:nth-last-child(2)) {
  white-space: nowrap;
  font-size: min(14px, 1em);
  font-variant-numeric: tabular-nums;
}
</style>
