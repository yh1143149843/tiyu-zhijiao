<script setup lang="ts">
import { ref } from "vue";
import { NAlert, NButton, NCard, NInput, NSpace, useDialog } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import { connectCloud, mergeTeaching, type TeachingRecord } from "../../docs/cloud.js";

type Snapshot = { version:number; classes:unknown[]; students:unknown[]; slots:unknown[]; scores:unknown[] };
type Remote = { revision:number; payload:Snapshot; updated_at:string };
const dialog = useDialog();
const project = ref(localStorage.getItem("tiyu.sync.project") || "");
const publicKey = ref(localStorage.getItem("tiyu.sync.key") || "");
const email = ref("");
const password = ref("");
const busy = ref(false);
const status = ref("");
const loggedIn = ref(false);
let client: ReturnType<typeof connectCloud>;
let remote: Remote | null;

async function run(work: () => Promise<void>) {
  if (busy.value) return;
  busy.value = true;
  status.value = "";
  try { await work(); }
  catch (error) { status.value = error instanceof Error ? error.message : String(error); }
  finally { busy.value = false; }
}
async function read() {
  remote = await client.read();
  if (remote && (remote.payload.version !== 1 || !Array.isArray(remote.payload.scores))) {
    throw new Error("云端数据格式不适用当前版本。");
  }
  status.value = remote ? "云端版本 " + remote.revision + "，" + remote.payload.scores.length + " 条成绩。" : "云端为空，可上传本机数据。";
}
function login() {
  const secret = password.value;
  password.value = "";
  return run(async () => {
    loggedIn.value = false;
    client = connectCloud(project.value, publicKey.value);
    await client.login(email.value.trim(), secret);
    await read();
    loggedIn.value = true;
    localStorage.setItem("tiyu.sync.project", project.value);
    localStorage.setItem("tiyu.sync.key", publicKey.value);
  });
}
function upload() {
  const send = () => run(async () => {
    const snapshot = await invoke<Snapshot>("sync_export");
    await client.write(remote?.revision ?? 0, snapshot);
    await read();
    status.value = "已上传本机数据。" + status.value;
  });
  if (!remote) return send();
  dialog.warning({ title:"替换云端快照", content:"上传会用本机课表、班级、在班名单和支持项目的原始成绩替换云端快照。确定继续？", positiveText:"继续上传", negativeText:"取消", onPositiveClick:send });
}
function download() {
  const payload = remote?.payload;
  if (!payload) { status.value = "云端暂无数据。"; return; }
  dialog.warning({ title:"下载到本机", content:"同一条课表或成绩会按云端记录更新。请先保存并备份本机数据。", positiveText:"下载并应用", negativeText:"取消", onPositiveClick:() => run(async () => {
    const count = await invoke<number>("sync_import", { input:payload });
    status.value = "已应用 " + count + " 条记录。";
  }) });
}
function exchangeTeaching(uploading: boolean) {
  return run(async () => {
    const cloudDocs = await client.readTeaching();
    const local = await invoke<TeachingRecord[]>("sync_export_teaching");
    const merged = mergeTeaching(local, cloudDocs?.payload.documents ?? []);
    if (uploading) {
      await client.writeTeaching(cloudDocs?.revision ?? 0, merged);
      status.value = "教学文档已上传。";
    } else {
      const count = await invoke<number>("sync_import_teaching", { docs:merged });
      status.value = "已更新 " + count + " 条教学文档。";
    }
  });
}
</script>

<template>
  <main style="max-width:740px;margin:auto">
    <h2>联网同步</h2>
    <n-alert type="info">同一同步项目与账号可以交换数据。离线时仍可使用本机功能。</n-alert>
    <n-card style="margin-top:14px">
      <form @submit.prevent="login">
        <n-space vertical>
          <label>同步项目地址<n-input v-model:value="project" placeholder="https://项目编号.supabase.co" :disabled="busy" /></label>
          <label>公开项目密钥<n-input v-model:value="publicKey" placeholder="sb_publishable_…" :disabled="busy" /></label>
          <label>邮箱<n-input v-model:value="email" :disabled="busy" /></label>
          <label>密码<n-input v-model:value="password" type="password" :disabled="busy" /></label>
          <n-button type="primary" attr-type="submit" :loading="busy" :disabled="!email || !password || !project || !publicKey">登录并检查云端</n-button>
        </n-space>
      </form>
      <p aria-live="polite">{{ status }}</p>
      <n-space v-if="loggedIn">
        <n-button :disabled="busy" @click="run(read)">检查云端</n-button>
        <n-button :disabled="busy" @click="download">下载到本机</n-button>
        <n-button type="primary" :disabled="busy" @click="upload">上传本机快照</n-button>
      </n-space>
      <template v-if="loggedIn">
        <p>教学文档按每篇的最近保存时间合并正文和删除记录。设备时间请保持一致。</p>
        <n-space>
          <n-button :disabled="busy" @click="exchangeTeaching(false)">下载教学文档</n-button>
          <n-button type="primary" :disabled="busy" @click="exchangeTeaching(true)">上传教学文档</n-button>
        </n-space>
      </template>
    </n-card>
  </main>
</template>
