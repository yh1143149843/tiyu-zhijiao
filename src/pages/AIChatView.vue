<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from "vue";
import { NAlert, NButton, NForm, NFormItem, NInput, NSelect, NSpace } from "naive-ui";
import { useRoute } from "vue-router";
import { api } from "../api";
import BookCatalogue from "../components/BookCatalogue.vue";
import type { AiConfig, AiMessage, AiMode, AiWebSource } from "../types";

const modes: { value: AiMode; label: string; example: string; hint: string }[] = [
  { value: "chat", label: "自由对话", example: "帮我设计一节二年级跳绳课的热身活动", hint: "适合备课、课堂活动设计和连续追问。" },
  { value: "web", label: "联网查询", example: "最近有哪些学校体育新闻？", hint: "将本次问题作为关键词在线检索，回复下方可查看网页来源。" },
  { value: "data", label: "工作台数据", example: "工作台有几个班级、多少名学生？", hint: "从本机工作台只读查询数据，并在本机整理答案。" },
];
const providers = [
  { label: "DeepSeek", value: "deepseek", base: "https://api.deepseek.com/v1", model: "deepseek-chat" },
  { label: "Kimi（月之暗面）", value: "kimi", base: "https://api.moonshot.cn/v1", model: "moonshot-v1-8k" },
  { label: "豆包（火山方舟）", value: "doubao", base: "https://ark.cn-beijing.volces.com/api/v3", model: "" },
  { label: "通义千问", value: "qwen", base: "https://dashscope.aliyuncs.com/compatible-mode/v1", model: "qwen-plus" },
  { label: "自定义兼容接口", value: "custom", base: "", model: "" },
];
type Turn = AiMessage & { sources?: AiWebSource[]; records?: string | null; checkedAt?: string };
const config = ref<AiConfig>({ provider: "deepseek", base_url: "", model: "", api_key: "" });
const engine = ref(localStorage.getItem("tiyu.ai.engine") === "cloud" ? "cloud" : "local");
const route = useRoute();
const bookMode = ref(route.query.mode === "books");
const mode = ref<AiMode>(route.query.mode === "data" ? "data" : "chat");
const current = computed(() => modes.find(item => item.value === mode.value)!);
const local = computed(() => mode.value === "data" || engine.value === "local");
const key = computed(() => JSON.stringify(["tiyu.ai.v2", mode.value, local.value ? "local" : config.value.base_url, local.value ? "" : config.value.model]));
const turns = ref<Turn[]>([]);
const showSettings = ref(false);
const input = ref("");
const pending = ref("");
const sending = ref(false);
const testing = ref(false);
const saving = ref(false);
const ready = ref(false);
const busy = computed(() => sending.value || testing.value || saving.value);
const error = ref("");
const status = ref("");
const settingsError = ref("");
const chatLog = ref<HTMLElement>();
const engineOptions = [{ label: "本机模型 · 免费", value: "local" }, { label: "云端服务商", value: "cloud" }];
function changeEngine(value: string) {
  engine.value = value;
  localStorage.setItem("tiyu.ai.engine", value);
  settingsError.value = status.value = "";
}
function changeProvider(value: string) {
  const provider = providers.find(p => p.value === value)!;
  config.value = { provider: value, api_key: "", base_url: provider.base, model: provider.model };
  settingsError.value = status.value = "";
}
async function scroll() {
  await nextTick();
  chatLog.value?.scrollTo({ top: chatLog.value.scrollHeight });
}
watch(key, (name) => {
  try {
    const restored = JSON.parse(sessionStorage.getItem(name) ?? "[]");
    turns.value = Array.isArray(restored) ? restored : [];
  } catch { turns.value = []; }
  pending.value = input.value = error.value = "";
  void scroll();
}, { immediate: true });
function remember() {
  try { sessionStorage.setItem(key.value, JSON.stringify(turns.value)); } catch { /* 仍可在当前页继续对话 */ }
}
function newChat() {
  turns.value = [];
  input.value = pending.value = error.value = "";
  sessionStorage.removeItem(key.value);
}
function explain(e: unknown) {
  const text = String(e);
  if (text.includes("HTTP 401")) return "服务商未接受此 API Key。请更新密钥，或选择本机模型。";
  if (text.includes("HTTP 402")) return "云服务余额不足。";
  if (text.includes("HTTP 429")) return "服务商暂时限流，请稍后重试。";
  return text;
}
function checkConfig() {
  if (!local.value && (!config.value.base_url.trim() || !config.value.model.trim() || !config.value.api_key.trim())) {
    throw new Error("请先填写云端接口地址、模型名和 API Key。");
  }
}
function request(messages: AiMessage[], sourceMode: AiMode) {
  const c = config.value;
  return api.aiChat(local.value ? "" : c.base_url, local.value ? "" : c.api_key, local.value ? "" : c.model, messages, local.value, sourceMode);
}
async function save() {
  saving.value = true;
  settingsError.value = status.value = "";
  try {
    checkConfig();
    await api.saveAiConfig({ ...config.value });
    status.value = "云端配置已保存";
  } catch (e) { settingsError.value = explain(e); }
  finally { saving.value = false; }
}
async function test() {
  testing.value = true;
  settingsError.value = status.value = "";
  try {
    checkConfig();
    const response = await request([{ role: "user", content: "请只回复：连接成功。" }], "chat");
    status.value = "模型回复 · " + response.content;
  } catch (e) { settingsError.value = explain(e); }
  finally { testing.value = false; }
}
async function diagnose() {
  testing.value = true;
  settingsError.value = status.value = "";
  try {
    const results = await api.aiDiagnose();
    status.value = results.map(r => r.name + " " + (r.ok ? "可连接" : r.hint)).join(" · ");
  } catch (e) { settingsError.value = explain(e); }
  finally { testing.value = false; }
}
async function send(text: string) {
  text = text.trim();
  if (!text || busy.value || !ready.value) return;
  error.value = "";
  pending.value = text;
  sending.value = true;
  input.value = "";
  void scroll();
  try {
    checkConfig();
    const user = { role: "user", content: text };
    const history = turns.value.slice(-16).map(({ role, content }) => ({ role, content }));
    const result = await request([...history, user], mode.value);
    turns.value.push(user, { role: "assistant", ...result,
      checkedAt: mode.value === "chat" ? undefined : new Date().toLocaleString("zh-CN", { hour12: false }) });
    remember();
    pending.value = "";
  } catch (e) { error.value = explain(e); }
  finally { sending.value = false; void scroll(); }
}
function handleEnter(e: KeyboardEvent) {
  if (e.isComposing || e.keyCode === 229) return;
  e.preventDefault();
  void send(input.value);
}
async function open(url: string) {
  try { await api.openAiSource(url); }
  catch (e) { error.value = explain(e); }
}
onMounted(async () => {
  try { config.value = await api.getAiConfig(); }
  catch (e) { settingsError.value = explain(e); }
  finally {
    if (typeof route.query.q === "string" && !input.value) input.value = route.query.q;
    ready.value = true;
  }
});
</script>

