<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { NAlert, NButton, NCard, NInput, NSelect, NSpace, useMessage } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import { api } from "../api";

const message = useMessage();
const key = "tiyu.comfy.portableFolder";
const modelKey = "tiyu.comfy.checkpoint";
const instructions = "本功能只支持 SD 1.5 或 SDXL 完整单文件检查点，不支持 MiniMax H3 等视频模型。";
const folder = ref(localStorage.getItem(key) ?? "");
const models = ref<string[]>([]);
const model = ref<string | null>(localStorage.getItem(modelKey));
const prompt = ref("");
const negative = ref("");
const size = ref("512x512");
const status = ref("");
const connected = ref(false);
const connecting = ref(false);
const generating = ref(false);
const png = ref("");
const seed = ref(0);
const preview = computed(() => png.value ? "data:image/png;base64," + png.value : "");
let active = true;
const pause = (ms: number) => new Promise(resolve => window.setTimeout(resolve, ms));
const presets = [
  { label: "篮球课插图", text: "Flat vector illustration for a school sports lesson, a basketball and colorful training cones on an indoor court, simple clean background, no text" },
  { label: "操场插图", text: "School athletics track seen from above, marked lanes, green field, warm daylight, clean editorial illustration, no text" },
  { label: "运动会海报背景", text: "Energetic school sports day poster background, bold orange and teal, silhouettes of runners, spacious blank area for a headline, no text" },
];

async function check() {
  models.value = await invoke<string[]>("comfy_models");
  connected.value = true;
  if (!model.value || !models.value.includes(model.value)) {
    model.value = models.value.length === 1 ? models.value[0] : null;
  }
  status.value = models.value.length ? "" : "ComfyUI 已连接，但没有发现 .safetensors 检查点。请把完整模型放到 ComfyUI/models/checkpoints，然后刷新连接。";
}

async function refresh() {
  connecting.value = true;
  try { await check(); }
  catch (error) { connected.value = false; models.value = []; status.value = String(error); }
  finally { connecting.value = false; }
}

async function pickFolder() {
  try {
    const selected = await invoke<string | null>("comfy_pick_folder");
    if (!selected) return;
    folder.value = selected;
    localStorage.setItem(key, selected);
  } catch (error) { message.error(String(error)); }
}

async function start() {
  connecting.value = true;
  status.value = "正在启动本机 ComfyUI…";
  try {
    await invoke("comfy_start", { folder: folder.value });
    for (let retry = 0; retry < 45 && active; retry++) {
      try { await check(); return; }
      catch { await pause(2000); }
    }
    if (active) throw new Error("启动超时。请查看解压目录中的 tiyu-comfyui.log，再点「刷新连接」。");
  } catch (error) { status.value = String(error); }
  finally { connecting.value = false; }
}

async function generate() {
  if (!model.value || !prompt.value.trim() || generating.value) return;
  generating.value = true;
  png.value = "";
  localStorage.setItem(modelKey, model.value);
  status.value = "正在提交生图任务…";
  try {
    const [width, height] = size.value.split("x").map(Number);
    const selectedSeed = crypto.getRandomValues(new Uint32Array(1))[0];
    const job = await invoke<string>("comfy_submit", {
      input: { model: model.value, prompt: prompt.value.trim(), negative: negative.value.trim(), width, height, seed: selectedSeed },
    });
    status.value = "已提交到本机，正在排队或生成…";
    for (let retry = 0; retry < 300 && active; retry++) {
      await pause(2000);
      if (!active) return;
      const result = await invoke<string | null>("comfy_image", { job });
      if (result) { png.value = result; seed.value = selectedSeed; status.value = ""; return; }
    }
    if (active) throw new Error("等待超过 10 分钟。请在 ComfyUI 中查看队列和输出。");
  } catch (error) { status.value = String(error); }
  finally { generating.value = false; }
}

async function save() {
  try {
    await api.saveBinaryFile(Array.from(atob(png.value), char => char.charCodeAt(0)), `体育智教-生图-${seed.value}.png`);
    message.success("已保存 PNG");
  } catch (error) { if (!String(error).includes("取消")) message.error(String(error)); }
}

