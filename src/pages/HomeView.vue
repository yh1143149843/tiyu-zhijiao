<script setup lang="ts">
import { computed, onMounted, onUnmounted, reactive, ref } from "vue";
import { NButton, NCard, NCheckbox, NInput, NModal, NSelect, useMessage } from "naive-ui";
import { useRouter } from "vue-router";
import { api } from "../api";
import { beijingDate, todos } from "../stores/workbench";
import WorkbenchCalendar from "../components/WorkbenchCalendar.vue";
import ScheduleView from "./ScheduleView.vue";
import type { ScheduleCellPayload } from "../types";

const message = useMessage();
const router = useRouter();
const search = ref("");
const loadingSearch = ref(false);
interface SearchHit { label: string; detail: string; date?: string; path?: string }
const directory = ref<SearchHit[]>([]);
let indexed = false;

async function indexDirectory() {
  if (indexed || loadingSearch.value) return;
  loadingSearch.value = true;
  try {
    const [classes, teacher] = await Promise.all([api.listClasses(), api.getTeacherProfile()]);
    const groups = await Promise.all(classes.map(async cls => {
      const students = await api.listStudents(cls.id);
      return [
        { label: cls.name, detail: "班级", path: "/classes/" + cls.id },
        ...students.map(student => ({
          label: student.name,
          detail: [cls.name, student.student_no].filter(Boolean).join(" · "),
          path: "/student/" + student.id,
        })),
      ];
    }));
    directory.value = [...groups.flat(), ...[
      ["经历及职务", teacher.experience],
      ["教育科研成果", teacher.research],
      ["荣誉及证书", teacher.certificates],
      ["教师资料", [teacher.name, teacher.school, teacher.job_title].filter(Boolean).join(" · ")],
    ].filter(([, detail]) => detail).map(([label, detail]) => ({
      label, detail, path: "/settings?tab=profile",
    }))];
    indexed = true;
  } catch (error) {
    message.error("读取搜索资料失败：" + String(error));
  } finally {
    loadingSearch.value = false;
  }
}

const weekdays = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
const searchHits = computed(() => {
  const query = search.value.trim().toLowerCase();
  if (!query) return [];
  const hits: SearchHit[] = [
    ...todos.value.map(todo => ({ label: todo.title, detail: `待办 · ${todo.date} ${todo.time}`, date: todo.date })),
    ...schedule.value.map(lesson => ({ label: lesson.subject, detail: `${weekdays[lesson.day_of_week - 1]}第 ${lesson.period} 节 · ${lesson.class_name || ""} ${lesson.location || ""}`, path: "/" })),
    ...directory.value,
  ];
  const normalize = (text: string) => text.normalize("NFKC").toLowerCase().replace(/\s+/g, "");
  const keyword = normalize(query);
  const terms = query.split(/[\s，、,]+/).map(normalize).filter(Boolean);
  return hits.map(hit => {
    const label = normalize(hit.label);
    const text = label + normalize(hit.detail);
    const score = label === keyword ? 10 : label.startsWith(keyword) ? 8 :
      label.includes(keyword) ? 6 : text.includes(keyword) ? 4 :
      terms.every(term => text.includes(term)) ? 2 : 0;
    return { hit, score };
  }).filter(result => result.score).sort((a, b) => b.score - a.score)
    .slice(0, 20).map(result => result.hit);
});

function openHit(hit: SearchHit) {
  search.value = "";
  if (hit.date) selected.value = new Date(hit.date + "T12:00:00").getTime();
  if (hit.path) void router.push(hit.path);
}
const clock = ref(new Date());
const today = computed(() => beijingDate(clock.value));
const selected = ref(new Date(today.value + "T12:00:00").getTime());
const dateKey = (date: Date) => [
  date.getFullYear(), String(date.getMonth() + 1).padStart(2, "0"), String(date.getDate()).padStart(2, "0"),
].join("-");
const selectedDate = computed(() => dateKey(new Date(selected.value)));
const clockText = computed(() => clock.value.toLocaleTimeString("zh-CN", {
  timeZone: "Asia/Shanghai", hourCycle: "h23", hour: "2-digit", minute: "2-digit", second: "2-digit",
}));
const title = ref("");
const time = ref("08:00");
const schedule = ref<ScheduleCellPayload[]>([]);
const currentTodos = computed(() => todos.value.filter(todo => todo.date === selectedDate.value)
  .sort((a, b) => a.time.localeCompare(b.time)));
const todosByDate = computed(() => {
  const counts = new Map<string, number>();
  for (const todo of todos.value) {
    if (!todo.done) counts.set(todo.date, (counts.get(todo.date) ?? 0) + 1);
  }
  return counts;
});

const lessonsByWeekday = computed(() => {
  const counts = new Map<number, number>();
  for (const lesson of schedule.value) {
    counts.set(lesson.day_of_week, (counts.get(lesson.day_of_week) ?? 0) + 1);
  }
  return counts;
});