<template>
  <main class="assistant">
    <header>
      <div><h1>AI 助手</h1><span class="sub">{{ bookMode ? "公开图书目录" : local ? "本机模型 · 免费" : "云端模型 · " + config.model }}</span></div>
      <n-space v-if="!bookMode"><n-button secondary :disabled="busy" @click="showSettings = !showSettings">{{ showSettings ? "收起设置" : "模型设置" }}</n-button>
        <n-button secondary :disabled="busy" @click="newChat">新对话</n-button></n-space>
    </header>
    <section v-if="showSettings && !bookMode" class="settings">
      <n-form :disabled="busy || !ready" label-placement="top">
        <n-form-item label="对话模型"><n-select :value="engine" :options="engineOptions" @update:value="changeEngine" /></n-form-item>
        <template v-if="engine === 'cloud' && mode !== 'data'">
          <n-form-item label="服务商"><n-select :value="config.provider" :options="providers" @update:value="changeProvider" /></n-form-item>
          <n-form-item label="接口地址"><n-input v-model:value="config.base_url" /></n-form-item>
          <n-form-item label="模型名称"><n-input v-model:value="config.model" /></n-form-item>
          <n-form-item label="API Key"><n-input v-model:value="config.api_key" type="password" show-password-on="click" /></n-form-item>
        </template>
      </n-form>
      <p class="sub">{{ mode === "data" ? "工作台数据由本机模型处理。" : local ? "首次提问时会自动加载已安装的模型，无需 API Key。" : "自由对话和联网查询的内容将发送给所选服务商。" }}</p>
      <n-space><n-button secondary :loading="testing" :disabled="busy || !ready" @click="test">测试连接</n-button>
        <template v-if="!local"><n-button :disabled="busy" @click="diagnose">网络诊断</n-button><n-button type="primary" :loading="saving" :disabled="busy" @click="save">保存云端设置</n-button></template>
      </n-space>
      <p v-if="status" role="status">{{ status }}</p>
      <n-alert v-if="settingsError" type="error">{{ settingsError }}</n-alert>
    </section>
    <section class="conversation">
      <nav aria-label="查询方式">
        <button v-for="item in modes" :key="item.value" :class="{ active: !bookMode && mode === item.value }" :aria-pressed="!bookMode && mode === item.value" :disabled="busy" @click="bookMode = false; mode = item.value">{{ item.label }}</button>
        <button :class="{ active: bookMode }" :aria-pressed="bookMode" :disabled="busy" @click="bookMode = true">图书查询</button>
      </nav>
      <BookCatalogue v-if="bookMode" />
      <template v-else>
      <div class="hint">{{ current.hint }}</div>
      <div ref="chatLog" class="log" role="log" aria-live="polite">
        <div v-if="!turns.length && !pending" class="starter"><p>试试这样问</p>
          <n-button secondary :disabled="!ready || busy" @click="send(current.example)">{{ current.example }}</n-button>
        </div>
        <article v-for="(turn, i) in turns" :key="i" :class="turn.role">
          <div class="bubble">{{ turn.content }}</div>
          <div v-if="turn.checkedAt" class="when">查询于 {{ turn.checkedAt }}</div>
          <details v-if="turn.records"><summary>查看本机查询结果</summary><pre>{{ turn.records }}</pre></details>
          <ol v-if="turn.sources?.length" class="sources"><li v-for="source in turn.sources" :key="source.url">
            <button @click="open(source.url)">{{ source.title }}</button><div>{{ source.snippet }}</div>
          </li></ol>
        </article>
        <article v-if="pending" class="user"><div class="bubble">{{ pending }}</div></article>
        <div v-if="sending" class="sub" role="status">{{ mode === "web" ? "正在检索网页并整理回答…" : mode === "data" ? "正在查询工作台并整理回答…" : "模型正在回答…" }}</div>
        <n-alert v-if="error" type="error">{{ error }} <n-button v-if="pending" text @click="send(pending)">重试</n-button></n-alert>
      </div>
      <div class="compose">
        <n-input v-model:value="input" type="textarea" :autosize="{ minRows: 2, maxRows: 5 }" maxlength="4500" placeholder="输入问题，Enter 发送，Shift+Enter 换行" @keydown.enter.exact="handleEnter" />
        <n-button type="primary" :loading="sending" :disabled="busy || !ready || !input.trim()" @click="send(input)">发送</n-button>
      </div>
      </template>
    </section>
  </main>