function open(url: string) { api.openAiSource(url).catch(error => message.error(String(error))); }
onMounted(refresh);
onUnmounted(() => { active = false; });
</script>

<template>
  <main class="image-tool">
    <h2>AI 生图</h2>
    <n-card size="small" title="本机 ComfyUI">
      <n-space vertical>
        <n-space align="center">
          <strong>{{ connected ? "已连接" : "未连接" }}</strong>
          <n-button size="small" :loading="connecting" :disabled="generating" @click="refresh">刷新连接</n-button>
          <n-button v-if="connected" size="small" @click="open('http://127.0.0.1:8188')">打开本机 ComfyUI</n-button>
          <n-button size="small" :disabled="connecting" @click="pickFolder">选择便携版目录</n-button>
          <n-button size="small" :disabled="!folder || connecting || connected" @click="start">启动 ComfyUI</n-button>
        </n-space>
        <div v-if="folder" class="folder">{{ folder }}</div>
        <div>{{ instructions }}</div>
        <div v-if="!connected || !models.length">
          已装 ComfyUI 无需重装：按原方式启动（本机端口 8188），然后点「刷新连接」。把完整模型放入 <code>ComfyUI/models/checkpoints</code>。
          <n-space>
            <n-button text @click="open('https://docs.comfy.org/installation/comfyui_portable_windows')">官方下载与安装</n-button>
            <n-button text @click="open('https://huggingface.co/Comfy-Org/stable-diffusion-1.5/blob/main/v1-5-pruned-emaonly-fp16.safetensors')">SD 1.5 模型</n-button>
          </n-space>
        </div>
        <n-alert v-if="status" :type="generating || connecting ? 'info' : 'warning'" role="status">{{ status }}</n-alert>
      </n-space>
    </n-card>
    <div class="studio">
      <n-card size="small" title="生成设置">
        <form class="settings" @submit.prevent="generate">
          <label>示例提示词</label>
          <n-space><n-button v-for="preset in presets" :key="preset.label" size="small" @click="prompt = preset.text">{{ preset.label }}</n-button></n-space>
          <label>图像描述
            <n-input v-model:value="prompt" aria-label="图像描述" :input-props="{'aria-label':'图像描述'}" type="textarea"
              :autosize="{minRows:4,maxRows:8}" :maxlength="2000" placeholder="例如，描述场景、构图、颜色和插画风格。SD 1.5 建议使用英文提示词。" />
          </label>
          <label>排除内容（选填）
            <n-input v-model:value="negative" :maxlength="1000" placeholder="例如：text, watermark, blurry" />
          </label>
          <label>模型
            <n-select v-model:value="model" aria-label="模型" placeholder="请选择图像检查点" :options="models.map(value=>({label:value,value}))" />
          </label>
          <label>尺寸
            <n-select v-model:value="size" aria-label="尺寸"
              :options="['512x512','768x512','512x768','1024x1024'].map(value=>({label:value.replace('x',' × '),value}))" />
          </label>
          <n-button type="primary" attr-type="submit" :disabled="connecting || !connected || !model || !prompt.trim()" :loading="generating">生成图片</n-button>
        </form>
      </n-card>
      <n-card size="small" title="图片预览">
        <n-space v-if="preview" vertical>
          <img :src="preview" alt="生成的教学图片" />
          <n-button @click="save">保存 PNG</n-button>
        </n-space>
        <p v-else>生成后可在这里查看并另存图片。</p>
      </n-card>
    </div>
  </main>
</template>

<style scoped>
.image-tool { max-width:1180px; margin-inline:auto; }
h2 { margin-top:0; }
.studio { display:grid; grid-template-columns:minmax(0,1fr) minmax(0,1fr); gap:14px; margin-top:14px; }
.settings,.settings label { display:grid; gap:8px; }
.folder { overflow-wrap:anywhere; }
img { display:block; max-width:100%; max-height:65vh; object-fit:contain; border-radius:6px; }
@media(max-width:760px) { .studio { grid-template-columns:1fr; } }
</style>
