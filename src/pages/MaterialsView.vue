<script setup lang="ts">
import { computed, ref } from "vue";
import { NButton, NCard, NEmpty, NInput, NModal, NSelect, NSpace, NTag, useMessage } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import { api } from "../api";
import { lessons, levels, type Lesson } from "./materials";

const message = useMessage();
const source = "https://scjydsj.scbdc.edu.cn/ta/ai/iframe/material";
const query = ref("");
const stage = ref<string | null>(null);
const subject = ref<string | null>(null);
const edition = ref<string | null>(null);
const level = ref<string | null>(null);
const options = (values: string[]) => values.map(value => ({ value, label: value }));
const shown = computed(() => lessons.filter(lesson =>
  (!stage.value || stage.value === "小学")
  && (!subject.value || subject.value === "体育")
  && (!edition.value || edition.value === lesson.edition)
  && (!level.value || level.value === lesson.level)
  && (!query.value.trim() || [lesson.title, lesson.goal, lesson.practice].join(" ").includes(query.value.trim()))
));

const kinds = ["教学设计", "课件", "学习任务单"] as const;
type Kind = typeof kinds[number];
interface Section { title: string; body: string }
const active = ref<{ lesson: Lesson; kind: Kind } | null>(null);
const page = ref(0);
const saving = ref(false);

function sections(lesson: Lesson, kind: Kind): Section[] {
  if (kind === "课件") return [
    { title: "今天的目标", body: lesson.goal },
    { title: "准备活动", body: lesson.warmup },
    { title: "看示范 · 动手练", body: lesson.practice },
    { title: "挑战与安全", body: lesson.challenge + "\n\n" + lesson.safety },
    { title: "回顾与评价", body: lesson.check + "\n\n" + lesson.reflection },
  ];
  if (kind === "学习任务单") return [
    { title: "个人信息", body: "班级：__________    姓名：__________    日期：__________" },
    { title: "学习目标", body: lesson.goal },
    { title: "实践任务", body: lesson.task },
    { title: "我的练习记录", body: "第 1 轮：________________\n第 2 轮：________________\n第 3 轮：________________\n同伴建议：____________________________" },
    { title: "课后反思", body: lesson.reflection + "\n\n________________________________________\n________________________________________" },
  ];
  return [
    { title: "学习目标", body: lesson.goal },
    { title: "场地、器材与分组", body: lesson.setup },
    { title: "准备活动 · 约 7 分钟", body: lesson.warmup },
    { title: "技能学习 · 约 18 分钟", body: lesson.practice },
    { title: "分层挑战 · 约 10 分钟", body: lesson.challenge },
    { title: "整理与反馈 · 约 5 分钟", body: "组织学生慢走和放松，再用一个动作要点完成自评。\n" + lesson.check },
    { title: "安全与组织", body: lesson.safety },
  ];
}
const currentSections = computed(() => active.value ? sections(active.value.lesson, active.value.kind) : []);

function choose(lesson: Lesson, kind: Kind) {
  page.value = 0;
  active.value = { lesson, kind };
}
function clearFilters() {
  stage.value = subject.value = edition.value = level.value = null;
  query.value = "";
}
async function openSource() {
  try { await invoke("open_ai_source", { url: source }); }
  catch (error) { message.error(String(error)); }
}
async function openLocal() {
  try {
    const paths = await api.pickAnyFiles(false, "选择本地备课文件");
    if (paths?.[0]) await api.openLocalFile(paths[0]);
  } catch (error) { message.error(String(error)); }
}
function html(text: string) {
  return text.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
}
async function download() {
  if (!active.value || saving.value) return;
  const { lesson, kind } = active.value;
  const title = html(lesson.title + " · " + kind);
  const content = sections(lesson, kind).map(section =>
    '<section><h2>' + html(section.title) + '</h2><p>' + html(section.body) + '</p></section>'
  ).join("");
  const document = '<!doctype html><html lang="zh-CN"><meta charset="utf-8"><title>' + title
    + '</title><style>body{font:16px/1.7 system-ui,sans-serif;max-width:860px;margin:40px auto;color:#18392a;padding:0 24px}p{white-space:pre-wrap}section{break-inside:avoid;padding:8px 0} .slides section{min-height:52vh;padding:7vh 6vw;background:#e8f3ec;margin:24px 0;font-size:26px}.slides section+section{break-before:page}</style><body class="'
    + (kind === "课件" ? "slides" : "") + '"><h1>' + title + '</h1><p>小学 · 体育 · '
    + html(lesson.level + " · " + lesson.edition) + ' · 原创配套参考</p>' + content + '</body></html>';
  saving.value = true;
  try {
    const result = await api.saveBinaryFile(Array.from(new TextEncoder().encode(document)), lesson.title + "-" + kind + ".html");
    message.success(result);
  } catch (error) {
    if (!String(error).includes("取消")) message.error(String(error));
  } finally { saving.value = false; }
}
</script>

