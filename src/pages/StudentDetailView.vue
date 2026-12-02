<script setup lang="ts">
import { h, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  NButton,
  NDataTable,
  NSelect,
  NSpace,
  NTag,
  useDialog,
  useMessage,
  type DataTableColumns,
} from "naive-ui";
import { api } from "../api";
import type { Item, ScoreRecord, Student } from "../types";
import TrendChart from "../components/TrendChart.vue";

const route = useRoute();
const router = useRouter();
const message = useMessage();
const dialog = useDialog();

const studentId = Number(route.params.id);
const classId = Number(route.query.classId);

const student = ref<Student | null>(null);
const items = ref<Item[]>([]);
const itemId = ref<number | null>(null);
const history = ref<ScoreRecord[]>([]);
const loading = ref(false);

async function loadItems() {
  try {
    items.value = await api.listItems();
    if (items.value.length) itemId.value = items.value[0].id;
  } catch (e) {
    message.error(String(e));
  }
}

async function loadStudent() {
  try {
    const list = await api.listStudents(classId);
    student.value = list.find((s) => s.id === studentId) ?? null;
  } catch (e) {
    message.error(String(e));
  }
}

async function loadHistory() {
  if (!itemId.value) {
    history.value = [];
    return;
  }
  loading.value = true;
  try {
    history.value = await api.listStudentHistory(studentId, itemId.value);
  } catch (e) {
    message.error(String(e));
  } finally {
    loading.value = false;
  }
}

function confirmDeleteScore(row: ScoreRecord) {
  dialog.warning({
    title: "删除成绩",
    content: `确定删除 ${row.score_date} 的成绩 ${row.value} 吗?`,
    positiveText: "删除",
    negativeText: "取消",
    onPositiveClick: async () => {
      try {
        await api.deleteScore(row.id);
        message.success("成绩已删除");
        await loadHistory();
      } catch (e) {
        message.error(String(e));
      }
    },
  });
}

const columns: DataTableColumns<ScoreRecord> = [
  { title: "日期", key: "score_date", width: 120 },
  { title: "成绩", key: "value", width: 110 },
  { title: "备注", key: "note", minWidth: 120 },
  {
    title: "操作",
    key: "actions",
    width: 90,
    render(row) {
      return h(
        NButton,
        { size: "small", type: "error", tertiary: true, onClick: () => confirmDeleteScore(row) },
        { default: () => "删除" }
      );
    },
  },
];

watch(itemId, loadHistory);

onMounted(async () => {
  await Promise.all([loadStudent(), loadItems()]);
  await loadHistory();
});
</script>

<template>
  <div>
    <n-space align="center" style="margin-bottom: 12px">
      <n-button quaternary @click="router.back()">← 返回</n-button>
      <h2 style="margin: 0">学生档案</h2>
    </n-space>

    <n-space v-if="student" style="margin-bottom: 12px">
      <n-tag type="primary" size="large">{{ student.name }}</n-tag>
      <n-tag v-if="student.student_no" bordered>学号:{{ student.student_no }}</n-tag>
      <n-tag v-if="student.gender" bordered>{{ student.gender }}</n-tag>
      <n-tag v-if="student.note" type="info" bordered>{{ student.note }}</n-tag>
    </n-space>

    <n-select
      v-model:value="itemId"
      :options="items.map((i) => ({ label: i.name + (i.unit ? ` (${i.unit})` : ''), value: i.id }))"
      style="max-width: 300px; margin-bottom: 12px"
      placeholder="选择项目"
    />

    <TrendChart
      :data="history.map((s) => ({ date: s.score_date, value: s.value }))"
      :name="items.find((i) => i.id === itemId)?.name ?? '成绩'"
      :unit="items.find((i) => i.id === itemId)?.unit"
    />

    <n-data-table
      :columns="columns"
      :data="history"
      :loading="loading"
      :row-key="(r: ScoreRecord) => r.id"
      :bordered="false"
      style="margin-top: 12px"
    />
  </div>
</template>
