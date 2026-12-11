<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { NButton, NCard, NInput, NSelect, NSpace } from "naive-ui";
import { avatarCharacters, drawAvatar, loadAvatarArt } from "../utils/avatarDrawing";
import castUrl from "../assets/avatar-cast.png";

const canvas = ref<HTMLCanvasElement>();
const fileInput = ref<HTMLInputElement>();
const recording = ref<File>();
const title = ref("体育课堂");
const character = ref<string>("coach");
const script = ref("");
const style = ref("young");
const synthesizing = ref(false);
let cues: [number, number][] = [];
const busy = ref(false);
const status = ref("");
const take = ref<Blob>();
const preview = ref("");
let active = true;
let abort: (() => void) | undefined;
let art: HTMLImageElement | undefined;

function redraw() {
  if (canvas.value && art && !busy.value) drawAvatar(canvas.value, art, 0, title.value, 0, selectedCharacter());
}
function selectedCharacter() {
  return avatarCharacters.find(item => item.value === character.value) ?? avatarCharacters[0];
}
onMounted(async () => {
  try { art = await loadAvatarArt(); if (active) redraw(); }
  catch (error) { if (active) status.value = String(error); }
});
watch([title, character], redraw);
onUnmounted(() => {
  active = false;
  abort?.();
  if (preview.value) URL.revokeObjectURL(preview.value);
});

function pick(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0];
  if (!file) return;
  setRecording(file, []);
}
function setRecording(file: File, marks: [number, number][]) {
  recording.value = file;
  cues = marks;
  status.value = "";
  take.value = undefined;
  if (preview.value) URL.revokeObjectURL(preview.value);
  preview.value = "";
}

async function synthesize() {
  if (!script.value.trim() || synthesizing.value || busy.value) return;
  synthesizing.value = true;
  status.value = "正在离线合成配音和口型…";
  try {
    const result = await invoke<{ audio: string; cues: [number, number][] }>("avatar_voice", { text: script.value.trim(), style: style.value });
    const bytes = Uint8Array.from(atob(result.audio), char => char.charCodeAt(0));
    if (!active) return;
    setRecording(new File([bytes], "本机配音.wav", { type: "audio/wav" }), result.cues);
    status.value = result.cues.length ? "配音及口型已就绪，可以生成视频。" : "配音已就绪。当前语音未提供音素，将按声音近似动画。";
  } catch (error) { if (active) status.value = String(error); }
  finally { synthesizing.value = false; }
}

async function generate() {
  const file = recording.value;
  const surface = canvas.value;
  if (!file || !surface || busy.value || synthesizing.value) return;
  if (file.size > 80 * 1024 * 1024) {
    status.value = "请使用不超过 80 MB 的音频文件。";
    return;
  }
  busy.value = true;
  take.value = undefined;
  if (preview.value) URL.revokeObjectURL(preview.value);
  preview.value = "";
  const context = new AudioContext();
  let stream: MediaStream | undefined;
  let frame: number | undefined;
  try {
    status.value = "正在读取音频…";
    await context.resume();
    const portraitArt = await loadAvatarArt();
    const decoded = await context.decodeAudioData(await file.arrayBuffer());
    if (!active) return;
    if (decoded.duration < 0.25 || decoded.duration > 300) throw new Error("请选择 0.25 秒至 5 分钟的音频。");
    const destination = context.createMediaStreamDestination();
    const voice = context.createBufferSource();
    voice.buffer = decoded;
    voice.connect(destination);
    stream = surface.captureStream(25);
    for (const track of destination.stream.getAudioTracks()) stream.addTrack(track);
    const mime = ["video/webm;codecs=vp8,opus", "video/webm"].find(type => MediaRecorder.isTypeSupported(type));
    if (!mime) throw new Error("当前 Windows 网页组件无法录制 WebM。");
    const recorder = new MediaRecorder(stream, { mimeType: mime, videoBitsPerSecond: 600_000, audioBitsPerSecond: 80_000 });
    const chunks: Blob[] = [];
    const finished = new Promise<Blob>((resolve, reject) => {
      recorder.ondataavailable = event => { if (event.data.size) chunks.push(event.data); };
      recorder.onstop = () => resolve(new Blob(chunks, { type: mime }));
      recorder.onerror = () => reject(new Error("视频录制失败。"));
    });
    const channels = Array.from({ length: decoded.numberOfChannels }, (_, index) => decoded.getChannelData(index));
    const cast = selectedCharacter();
    const start = context.currentTime + 0.08;
    let mouth = 0;
    let cueIndex = -1;
    const render = () => {
      const elapsed = Math.max(0, context.currentTime - start);
      const offset = Math.floor(elapsed * decoded.sampleRate);
      const limit = Math.min(decoded.length, offset + Math.floor(decoded.sampleRate * 0.025));
      let squares = 0;
      for (const samples of channels) {
        for (let i = offset; i < limit; i += 4) squares += samples[i] ** 2;
      }
      const energy = Math.min(1, Math.max(0, Math.sqrt(squares / Math.max(1, Math.ceil((limit - offset) / 4) * channels.length)) - 0.02) * 9);
      mouth = energy === 0 ? 0 : mouth * 0.24 + energy * 0.76;
      while (cueIndex + 1 < cues.length && cues[cueIndex + 1][0] <= elapsed + 0.018) cueIndex++;
      drawAvatar(surface, portraitArt, mouth, title.value, elapsed, cast, cues[cueIndex]?.[1]);
      frame = requestAnimationFrame(render);
    };
    abort = () => { if (recorder.state !== "inactive") recorder.stop(); };
    voice.onended = abort;
    status.value = "正在本机生成，请保持窗口可见。所需时间约等于音频时长。";
    recorder.start(1000);
    render();
    voice.start(start);
    const result = await finished;
    if (!active) return;
    if (!result.size) throw new Error("没有生成视频，请重试。");
    take.value = result;
    preview.value = URL.createObjectURL(result);
    status.value = "已生成，可以预览或保存。";
  } catch (error) {
    if (active) status.value = String(error);
  } finally {
    abort = undefined;
    if (frame !== undefined) cancelAnimationFrame(frame);
    stream?.getTracks().forEach(track => track.stop());
    await context.close();
    busy.value = false;
    redraw();
  }
}

