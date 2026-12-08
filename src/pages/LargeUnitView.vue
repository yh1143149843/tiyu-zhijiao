<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { NAlert, NButton, NCard, NInput, NModal, NSelect, NSpace, useMessage } from "naive-ui";
import { api } from "../api";
import { useRouter } from "vue-router";
import { basketballDesign, basketballTemplate } from "../utils/basketballUnit";
import { offlineDesign } from "../utils/largeUnit";

const key = "tiyu.large-unit.v1";
const request = ref("");
const title = ref("");
const content = ref("");
const archivedId = ref(0);
const engine = ref<"offline" | "ai">("offline");
let saved: { request?: string; title?: string; content?: string; archivedId?: number; designTemplate?: string } = {};
try { saved = JSON.parse(localStorage.getItem(key) ?? "{}") ?? {}; } catch { /* use empty draft */ }
request.value = saved.request ?? "";
title.value = saved.title ?? "";
content.value = saved.content ?? "";
archivedId.value = saved.archivedId ?? 0;
const designTemplate = ref(saved.designTemplate ?? "auto");
watch([request,title,content,archivedId,designTemplate], () => {
  localStorage.setItem(key,JSON.stringify({request:request.value,title:title.value,content:content.value,archivedId:archivedId.value,designTemplate:designTemplate.value}));
}, {flush:"sync"});
const message = useMessage();
const status = ref("");
const busy = ref(false);
const saving = ref(false);
const router = useRouter();
function openPptMaster() {
  sessionStorage.setItem("tiyu.ppt-master.handoff", JSON.stringify({ title: title.value, content: content.value }));
  void router.push("/ppt-master");
}
const lessonMinutes = ref("40");
const classContext = ref("");
const standard = "https://www.moe.gov.cn/srcsite/A26/s8001/202204/t20220420_619921.html";
const ready = computed(() => !!title.value.trim() && !!content.value.trim());
const designs = [
  { id: "auto", title: "按主题匹配", detail: "输入教学需求后自动识别" },
  { id: "basketball", title: basketballTemplate, detail: "18 课时 · 每课都有独立教案" },
  { id: "sprint", title: "50 米快速跑", detail: "6 课时 · 起跑、加速、冲线与评价" },
  { id: "rope", title: "跳绳", detail: "4 课时 · 节奏、过绳、连续跳与挑战" },
] as const;
type CustomTemplate = { id: string; title: string; body: string };
const templatesKey = "tiyu.large-unit.templates";
const customTemplates = ref<CustomTemplate[]>([]);
try {
  const items = JSON.parse(localStorage.getItem(templatesKey) ?? "[]");
  if (Array.isArray(items)) customTemplates.value = items;
} catch { /* start with an empty library */ }
const selectedCustom = computed(() => customTemplates.value.find(item => item.id === designTemplate.value));
const templateEditor = ref(false);
const importingTemplate = ref(false);
const templateDraft = ref<CustomTemplate>({ id: "", title: "", body: "" });

function editTemplate(existing?: CustomTemplate) {
  templateDraft.value = existing ? { ...existing } : {
    id: "", title: "",
    body: "# {{主题}}\n\n## 学情与场地\n{{学情与场地}}\n\n每课时 {{每课时分钟}} 分钟\n\n{{单元教案}}",
  };
  templateEditor.value = true;
}

async function importTemplate() {
  importingTemplate.value = true;
  try {
    const [path] = await api.pickAnyFiles(false, "选择 Word、Markdown 或文本教案模板");
    if (!path) return;
    const body = await api.parseTextFile(path);
    if (!body.trim()) throw new Error("没有读取到模板内容。");
    templateDraft.value.body = body;
    if (!templateDraft.value.title.trim()) {
      templateDraft.value.title = path.split(/[\\/]/).pop()?.replace(/\.[^.]+$/, "") ?? "";
    }
  } catch (error) { message.error(String(error)); }
  finally { importingTemplate.value = false; }
}

function saveTemplate() {
  const draft = templateDraft.value;
  if (!draft.title.trim() || !draft.body.trim()) return;
  const item = { id: draft.id || "custom-" + crypto.randomUUID(), title: draft.title.trim(), body: draft.body.trim() };
  const next = draft.id ? customTemplates.value.map(template => template.id === draft.id ? item : template) : [...customTemplates.value, item];
  try {
    localStorage.setItem(templatesKey, JSON.stringify(next));
    customTemplates.value = next;
    designTemplate.value = item.id;
    templateEditor.value = false;
    message.success("模板已保存到本机");
  } catch (error) { message.error(String(error)); }
}

