<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { NAlert, NButton, NCard, NInput, NSelect, NSpace, useMessage } from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import { api } from "../api";

const local=ref(false);
const available=ref(false);
const reference=ref("");
const strength=ref(0.55);
const steps=ref(20);
async function loadReference(event:Event){
  const input=event.target as HTMLInputElement;
  const file=input.files?.[0];
  if(!file)return;
  input.value="";
  try{
    const image=await createImageBitmap(file);
    const canvas=document.createElement("canvas");
    const ratio=Math.min(1,1024/Math.max(image.width,image.height));
    canvas.width=Math.max(1,Math.round(image.width*ratio));
    canvas.height=Math.max(1,Math.round(image.height*ratio));
    canvas.getContext("2d")!.drawImage(image,0,0,canvas.width,canvas.height);
    image.close();
    reference.value=canvas.toDataURL("image/png");
    size.value=canvas.width>canvas.height?"768x512":canvas.width<canvas.height?"512x768":"512x512";
  }catch{message.error("无法读取参考图，请选择 PNG、JPEG 或 WebP")}
}
const message = useMessage();
const key = "tiyu.comfy.portableFolder";
const folder = ref(localStorage.getItem(key) ?? "");
const models = ref<string[]>([]);
const model = ref<string | null>(null);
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
  if (!model.value || !models.value.includes(model.value)) model.value = models.value[0] ?? null;
  status.value = models.value.length ? "" : "ComfyUI 已连接。请把模型文件放到 ComfyUI/models/checkpoints，然后刷新。";
}

async function refresh() {
  connecting.value = true;
  try { await check(); }
  catch (error) { connected.value = false; status.value = String(error); }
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

const translating=ref(false);
async function translate(){
  translating.value=true;
  const before=prompt.value;
  try{
    const reply=await api.aiChat("","","",[{role:"user",content:"把以下绘画描述翻译成简练的英文图片提示词。只输出英文提示词，不解释："+before}],true,"chat");
    if(prompt.value===before && reply.content.trim())prompt.value=reply.content.trim();
  }catch(error){message.error(String(error))}
  finally{translating.value=false}
}

async function generate() {
  if ((!local.value && !model.value) || !prompt.value.trim() || generating.value) return;
  generating.value = true;
  status.value = "正在提交生图任务…";
  try {
    const [width, height] = size.value.split("x").map(Number);
    const selectedSeed = crypto.getRandomValues(new Uint32Array(1))[0];
    if(local.value){
      status.value="本机正在生成，请稍候…";
      png.value=await invoke<string>("sd_generate",{
        input:{model:"sd15",prompt:prompt.value.trim(),negative:negative.value.trim(),width,height,seed:selectedSeed},
        reference:reference.value.split(",")[1]||null,strength:strength.value,steps:steps.value
      });
      seed.value=selectedSeed;status.value="";return;
    }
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
onMounted(async () => {
  available.value=await invoke<boolean>("sd_available").catch(()=>false)===true;
  if(available.value){local.value=true;return}
  if (!folder.value) {
    try { folder.value = await invoke<string | null>("comfy_installed_folder") ?? ""; }
    catch { /* manual setup remains available */ }
  }
  await refresh();
});
onUnmounted(() => { active = false; });
</script>

<template>
  <main class="image-tool">
    <h2>AI 生图</h2>
    <n-space v-if="available" align="center">
      <n-button :type="local?'primary':'default'" @click="local=true;status=''">本地 Stable Diffusion 1.5</n-button>
      <n-button :type="!local?'primary':'default'" @click="local=false;refresh()">ComfyUI</n-button>
    </n-space>
    <n-alert v-if="local && status" :type="generating?'info':'warning'">{{status}}</n-alert>
    <n-card v-if="!local" size="small" title="本机 ComfyUI">
      <n-space vertical>
        <n-space align="center">
          <strong>{{ connected ? "已连接" : "未连接" }}</strong>
          <n-button size="small" :loading="connecting" @click="refresh">刷新连接</n-button>
          <n-button size="small" :disabled="connecting" @click="pickFolder">选择便携版目录</n-button>
          <n-button size="small" :disabled="!folder || connecting || connected" @click="start">启动 ComfyUI</n-button>
        </n-space>
        <div v-if="folder" class="folder">{{ folder }}</div>
        <div v-if="!connected || !models.length">
          首次使用需解压 Windows 便携版，并把 SD 1.5 或 SDXL 完整模型放入 <code>ComfyUI/models/checkpoints</code>。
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
          <template v-if="local">
            <strong>{{reference?'图生图':'文生图'}} · 参考图可选</strong>
            <input type="file" accept="image/png,image/jpeg,image/webp" @change="loadReference" />
            <template v-if="reference"><img :src="reference" alt="参考图" style="max-height:160px"/>
              <label>重绘强度 {{strength}}<input type="range" min="0.1" max="0.95" step="0.05" v-model.number="strength"/></label>
              <n-button @click="reference=''">移除参考图</n-button>
            </template>
            <label>采样步数 {{steps}}<input type="range" min="4" max="50" v-model.number="steps"/></label>
          </template>
          <label>示例提示词</label>
          <n-space><n-button v-for="preset in presets" :key="preset.label" size="small" @click="prompt = preset.text">{{ preset.label }}</n-button></n-space>
          <label>图像描述
            <n-input v-model:value="prompt" aria-label="图像描述" :input-props="{'aria-label':'图像描述'}" type="textarea"
              :autosize="{minRows:4,maxRows:8}" :maxlength="2000" placeholder="例如，描述场景、构图、颜色和插画风格。SD 1.5 建议使用英文提示词。" />
          </label>
          <n-button v-if="/[一-龥]/.test(prompt)" :loading="translating" @click="translate">本机 AI 转英文提示词</n-button>
          <label>排除内容（选填）
            <n-input v-model:value="negative" :maxlength="1000" placeholder="例如：text, watermark, blurry" />
          </label>
          <label v-if="!local">模型
            <n-select v-model:value="model" aria-label="模型" :options="models.map(value=>({label:value,value}))" />
          </label>
          <label>尺寸
            <n-select v-model:value="size" aria-label="尺寸"
              :options="['512x512','768x512','512x768','1024x1024'].map(value=>({label:value.replace('x',' × '),value}))" />
          </label>
          <n-button type="primary" attr-type="submit" :disabled="(!local && (!connected || !model)) || !prompt.trim()" :loading="generating">生成图片</n-button>
        </form>
      </n-card>
      <n-card size="small" title="图片预览">
        <n-space v-if="preview" vertical>
          <img :src="preview" alt="生成的教学图片" />
          <n-button v-if="local" @click="reference=preview">用作参考图</n-button><n-button @click="save">保存 PNG</n-button>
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
