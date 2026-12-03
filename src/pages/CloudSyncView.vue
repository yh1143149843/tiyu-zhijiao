<script setup lang="ts">
import { onMounted, ref } from "vue";
import { NAlert, NButton, NCard, NInput, NSpace, NSelect, useDialog } from "naive-ui";
import { cloudSession } from "../stores/cloudSession";
import { invoke } from "@tauri-apps/api/core";
import { connectCloud, mergeTeaching, type TeachingRecord } from "../../docs/cloud.js";

type Snapshot = { version:number; classes:unknown[]; students:unknown[]; slots:unknown[]; scores:unknown[] };
type Remote = { revision:number; payload:Snapshot; updated_at:string };
const dialog = useDialog();
const defaultProject = "https://yjmtuliblblvwnqyqfhr.supabase.co";
const project = ref(localStorage.getItem("tiyu.sync.project") || defaultProject);
const defaultKey = "sb_publishable_2j3EifLtHPo0o6SyzSZa2Q_YFViyPxo";
const publicKey = ref(localStorage.getItem("tiyu.sync.key") || defaultKey);
const phone = ref("");
const code = ref("");
const method = ref<"email" | "phone">("email");
const email = ref("");
const password = ref("");
const busy = ref(false);
const status = ref("");
const loggedIn = ref(!!cloudSession.value);
let client = cloudSession.value?.client;
let remote: Remote | null = null;
const phoneNumber = () => {
  const digits = phone.value.normalize("NFKC").replace(/[\s()-]/g, "");
  return /^1\d{10}$/.test(digits) ? "+86" + digits : digits;
};
onMounted(() => { if (client) void run(read); });

async function run(work: () => Promise<void>) {
  if (busy.value) return;
  busy.value = true;
  status.value = "";
  try { await work(); }
  catch (error) { status.value = error instanceof Error ? error.message : String(error); }
  finally { busy.value = false; }
}
async function read() {
  if (!client) return;
  remote = await client.read();
  if (remote && (remote.payload.version !== 1 || !Array.isArray(remote.payload.scores))) {
    throw new Error("云端数据格式不适用当前版本。");
  }
  status.value = remote ? "云端版本 " + remote.revision + "，" + remote.payload.scores.length + " 条成绩。" : "云端为空，可上传本机数据。";
}
function sendCode() {
  return run(async () => {
    if (!/^\+[1-9]\d{7,14}$/.test(phoneNumber())) throw new Error("请输入有效手机号。");
    await connectCloud(project.value, publicKey.value).sendPhoneCode(phoneNumber());
    status.value = "验证码已发送。";
  });
}
function login() {
  return run(async () => {
    const nextClient = connectCloud(project.value, publicKey.value);
    const label = method.value === "email" ? email.value.trim() : phoneNumber();
    if (method.value === "email") {
      try { await nextClient.login(label, password.value); }
      catch (error) {
        if (project.value.trim() === defaultProject && String(error).includes("账号或密码不正确")) {
          throw new Error("未能登录。首次使用请先开通同步账号，登录时使用在账号管理里为体育智教设置的密码。");
        }
        throw error;
      }
    }
    else await nextClient.verifyPhone(label, code.value.normalize("NFKC").replace(/\s/g, ""));
    password.value = "";
    code.value = "";
    cloudSession.value = { client: nextClient, label };
    client = nextClient;
    loggedIn.value = true;
    localStorage.setItem("tiyu.sync.project", project.value);
    localStorage.setItem("tiyu.sync.key", publicKey.value);
    await read();
  });
}
function openAccountSetup() {
  return run(async () => {
    await invoke("open_ai_source", { url: "https://supabase.com/dashboard/project/yjmtuliblblvwnqyqfhr/auth/users" });
    status.value = "在账号管理的 Add user → Create new user 中创建账号，勾选 Auto Confirm User，再回到这里登录。";
  });
}
function logout() {
  cloudSession.value = null;
  client = undefined;
  remote = null;
  loggedIn.value = false;
  status.value = "已退出联网账号。";
}
function upload() {
  const send = () => run(async () => {
    if (!client) return;
    const snapshot = await invoke<Snapshot>("sync_export");
    await client.write(remote?.revision ?? 0, snapshot);
    await read();
    status.value = "已上传本机数据。" + status.value;
  });
  if (!remote) return send();
  dialog.warning({ title:"替换云端快照", content:"上传会用本机课表、班级、在班名单和支持项目的原始成绩替换云端快照。确定继续？", positiveText:"继续上传", negativeText:"取消", onPositiveClick:send });
}
function download() {
  return run(async () => {
    await read();
    const payload = remote?.payload;
    if (!payload) return;
    dialog.warning({ title:"下载到本机", content:"同一条课表或成绩会按云端记录更新。请先保存并备份本机数据。", positiveText:"下载并应用", negativeText:"取消", onPositiveClick:() => run(async () => {
      const count = await invoke<number>("sync_import", { input:payload });
      status.value = "已应用 " + count + " 条记录。";
    }) });
  });
}
function exchangeTeaching(uploading: boolean) {
  return run(async () => {
    if (!client) return;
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
      <form v-if="!loggedIn" @submit.prevent="login">
        <n-space vertical>
          <n-select v-model:value="method" :options="[{label:'邮箱密码',value:'email'},{label:'手机短信验证码',value:'phone'}]" :disabled="busy" aria-label="登录方式" />
          <template v-if="method === 'email'">
            <label>邮箱<n-input v-model:value="email" :disabled="busy" /></label>
            <label>密码<n-input v-model:value="password" type="password" :disabled="busy" /></label>
          </template>
          <template v-else>
            <label class="auth-field">手机号<input v-model="phone" type="tel" inputmode="tel" autocomplete="tel" placeholder="中国大陆手机号或含区号号码" :disabled="busy" /></label>
            <label class="auth-field">验证码<input v-model="code" type="text" inputmode="numeric" autocomplete="one-time-code" :disabled="busy" /></label>
            <p v-if="project.trim() === defaultProject">默认项目尚未接入短信服务。开通前，可使用邮箱登录。</p>
            <n-button :disabled="busy || !phone" @click="sendCode">发送验证码</n-button>
          </template>
          <details>
            <summary>自定义同步项目</summary>
            <label>同步项目地址<n-input v-model:value="project" :disabled="busy" /></label>
            <label>公开项目密钥<n-input v-model:value="publicKey" :disabled="busy" /></label>
            <n-button text :disabled="busy" @click="project = defaultProject; publicKey = defaultKey">恢复默认项目</n-button>
          </details>
          <n-button type="primary" attr-type="submit" :loading="busy" :disabled="!project || !publicKey || (method === 'email' ? !email || !password : !phone || !code)">登录</n-button>
          <p v-if="project.trim() === defaultProject && method === 'email'">
            首次使用默认项目，需要先在云端开通同步账号。
            <n-button text type="primary" @click="openAccountSetup">打开账号管理</n-button>
          </p>
        </n-space>
      </form>
      <n-space v-if="loggedIn" align="center">
        <span>已登录 {{ cloudSession?.label }}</span>
        <n-button size="small" :disabled="busy" @click="logout">退出登录</n-button>
      </n-space>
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

<style scoped>
.auth-field { display:grid; gap:4px; }
.auth-field input { font:inherit; color:var(--ty-text); background:var(--ty-surface); border:1px solid var(--ty-border); border-radius:6px; padding:7px 10px; }
</style>