async function generate() {
  const selected = designs.find(item => item.id === designTemplate.value);
  const custom = selectedCustom.value;
  const input = request.value.trim() || custom?.title || (selected?.id !== "auto" ? selected?.title ?? "" : "");
  const basketball = selected?.id === "basketball" || ((!selected || selected.id === "auto") && /体前变向|换手运球|篮球/.test(input));
  const sport = selected?.id === "sprint" || selected?.id === "rope" ? selected.id : undefined;
  const context = [input, classContext.value.trim(), "每课时 " + lessonMinutes.value + " 分钟"].filter(Boolean).join("；");
  if (!input || busy.value || saving.value) return;
  status.value = "";
  busy.value = true;
  try {
    const result = basketball ? basketballDesign(input, classContext.value.trim(), Number(lessonMinutes.value)) : offlineDesign(context, sport);
    if (engine.value === "offline") {
      if (custom) {
        const values: Record<string, string> = {
          "主题": input, "学情与场地": classContext.value.trim(), "每课时分钟": lessonMinutes.value,
          "单元教案": result?.content.replace(/^# .*\n+/, "") ?? "",
        };
        title.value = input;
        const body = custom.body.replace(/\{\{([^{}]+)\}\}/g, (token, field) => values[field] ?? token);
        content.value = result && !custom.body.includes("{{单元教案}}")
          ? body + "\n\n" + values["单元教案"] : body;
      } else if (!result) {
        status.value = "离线模板目前支持快速跑、跳绳和体前变向换手运球。其他项目请选择 AI 生成。";
        return;
      } else {
        title.value = result.title;
        content.value = result.content;
      }
    } else {
      const local = localStorage.getItem("tiyu.ai.engine") !== "cloud";
      const config = local ? null : await api.getAiConfig();
      if (config && (!config.base_url || !config.api_key || !config.model)) {
        throw new Error("请先到 AI 助手保存云端模型设置，或切换为本机模型。");
      }
      const answer = await api.aiChat(config?.base_url ?? "", config?.api_key ?? "", config?.model ?? "", [
        {role:"system",content:"你是中小学体育备课助手。按教师输入创作体育大单元教学设计，以义务教育体育与健康课程标准（2022年版）为参考，按运动能力、健康行为、体育品德分别给出目标与可观察证据，体现教会、勤练、常赛，给出适龄安全组织。按「学情与起点」「单元目标与评价证据」「表现性任务」「课时进阶」「场地器材与风险」给出总体设计。然后按课时逐节写教案，每节给可观察目标、重难点、准备/基本/结束的分钟数（合计等于课时长度）、教师组织、学生任务、分组轮换、练习次数与休息、易错纠正、分层方案和退出评价。安排要素必须适合所给年龄与场地。使用 Markdown，首行一级标题。信息不足时注明假设。不得虚构教材页码或官方原文。"},
        {role:"user",content:custom ? context + "\n请按我自定义的模板结构生成教案。\n" + custom.body
          : result && selected?.id !== "auto" ? context + "\n请根据下面的课时安排逐课写教案。\n" + result.content.split(/\n\n## 第\s*1\s*课时/)[0] : context},
      ],local,"chat");
      const body = answer.content.trim();
      if (!body) throw new Error("模型没有返回内容，请重试。");
      title.value = body.match(/^#\s+(.+)$/m)?.[1] ?? input.slice(0,70) + " · 体育大单元教学设计";
      content.value = body;
    }
    archivedId.value = 0;
    message.success(basketball && engine.value === "offline" ? "已生成 18 份逐课教案" : "已生成教案");
  } catch (error) {
    status.value = String(error);
  } finally { busy.value = false; }
}

async function archive() {
  if (!ready.value || busy.value || saving.value) return;
  saving.value = true;
  try {
    const now = new Date();
    const saved = await api.saveTeachingDoc("plan", archivedId.value, {
      title:title.value.trim(), content:content.value, year:now.getFullYear(), month:now.getMonth()+1,
    });
    archivedId.value = saved.id;
    message.success("已保存到教学计划");
  } catch (error) { message.error(String(error)); }
  finally { saving.value = false; }
}

async function download() {
  if (!ready.value) return;
  try {
    await api.saveTextFile(content.value,title.value.trim().replace(/[<>:"/\\|?*]/g,"-").slice(0,80)+".md");
    message.success("已导出教案");
  } catch (error) { if (!String(error).includes("取消")) message.error(String(error)); }
}
</script>

<template>
  <main class="unit-page">
    <h2>体育大单元教学设计</h2>
    <n-card size="small">
      <form class="unit-form" @submit.prevent="generate">
        <fieldset class="designs">
          <legend>教案模板</legend>
          <label v-for="item in designs" :key="item.id" :class="{ selected: designTemplate === item.id }">
            <input v-model="designTemplate" type="radio" name="design-template" :value="item.id" />
            <strong>{{ item.title }}</strong>
            <small>{{ item.detail }}</small>
          </label>
          <label v-for="item in customTemplates" :key="item.id" :class="{ selected: designTemplate === item.id }">
            <input v-model="designTemplate" type="radio" name="design-template" :value="item.id" />
            <strong>{{ item.title }}</strong>
            <small>我的模板</small>
          </label>
        </fieldset>
        <n-space>
          <n-button size="small" @click="editTemplate()">新建或导入我的模板</n-button>
          <n-button v-if="selectedCustom" size="small" @click="editTemplate(selectedCustom)">编辑当前模板</n-button>
        </n-space>
        <label>教学需求<n-input v-model:value="request" type="textarea" :autosize="{minRows:3,maxRows:6}"
          :maxlength="1200" :input-props="{'aria-label':'教学需求'}" placeholder="例如：人教版小学体育 50米快速跑" /></label>
        <label>学情与场地（选填）<n-input v-model:value="classContext" :maxlength="280" placeholder="例如：四年级 36 人，2 条直道，部分学生起跑动作不稳" /></label>
        <n-space align="center">
          <n-select v-model:value="lessonMinutes" aria-label="每课时长度" style="width:112px" :options="['30','35','40','45','60'].map(value=>({label:value+' 分钟',value}))" />
          <n-select v-model:value="engine" aria-label="生成方式" style="width:178px" :disabled="busy"
            :options="[{label:'离线模板',value:'offline'},{label:'使用 AI 助手模型',value:'ai'}]" />
          <n-button type="primary" attr-type="submit" :disabled="(!request.trim() && designTemplate === 'auto') || saving" :loading="busy">生成大单元与教案</n-button>
          <n-button text @click="api.openAiSource(standard).catch(error => message.error(String(error)))">查看教育部体育与健康课标</n-button>
        </n-space>
        <n-alert v-if="status" type="warning">{{ status }}</n-alert>
      </form>
    </n-card>
    <n-modal v-model:show="templateEditor" preset="card" title="我的教案模板" style="width:min(760px,92vw)">
      <n-space vertical>
        <n-button :loading="importingTemplate" @click="importTemplate">导入 Word / Markdown / 文本</n-button>
        <n-input v-model:value="templateDraft.title" placeholder="模板名称" :input-props="{'aria-label':'模板名称'}" />
        <div>可使用 <code v-pre>{{主题}}、{{学情与场地}}、{{每课时分钟}}、{{单元教案}}</code> 自动填充。Word 导入提取正文，可在下方继续编辑。</div>
        <n-input v-model:value="templateDraft.body" type="textarea" :autosize="{minRows:12,maxRows:22}" :input-props="{'aria-label':'模板正文'}" />
        <n-button type="primary" :disabled="importingTemplate || !templateDraft.title.trim() || !templateDraft.body.trim()" @click="saveTemplate">保存我的模板</n-button>
      </n-space>
    </n-modal>
    <n-card v-if="content" title="大单元与课时教案" size="small" class="unit-result">
      <template #header-extra>
        <n-space>
          <n-button size="small" secondary type="primary" :disabled="!ready || busy" @click="openPptMaster">用 PPT Master 制作课件</n-button>
          <n-button size="small" :disabled="!ready" @click="download">导出 Markdown</n-button>
          <n-button size="small" type="primary" :loading="saving" :disabled="!ready || busy" @click="archive">保存到教学计划</n-button>
        </n-space>
      </template>
      <n-space vertical>
        <n-input v-model:value="title" :input-props="{'aria-label':'教案标题'}" />
        <n-input v-model:value="content" type="textarea" :input-props="{'aria-label':'教案正文'}" :autosize="{minRows:16,maxRows:26}" />
      </n-space>
    </n-card>
  </main>
</template>

<style scoped>
.unit-page { max-width:1100px; margin:auto; }
.unit-page h2 { margin-top:0; }
.unit-form, .unit-form label { display:grid; gap:8px; }
.designs { border:0; padding:0; margin:0 0 6px; min-inline-size:0; display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%,180px),1fr)); gap:8px; }
.designs legend { margin-bottom:6px; }
.unit-form .designs label { grid-template-columns:auto minmax(0,1fr); align-content:start; align-items:start; cursor:pointer; padding:10px; border:1px solid var(--ty-border); border-radius:8px; }
.designs label.selected { border-color:var(--ty-accent); background:var(--ty-tint); }
.designs small { grid-column:2; }
.unit-result { margin-top:14px; }
</style>
