<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { NAlert, NButton, NCard, NInput, NSelect, NSpace, useMessage } from "naive-ui";
import { api } from "../api";
import { offlineDesign } from "../utils/largeUnit";

const key = "tiyu.large-unit.v1";
const request = ref("");
const title = ref("");
const content = ref("");
const archivedId = ref(0);
const engine = ref<"offline" | "ai">("offline");
let saved: { request?: string; title?: string; content?: string; archivedId?: number } = {};
try { saved = JSON.parse(localStorage.getItem(key) ?? "{}") ?? {}; } catch { /* use empty draft */ }
request.value = saved.request ?? "";
title.value = saved.title ?? "";
content.value = saved.content ?? "";
archivedId.value = saved.archivedId ?? 0;
watch([request,title,content,archivedId], () => {
  localStorage.setItem(key,JSON.stringify({request:request.value,title:title.value,content:content.value,archivedId:archivedId.value}));
}, {flush:"sync"});
const message = useMessage();
const status = ref("");
const busy = ref(false);
const saving = ref(false);
const ready = computed(() => !!title.value.trim() && !!content.value.trim());

async function generate() {
  const input = request.value.trim();
  if (!input || busy.value || saving.value) return;
  status.value = "";
  busy.value = true;
  try {
    const result = offlineDesign(input);
    if (engine.value === "offline") {
      if (!result) {
        status.value = "离线模板目前支持快速跑和跳绳。其他项目请选择 AI 生成。";
        return;
      }
      title.value = result.title;
      content.value = result.content;
    } else {
      const local = localStorage.getItem("tiyu.ai.engine") !== "cloud";
      const config = local ? null : await api.getAiConfig();
      if (config && (!config.base_url || !config.api_key || !config.model)) {
        throw new Error("请先到 AI 助手保存云端模型设置，或切换为本机模型。");
      }
      const answer = await api.aiChat(config?.base_url ?? "", config?.api_key ?? "", config?.model ?? "", [
        {role:"system",content:"你是中小学体育备课助手。按教师输入创作体育大单元教学设计，先给总览，包括学情假设、单元任务、课时表、目标、安全、评价，再按课时逐节给完整教案，包含目标、准备、基本、结束、时间、动作要点、分层及评价。使用 Markdown，首行一级标题。信息不足时注明假设。不得虚构教材页码或官方原文。"},
        {role:"user",content:input},
      ],local,"chat");
      const body = answer.content.trim();
      if (!body) throw new Error("模型没有返回内容，请重试。");
      title.value = body.match(/^#\s+(.+)$/m)?.[1] ?? input.slice(0,70) + " · 体育大单元教学设计";
      content.value = body;
    }
    archivedId.value = 0;
    message.success("已生成大单元和逐课教案");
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
        <label>教学需求<n-input v-model:value="request" type="textarea" :autosize="{minRows:3,maxRows:6}"
          :maxlength="1200" :input-props="{'aria-label':'教学需求'}" placeholder="例如：人教版小学体育 50米快速跑" /></label>
        <n-space align="center">
          <n-select v-model:value="engine" aria-label="生成方式" style="width:178px" :disabled="busy"
            :options="[{label:'离线模板',value:'offline'},{label:'使用 AI 助手模型',value:'ai'}]" />
          <n-button type="primary" attr-type="submit" :disabled="!request.trim() || saving" :loading="busy">生成大单元与教案</n-button>
        </n-space>
        <n-alert v-if="status" type="warning">{{ status }}</n-alert>
      </form>
    </n-card>
    <n-card v-if="content" title="大单元与逐课教案" size="small" class="unit-result">
      <template #header-extra>
        <n-space>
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
.unit-result { margin-top:14px; }
</style>