<template>
  <main class="materials">
    <header class="material-head">
      <div><h2>备课资料</h2><p>小学体育原创配套资源，可离线查看和下载。</p></div>
      <n-space><n-button @click="openLocal">打开本地资料</n-button><n-button @click="openSource">四川 AI 助教原站</n-button></n-space>
    </header>

    <div class="filters">
      <label>教材版本<n-select v-model:value="edition" :options="options(['人教版', '通用'])" placeholder="全部版本" clearable /></label>
      <label>学段<n-select v-model:value="stage" :options="options(['小学'])" placeholder="全部学段" clearable /></label>
      <label>年级与水平<n-select v-model:value="level" :options="options(levels)" placeholder="全部年级" clearable /></label>
      <label>学科<n-select v-model:value="subject" :options="options(['体育'])" placeholder="全部学科" clearable /></label>
    </div>
    <div class="search-row"><n-input v-model:value="query" placeholder="搜索课题，例如：跳绳" clearable /><n-button @click="clearFilters">重置筛选</n-button></div>
    <p class="count">共 {{ shown.length }} 个课题</p>
    <div class="lesson-grid">
      <n-card v-for="lesson in shown" :key="lesson.title" class="lesson-card" size="small" :title="lesson.title">
        <n-space :size="6">
          <n-tag size="small" type="success" :bordered="false">{{ lesson.edition }}</n-tag>
          <n-tag size="small" :bordered="false">小学 · 体育</n-tag>
          <n-tag size="small" :bordered="false">{{ lesson.level }}</n-tag>
        </n-space>
        <p>{{ lesson.goal }}</p>
        <n-space><n-button v-for="kind in kinds" :key="kind" size="small" secondary @click="choose(lesson, kind)">{{ kind }}</n-button></n-space>
      </n-card>
    </div>
    <n-empty v-if="!shown.length" description="没有符合筛选条件的课题" style="padding:32px" />

    <n-modal :show="!!active" @update:show="value => { if (!value) active = null }">
      <n-card v-if="active" :title="active.lesson.title + ' · ' + active.kind" class="resource-modal" closable @close="active = null">
        <template v-if="active.kind === '课件'">
          <div v-if="currentSections[page]" class="slide" aria-live="polite">
            <h2>{{ currentSections[page].title }}</h2><p>{{ currentSections[page].body }}</p>
          </div>
          <div class="slide-controls">
            <n-button :disabled="page === 0" @click="page--">上一页</n-button>
            <span>{{ page + 1 }} / {{ currentSections.length }}</span>
            <n-button :disabled="page + 1 >= currentSections.length" @click="page++">下一页</n-button>
          </div>
        </template>
        <div v-else class="document-sections">
          <section v-for="block in currentSections" :key="block.title"><h3>{{ block.title }}</h3><p>{{ block.body }}</p></section>
        </div>
        <template #footer><n-button type="primary" :loading="saving" @click="download">下载 HTML</n-button></template>
      </n-card>
    </n-modal>
  </main>
</template>

<style scoped>
.materials { max-width: 1100px; margin: auto; color: #244337; }
.material-head, .search-row, .slide-controls { display:flex; align-items:center; gap:12px; }
.material-head { justify-content:space-between; margin-bottom:18px; flex-wrap:wrap; }
.material-head h2 { margin:0; }
.material-head p { color:#53685d; margin:4px 0 0; }
.filters { display:grid; grid-template-columns:repeat(auto-fit,minmax(170px,1fr)); gap:12px; padding:16px; background:#eff5f1; border-radius:10px; }
.filters label { display:grid; gap:6px; font-weight:600; }
.search-row { margin-top:12px; }
.count { color:#53685d; font-size:13px; }
.lesson-grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(280px,1fr)); gap:12px; }
.lesson-card { border-color:#dce7df; }
.lesson-card p { min-height:46px; }
.resource-modal { width:min(840px,90vw); max-height:90vh; overflow:auto; }
.slide { background:#e9f3ed; border-radius:12px; min-height:250px; padding:30px; font-size:22px; }
.slide h2 { margin-top:0; }
.slide p, .document-sections p { white-space:pre-wrap; line-height:1.75; }
.slide-controls { justify-content:center; padding-top:14px; }
.document-sections h3 { margin-bottom:5px; }
.document-sections p { margin-top:0; }
</style>