async function save() {
  if (!take.value) return;
  try {
    await invoke("save_avatar_video", await take.value.arrayBuffer());
    status.value = "视频已保存。";
  } catch (error) {
    if (!String(error).includes("取消")) status.value = String(error);
  }
}
</script>

<template>
  <main class="avatar-page">
    <h2>离线数字人</h2>
    <n-card size="small">
      <p>选择动漫角色，导入录音或输入讲稿制作视频，最长 5 分钟。系统配音提供音素口型时间，导入录音使用声音近似口型。</p>
      <n-space vertical>
        <n-input v-model:value="title" :maxlength="30" :disabled="busy" :input-props="{'aria-label':'视频标题'}" placeholder="视频标题" />
        <fieldset class="cast">
          <legend>动漫角色</legend>
          <button v-for="person in avatarCharacters" :key="person.value" type="button"
            :aria-pressed="character === person.value" :disabled="busy"
            @click="character = person.value">
            <span class="cast-photo" :style="{ backgroundImage: 'url(' + castUrl + ')',
              backgroundPosition: (person.cell % 3 * 50) + '% ' + (Math.floor(person.cell / 3) * 100) + '%' }"></span>
            {{ person.label }}
          </button>
        </fieldset>
        <n-input v-model:value="script" type="textarea" :autosize="{minRows:3,maxRows:7}" :maxlength="2200"
          :disabled="busy || synthesizing" placeholder="输入中文讲稿，使用 Windows 本机语音配音（选填）" :input-props="{'aria-label':'配音讲稿'}" />
        <n-space align="center">
          <n-select v-model:value="style" :disabled="busy || synthesizing" style="width:180px" aria-label="配音风格"
            :options="[{label:'少年风格',value:'boy'},{label:'青年风格',value:'young'},{label:'长者风格',value:'older'}]" />
          <n-button :loading="synthesizing" :disabled="busy || !script.trim()" @click="synthesize">生成本机配音</n-button>
        </n-space>
        <small>声音预设通过 Windows 中文语音调整语速和音高。</small>
        <input ref="fileInput" hidden type="file" accept="audio/*" @change="pick" />
        <n-space align="center">
          <n-button :disabled="busy || synthesizing" @click="fileInput?.click()">导入讲解录音</n-button>
          <span v-if="recording">{{ recording.name }}</span>
          <n-button type="primary" :loading="busy" :disabled="!recording || synthesizing" @click="generate">生成视频</n-button>
          <n-button v-if="take" @click="save">保存 WebM</n-button>
        </n-space>
        <div v-if="status" role="status">{{ status }}</div>
        <canvas v-show="!preview" ref="canvas" width="960" height="540" aria-label="二维数字人画面" />
        <video v-if="preview" :src="preview" controls playsinline />
      </n-space>
    </n-card>
  </main>
</template>

<style scoped>
.avatar-page { max-width:980px; margin-inline:auto; }
.avatar-page h2 { margin-top:0; }
canvas, video { display:block; width:100%; aspect-ratio:16/9; border-radius:8px; background:#112c28; }
.cast { display:grid; grid-template-columns:repeat(auto-fit,minmax(98px,1fr)); padding:0; margin:0; gap:8px; border:0; min-inline-size:0; }
.cast legend { margin-bottom:5px; }
.cast button { text-align:center; padding:4px 4px 6px; font:inherit; color:inherit; background:transparent; border:1px solid var(--ty-border); border-radius:8px; cursor:pointer; }
.cast button[aria-pressed=true] { border-color:var(--ty-accent); background:var(--ty-tint); }
.cast-photo { display:block; width:100%; aspect-ratio:1; margin-bottom:4px; border-radius:5px; background-size:300% 200%; }
</style>