function addTodo() {
  const content = title.value.trim();
  if (!content || !/^([01]\d|2[0-3]):[0-5]\d$/.test(time.value)) return;
  todos.value.push({
    id: crypto.randomUUID(), title: content, date: selectedDate.value, time: time.value,
    done: false, reminded: false, remindBefore: 0,
  });
  title.value = "";
}

// ---- 新增待办弹窗 ----
const showAdd = ref(false);
const addForm = reactive({
  title: "",
  date: "",
  time: "08:00",
  remindBefore: 0,
});
const remindOptions = [
  { label: "准时提醒", value: 0 },
  { label: "提前 5 分钟", value: 5 },
  { label: "提前 15 分钟", value: 15 },
  { label: "提前 30 分钟", value: 30 },
  { label: "提前 1 小时", value: 60 },
  { label: "提前 1 天", value: 1440 },
  { label: "不提醒", value: -1 },
];

function openAdd() {
  addForm.title = "";
  addForm.date = selectedDate.value;
  addForm.time = "08:00";
  addForm.remindBefore = 0;
  showAdd.value = true;
}

function saveAdd() {
  const content = addForm.title.trim();
  if (!content || !/^\d{4}-\d{2}-\d{2}$/.test(addForm.date) ||
      !/^([01]\d|2[0-3]):[0-5]\d$/.test(addForm.time)) return;
  todos.value.push({
    id: crypto.randomUUID(), title: content, date: addForm.date, time: addForm.time,
    done: false, reminded: false, remindBefore: addForm.remindBefore,
  });
  selected.value = new Date(addForm.date + "T12:00:00").getTime();
  showAdd.value = false;
  message.success("已添加待办");
}

let timer: ReturnType<typeof setInterval>;
onMounted(async () => {
  timer = setInterval(() => { clock.value = new Date(); }, 1000);

});
onUnmounted(() => clearInterval(timer));
</script>

<template>
  <main class="workbench">
    <header class="workbench-header">
      <h2>工作台</h2>
    <div class="workbench-search">
      <n-input v-model:value="search" clearable placeholder="搜索待办、课程、学生、教师经历" :input-props="{ 'aria-label': '搜索工作台' }" @update:value="indexDirectory" @keydown.esc="search = ''" />
      <div v-if="search.trim()" class="search-results">
        <button class="ai-search" type="button" @click="router.push({ path: '/ai-assistant', query: { q: search.trim(), mode: 'data' } })">
          <strong>让 AI 助手查询</strong><small>用本机工作台数据回答这条问题</small>
        </button>
        <button v-for="(hit, index) in searchHits" :key="index" type="button" @click="openHit(hit)">
          <strong>{{ hit.label }}</strong><small>{{ hit.detail }}</small>
        </button>
        <p v-if="loadingSearch">正在搜索本地资料…</p>
        <p v-else-if="!searchHits.length">没有找到匹配项</p>
      </div>
    </div>
      <div class="clock">
        <span>北京时间 · {{ today }}</span>
        <strong>{{ clockText }}</strong>
      </div>
    </header>
    <div class="workbench-grid">
      <n-card size="small" class="week-card">
        <ScheduleView @changed="schedule = $event" />
      </n-card>
      <aside class="workbench-side">
      <n-card title="日历" size="small" class="calendar">
        <WorkbenchCalendar v-model="selected" :today="today" :todos="todosByDate" :lessons="lessonsByWeekday" />
      </n-card>
      <div class="daily">
        <n-card :title="selectedDate + ' 待办清单'" size="small">
          <template #header-extra>
            <n-button size="small" secondary type="primary" @click="openAdd">＋ 新增</n-button>
          </template>
          <form class="todo-form" @submit.prevent="addTodo">
            <n-input v-model:value="title" placeholder="待办事项" aria-label="待办事项" :maxlength="120" />
            <input v-model="time" type="time" aria-label="提醒时间（北京时间）" required />
            <n-button attr-type="submit" type="primary" :disabled="!title.trim()">添加</n-button>
          </form>
          <p v-if="!currentTodos.length" class="empty">当天暂无待办</p>
          <ul v-else class="entries">
            <li v-for="todo in currentTodos" :key="todo.id">
              <n-checkbox v-model:checked="todo.done">
                <span class="todo-text" :class="{ done: todo.done }">{{ todo.time }} · {{ todo.title }}</span>
                <small class="todo-reminder">{{ remindOptions.find(option => option.value === todo.remindBefore)?.label }}</small>
              </n-checkbox>
              <n-button size="tiny" quaternary @click="todos = todos.filter(item => item.id !== todo.id)">删除</n-button>
            </li>
          </ul>
        </n-card>
      </div>
      </aside>
    </div>

    <n-modal v-model:show="showAdd" preset="card" title="新增待办" class="add-modal" :mask-closable="false">
      <form id="new-todo-form" class="add-form" @submit.prevent="saveAdd">
        <label class="add-field">
          <span class="add-label">待办事项</span>
          <n-input v-model:value="addForm.title" type="textarea" placeholder="请输入待办事项内容"
            :input-props="{ 'aria-label': '待办事项内容' }" :maxlength="500" :autosize="{ minRows: 4, maxRows: 10 }" class="add-title-input" />
        </label>
        <div class="add-row">
          <label class="add-field">
            <span class="add-label">事项日期</span>
            <input v-model="addForm.date" type="date" aria-label="待办日期" required />
          </label>
          <label class="add-field">
            <span class="add-label">事项时间（北京时间）</span>
            <input v-model="addForm.time" type="time" aria-label="事项时间（北京时间）" required />
          </label>
        </div>
        <label class="add-field">
          <span class="add-label">提醒</span>
          <n-select v-model:value="addForm.remindBefore" :options="remindOptions" aria-label="提醒方式" />
        </label>
      </form>
      <template #footer>
        <div class="add-footer">
          <n-button @click="showAdd = false">取消</n-button>
          <n-button type="primary" attr-type="submit" form="new-todo-form" :disabled="!addForm.title.trim()">保存</n-button>
        </div>
      </template>
    </n-modal>
  </main>