</template>

<style scoped>
.assistant { max-width: 1100px; margin: 0 auto; color: #253b32; }
header, nav, .compose { display: flex; align-items: center; gap: 10px; }
header { justify-content: space-between; margin-bottom: 18px; }
h1 { font-size: 25px; margin: 0 0 2px; }
.sub, .hint, .when { color: #53685e; font-size: 13px; }
.settings, .conversation { border: 1px solid #d9e4dc; border-radius: 12px; background: white; }
.settings { padding: 16px 20px; margin-bottom: 12px; }
.settings form { display: grid; gap: 0 12px; grid-template-columns: repeat(auto-fit, minmax(180px, 1fr)); }
.settings .sub { margin: 0 0 12px; }
.conversation { overflow: hidden; }
nav { padding: 16px 20px 6px; flex-wrap: wrap; }
nav button { border: 1px solid #c9d7ce; color: #315546; border-radius: 6px; background: white; padding: 7px 14px; cursor: pointer; font: inherit; }
nav .active { background: #285c48; color: white; border-color: #285c48; }
.hint { padding: 4px 20px 14px; border-bottom: 1px solid #e7ede8; }
.log { overflow-y: auto; height: clamp(250px, 51vh, 570px); display: flex; flex-direction: column; gap: 14px; padding: 20px; }
.starter { margin: auto; text-align: center; color: #597264; }
.log article { max-width: 88%; align-self: flex-start; }
.log article.user { align-self: flex-end; }
.bubble, pre { white-space: pre-wrap; overflow-wrap: anywhere; line-height: 1.7; }
.bubble { padding: 10px 14px; background: #f1f5f2; border-radius: 10px; }
.user .bubble { background: #31694f; color: white; }
.when, details, .sources { margin: 6px 0 0; font-size: 12px; }
summary, .sources button { cursor: pointer; color: #285c48; }
pre { font: inherit; background: #f7f9f7; padding: 8px; }
.sources { padding-left: 1.5em; }
.sources li { margin: 4px 0; }
.sources button { border: 0; background: none; text-align: left; padding: 0; text-decoration: underline; font: inherit; }
.sources li > div { color: #607168; }
.compose { align-items: flex-end; padding: 12px 16px; border-top: 1px solid #e7ede8; }
</style>