</template>

<style scoped>
.workbench { width: 100%; container-type: inline-size; }
.workbench-header { display: flex; justify-content: space-between; align-items: center; gap: 16px; margin-bottom: 16px; }
.workbench-header h2 { margin: 0; font-size: 2em; white-space: nowrap; }
.workbench-side { display: grid; min-width: 0; gap: 10px; }
.clock { display: grid; text-align: right; color: var(--ty-accent); }
.clock strong { font-size: 26px; font-variant-numeric: tabular-nums; }
.workbench-grid { display: grid; grid-template-columns: minmax(0, 1fr) clamp(174px, 29cqi, 390px); gap: clamp(8px, 1.6cqi, 24px); align-items: start; }
.week-card { min-width: 0; }
.week-card :deep(.n-card__content) { min-width: 0; overflow-wrap:anywhere; }
@media (min-width: 1440px) and (min-height: 900px) {
  .week-card :deep(.week) { height: calc(100dvh - 214px); }
  .week-card :deep(.week-break:not(:has(.inline-lesson))), .week-card :deep(.time-block) { height: 2.15em; }
  .week-card :deep(.week thead) { height: 2.15em; }
  .week-card :deep(.week td) { vertical-align: middle; }
}
.daily { display: grid; gap: 16px; min-width: 0; }
.todo-form { display: flex; gap: 6px; flex-wrap: wrap; }
.todo-form .n-input { flex: 1 1 105px; }
.todo-form input { border: 1px solid #dcdedc; border-radius: 4px; padding: 0 5px; }
.empty { color: #626e68; }
.entries { list-style: none; padding: 0; margin: 10px 0 0; }
.entries li { display: flex; justify-content: space-between; gap: 8px; padding: 8px 0; border-bottom: 1px solid #edf0ed; overflow-wrap: anywhere; }
.done { text-decoration: line-through; color: #626e68; }
.workbench-search { position: relative; width: min(360px, 100%); margin-right: auto; min-width: 0; }
.search-results { position: absolute; inset: 100% 0 auto; z-index: 3; max-height: 45vh; overflow: auto; background: var(--ty-surface); color: var(--ty-text); border: 1px solid #dfe8e2; border-radius: 8px; box-shadow: 0 8px 20px #173b2420; }
.search-results button { display: grid; gap: 3px; width: 100%; text-align: left; border: 0; background: var(--ty-surface); color: var(--ty-text); padding: 9px 12px; cursor: pointer; }
.search-results button:hover, .search-results button:focus-visible { background: var(--ty-tint); }
.search-results small { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.search-results p { margin: 10px 12px; }
.daily :deep(.n-card) { min-height: 310px; }
.search-results .ai-search { background: var(--ty-tint); }
.add-modal { width: min(600px, 92vw); }
.todo-text { white-space: pre-wrap; }
.todo-reminder { display: block; color: var(--ty-text); opacity: .72; }
.add-form { display: grid; gap: 16px; }
.add-field { display: grid; gap: 6px; }
.add-label { font-size: 13px; color: #626e68; }
.add-field input[type="date"], .add-field input[type="time"] {
  width: 100%; box-sizing: border-box; border: 1px solid #dcdedc;
  border-radius: 4px; padding: 8px 10px; font-size: 14px; background: var(--ty-surface); color: var(--ty-text);
}
.add-title-input :deep(textarea) { text-align: center; font-size: 16px; line-height: 1.7; }
.add-row { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
.add-footer { display: flex; justify-content: flex-end; gap: 10px; }
@container (max-width: 470px) {
  .workbench-grid { grid-template-columns: minmax(0, 1fr) minmax(125px, 34%); gap:5px; }
  .workbench-side :deep(.n-card__content) { padding:5px; }
}
</style>
