<script setup lang="ts">
import { computed, onUnmounted, ref, nextTick, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { NButton, NCard, NInput, NInputNumber, NPopconfirm, NSelect, NSpace, useMessage } from "naive-ui";
import { api } from "../api";

defineProps<{ kind: string; title: string }>();
const message = useMessage();
const taps = ref<number[]>([]);
const bpm = computed(() => {
  const times = taps.value;
  return times.length < 2 ? null : Math.round(60000 * (times.length - 1) / (times[times.length - 1] - times[0]));
});
function tap() {
  const now = performance.now();
  const last = taps.value[taps.value.length - 1];
  if (last !== undefined && now - last < 100) return;
  taps.value = last === undefined || now - last > 3000 ? [now] : [...taps.value.slice(-8), now];
}

const tempo = ref<number | null>(120);
const speed = computed(()=>Math.min(300,Math.max(30,tempo.value || 120)));
function windowSpeechStop(){ window.speechSynthesis?.cancel(); }
const meter = ref("4/4");
const subdivision = ref(1);
const voice = ref(false);
const tone = ref<OscillatorType>("sine");
const beats = computed(()=>Number(meter.value.split("/")[0]));
const playing = ref(false);
const beat = ref(0);
let audio: AudioContext | undefined;
let timer: number | undefined;
let nextBeat = 0;
let beatNumber = 0;
async function startMetronome() {
  if (playing.value || !tempo.value || tempo.value < 30 || tempo.value > 300) return;
  try {
    audio ??= new AudioContext();
    await audio.resume();
    playing.value = true;
    nextBeat = audio.currentTime + 0.03;
    beatNumber = 0;
    const context = audio;
    timer = window.setInterval(() => {
      if (nextBeat < context.currentTime) nextBeat = context.currentTime + 0.01;
      if (nextBeat > context.currentTime + 0.09) return;
      const tick = context.createOscillator();
      const gain = context.createGain();
      const main = beatNumber % subdivision.value === 0;
      const position = Math.floor(beatNumber / subdivision.value) % beats.value + 1;
      tick.type = tone.value;
      tick.frequency.value = !main ? 580 : position === 1 ? 1350 : 880;
      gain.gain.setValueAtTime(main ? 0.25 : 0.08, nextBeat);
      gain.gain.exponentialRampToValueAtTime(0.001, nextBeat + 0.045);
      tick.connect(gain).connect(context.destination);
      tick.start(nextBeat);
      tick.stop(nextBeat + 0.05);
      tick.onended = () => { tick.disconnect(); gain.disconnect(); };
      if (main) {
        beat.value = position;
        if (voice.value && window.speechSynthesis) {
          const call = new SpeechSynthesisUtterance("一二三四五六七八九十"[position-1]);
          call.lang = "zh-CN";
          call.rate = Math.min(2.5, Math.max(1.2,(tempo.value ?? 120)/100));
          speechSynthesis.cancel();
          speechSynthesis.speak(call);
        }
      }
      beatNumber++;
      nextBeat += 60 / speed.value / subdivision.value;
    }, 20);
  } catch (error) { message.error(`无法播放节拍：${error}`); }
}
function stopMetronome() {
  window.clearInterval(timer);
  playing.value = false;
  window.speechSynthesis?.cancel();
  beat.value = 0;
  if (audio?.state === "running") void audio.suspend();
}

const edit = ref({start:0,end:null as number|null,volume:100});
const preview = ref("");
const selectedFile = ref("");
let request = 0;
async function refreshPreview() {
  const id = ++request;
  preview.value = "";
  audioError.value = "";
  if (!selectedFile.value) return;
  try {
    const data = await invoke<string>("preview_media",{source:selectedFile.value,...edit.value});
    if (request===id && data) preview.value = "data:video/mp4;base64,"+data;
  } catch(error) { if(request===id) audioError.value=String(error); }
}
watch(edit,()=>{request++;preview.value=""},{deep:true});
const docked = ref(false);
const host = ref<HTMLElement>();
let observer: ResizeObserver | undefined;
async function resizeConsole() {
  if(!host.value) return;
  const r=host.value.getBoundingClientRect();
  try {
    await invoke("dock_sharex",{bounds:[r.x,r.y,r.width,r.height].map(n=>Math.round(n*devicePixelRatio))});
  } catch(error) { releaseConsole(); message.error(String(error)); }
}
function releaseConsole() {
  observer?.disconnect();
  window.removeEventListener("scroll",resizeConsole,true);
  docked.value=false;
  void invoke("dock_sharex",{bounds:null});
}
async function embedConsole() {
  await invoke("sharex_capture",{mode:"settings",workflow:null});
  await new Promise(resolve=>setTimeout(resolve,900));
  if (!document.querySelector(".capture-panel")) return;
  docked.value=true;
  await nextTick();
  if (!host.value) return;
  observer=new ResizeObserver(resizeConsole);
  observer.observe(host.value);
  window.addEventListener("scroll",resizeConsole,true);
}
async function install(tool:string) {
  await invoke("install_teacher_tool",{tool});
  message.success("安装完成，请重新使用工具");
}
const files = ref<string[]>([]);
const format = ref("mp3");
const output = ref("");
const audioError = ref("");
const busy = ref(false);
const formats = ["mp3", "wav", "m4a", "flac", "ogg", "opus"].map(value => ({ value, label: value.toUpperCase() }));
async function run<T>(action: () => Promise<T>) {
  try { return await action(); }
  catch (error) { message.error(String(error)); }
}
async function pick() {
  audioError.value = "";
  try {
    const selected = await invoke<string[]>("pick_audio_files");
    if (selected.length) { files.value = selected; output.value = ""; selectedFile.value=selected[0]; await refreshPreview(); }
  } catch (error) { audioError.value = String(error); }
}
async function convert() {
  busy.value = true;
  output.value = "";
  audioError.value = "";
  try {
    const folder = await invoke<string | null>("convert_documents", { sources: files.value, kind: format.value, edit:edit.value });
    if (folder) { output.value = folder; message.success("转换完成"); }
  } catch (error) { audioError.value = String(error); }
  finally { busy.value = false; }
}
const open = (url: string) => run(() => api.openAiSource(url));
const workflow = ref("");
const capture = (mode: string) => run(() => invoke("sharex_capture", { mode, workflow: mode === "workflow" ? workflow.value : null }));
const captureActions = [
  ["自定义区域", "region", "Ctrl+Shift+R"], ["滚动长截图", "scroll", "Ctrl+Shift+L"],
  ["全屏截图", "screen", "Ctrl+Shift+F"], ["当前窗口", "window"], ["上次区域", "last"],
];
const shareXActions = [
  ["图像编辑器", "editor"], ["屏幕取色", "picker"], ["屏幕标尺", "ruler"],
  ["屏幕截图文件夹", "folder"], ["历史", "history"], ["图像历史记录", "images"],
];
onUnmounted(() => {
  if(docked.value) releaseConsole();
  stopMetronome();
  window.clearInterval(timer);
  if (audio) void audio.close();
});

type Book = { id: number; title: string; authors: { name: string }[]; formats: Record<string, string> };
const query = ref("");
const examples = [
  [24264, "红楼梦", "曹雪芹", "紅樓夢"],
  [23950, "三国演义", "罗贯中", "三國志演義"],
  [23863, "水浒传", "施耐庵", "水滸傳"],
  [27166, "呐喊", "鲁迅", "吶喊"],
  [25271, "朝花夕拾", "鲁迅", "朝花夕拾"],
  [52323, "唐诗三百首", "", "唐詩三百首"],
  [11, "爱丽丝梦游仙境（英文）", "Lewis Carroll", "alice carroll 爱丽丝"],
] as const;
const sampleBooks: Book[] = examples.map(([id,title,author]) => ({
  id, title, authors: author ? [{ name: author }] : [], formats: {
    "text/html": `https://www.gutenberg.org/ebooks/${id}.html.images`,
    "application/epub+zip": `https://www.gutenberg.org/ebooks/${id}.epub3.images`,
  },
}));
const books = ref<Book[]>(sampleBooks);
type Catalog = {key:string;title:string;author_name?:string[];first_publish_year?:number};
const catalog = ref<Catalog[]>([]);
const catalogFirst = computed(()=>catalog.value[0]?.title===query.value.trim() && books.value[0]?.title!==query.value.trim());
const searched = ref(false);
const searchError = ref("");
async function search() {
  if (busy.value) return;
  busy.value = true;
  searchError.value = "";
  searched.value = true;
  const term = query.value.trim().replace(/[《》]/g,"").trim();
  catalog.value=[];
  const library = term ? invoke<Catalog[]>("search_library",{query:term}).catch(()=>null) : Promise.resolve([]);
  const normalized = term.toLowerCase();
  const local = term ? sampleBooks.filter((book, i) =>
    [book.title, ...book.authors.map(author=>author.name), examples[i][3]].some(value => value.toLowerCase().includes(normalized))
  ) : sampleBooks;
  books.value = local;
  try {
    const queries = new Set([term || "l:zh"]);
    if (/\p{Script=Han}/u.test(term)) {
      const { Converter } = await import("opencc-js/cn2t");
      queries.add(Converter({ from: "cn", to: "t" })(term));
    }
    if (/^[\u4e00-\u9fff]{3,}$/.test(term)) {
      const prefix=term.slice(0,Math.max(2,Math.ceil(term.length/2)));
      const { Converter } = await import("opencc-js/cn2t");
      queries.add(Converter({from:"cn",to:"t"})(prefix));
      for (const item of sampleBooks) if(item.title.includes(prefix) && !local.includes(item)) local.push(item);
    }
    const responses = await Promise.allSettled([...queries].map(query =>
      invoke<{ results: Book[] }>("search_gutenberg", { query })));
    const merged = new Map(local.map(book => [book.id, book]));
    for (const response of responses) {
      if (response.status !== "fulfilled") continue;
      for (const book of response.value.results) if (!merged.has(book.id)) merged.set(book.id, book);
    }
    const rank=(title:string)=>title.toLowerCase()===normalized ? 0 : title.toLowerCase().includes(normalized) ? 1 : 2;
    books.value = [...merged.values()].sort((a,b)=>rank(a.title)-rank(b.title));
    const other=await library;
    if(other) catalog.value=other.filter(item=>/^\/works\/OL\d+W$/.test(item.key)).sort((a,b)=>rank(a.title)-rank(b.title));
    else searchError.value="开放图书馆暂时无法连接";
    if (responses.every(response => response.status === "rejected")) {
      const error = responses[0];
      if (error?.status === "rejected") searchError.value = String(error.reason);
    }
  } catch (error) {
    searchError.value = String(error);
  } finally { busy.value = false; }
}
function bookFile(book: Book, kind: "html" | "epub") {
  const link = kind === "html" ? book.formats["text/html"] : book.formats["application/epub+zip"];
  return link?.startsWith("https://www.gutenberg.org/") ? link : undefined;
}
</script>

<template>
  <main class="teacher-utility">
    <h2>{{ title }}</h2>
    <n-card v-if="kind==='bpm'" size="small">
      <p>跟着音乐节拍连续点击，至少点两次。也可聚焦按钮后用空格敲拍。</p>
      <div class="tempo" aria-live="polite">{{ bpm ?? '—' }} <small>BPM</small></div>
      <n-space>
        <n-button size="large" type="primary" @click="tap" @keydown.space.prevent="!$event.repeat && tap()">打拍</n-button>
        <n-button size="large" @click="taps=[]">重置</n-button>
      </n-space>
      <h3>播放节拍</h3>
      <input type="range" min="30" max="300" v-model.number="tempo" style="width:100%" aria-label="速度滑块" />
      <n-space style="margin:16px 0" align="center">
        <label>拍号 <select v-model="meter"><option v-for="m in ['2/4','3/4','4/4','5/4','3/8','6/8','7/8','9/8']" :key="m">{{m}}</option></select></label>
        <label>音色 <select v-model="tone"><option value="sine">清音</option><option value="triangle">木鱼音</option><option value="square">电子音</option><option value="sawtooth">蜂鸣</option></select></label>
        <label>每拍细分 <select v-model.number="subdivision"><option :value="1">四分音符</option><option :value="2">八分音符</option><option :value="3">三连音</option><option :value="4">十六分音符</option></select></label>
        <label><input type="checkbox" v-model="voice" @change="!voice && windowSpeechStop()" />中文人声喊拍</label>
      </n-space>
      <n-space align="center">
        <n-input-number v-model:value="tempo" :min="30" :max="300" aria-label="播放速度 BPM" />
        <n-button :disabled="playing || bpm === null || bpm < 30 || bpm > 300" @click="tempo=bpm">使用测速结果</n-button>
        <n-button type="primary" @click="playing ? stopMetronome() : startMetronome()">{{ playing ? '停止' : '播放节拍' }}</n-button>
        <span v-if="playing">第 {{ beat || 1 }} 拍 / {{ beats }}</span>
      </n-space>
    </n-card>
    <n-card v-else-if="kind==='audio'" size="small">
      <n-space vertical>
        <p>可从视频提取音轨，剪辑设置应用到本批全部文件。转换后会另存为新文件。</p>
        <n-space align="center">
          <n-button :disabled="busy" @click="pick">选择音频或视频</n-button>
          <n-select v-model:value="format" :disabled="busy" :options="formats" style="width:120px" aria-label="输出格式" />
          <n-button type="primary" :disabled="!files.length" :loading="busy" @click="convert">转换并保存</n-button>
        </n-space>
        <template v-if="files.length">
          <n-select v-model:value="selectedFile" :options="files.map(value=>({value,label:value}))" @update:value="nextTick(refreshPreview)" />
          <n-space align="center">
            <label>开始（秒）<n-input-number v-model:value="edit.start" :min="0" :clearable="false" /></label>
            <label>结束（秒）<n-input-number v-model:value="edit.end" placeholder="到结尾" :min="0" /></label>
            <label>音量（%）<n-input-number v-model:value="edit.volume" :min="0" :max="200" /></label>
            <n-button @click="refreshPreview">预览剪辑（最多 20 秒）</n-button>
          </n-space>
          <video v-if="preview" :src="preview" controls style="max-width:100%;max-height:310px" />
        </template>
        <p v-if="audioError" role="alert" style="white-space:pre-wrap">{{ audioError }}</p>
        <n-button v-if="output" @click="run(()=>api.openLocalFile(output))">打开输出文件夹</n-button>
        <n-button @click="run(()=>install('media'))">安装 FFmpeg</n-button>
        <n-button text @click="open('https://ffmpeg.org/download.html')">FFmpeg 下载</n-button>
      </n-space>
    </n-card>
    <div v-else-if="kind==='capture'" class="capture-panel">
      <n-space>
        <n-button type="primary" @click="docked ? releaseConsole() : run(embedConsole)">{{docked ? '分离控制台' : '嵌入 ShareX 完整控制台'}}</n-button>
        <n-button @click="run(()=>install('capture'))">安装 ShareX</n-button>
      </n-space>
      <div v-if="docked" ref="host" style="height:calc(100vh - 160px);min-height:420px"></div>
      <template v-else>
      <n-card size="small" title="截图">
        <n-space>
          <n-button v-for="[label,mode,shortcut] in captureActions" :key="mode" @click="capture(mode)">
            {{ label }}<kbd v-if="shortcut">{{ shortcut }}</kbd>
          </n-button>
        </n-space>
        <p>体育智教窗口处于前台时，任何页面都可使用这些快捷键。在其他应用中截图，可在 ShareX 的「热键设置」中配置系统级快捷键。</p>
      </n-card>
      <n-card size="small" title="工具与历史">
        <n-space><n-button v-for="[label,mode] in shareXActions" :key="mode" @click="capture(mode)">{{ label }}</n-button></n-space>
      </n-card>
      <n-card size="small" title="上传与工作流">
        <n-space align="center">
          <n-popconfirm @positive-click="capture('upload')">
            <template #trigger><n-button>选择文件并上传</n-button></template>
            选中的文件会发送到 ShareX 当前配置的上传目标。
          </n-popconfirm>
          <n-input v-model:value="workflow" maxlength="90" placeholder="ShareX 中的工作流名称" />
          <n-button :disabled="!workflow.trim()" @click="capture('workflow')">运行工作流</n-button>
        </n-space>
        <p>工作流会按 ShareX 的配置执行，可能包含上传。截图后和上传后任务也由 ShareX 管理。</p>
      </n-card>
      <n-card size="small" title="ShareX 完整控制台">
        <p>在 ShareX 中配置捕获后任务、上传后任务、目标、应用程序、任务、热键和自定义上传器，也可查看统计、调试、捐赠、关注 ShareX、Discord 和关于。</p>
        <n-space>
          <n-button type="primary" @click="capture('settings')">打开 ShareX 控制台</n-button>
          <n-button text @click="open('https://github.com/ShareX/ShareX/releases')">ShareX 下载</n-button>
        </n-space>
      </n-card>
    </template></div>
    <n-card v-else size="small">
      <p>联合检索古登堡电子书与开放图书馆。部分书目仅提供出版信息或借阅入口。</p>
      <form class="book-search" @submit.prevent="search">
        <n-input v-model:value="query" placeholder="输入书名或作者" :maxlength="160" />
        <n-button type="primary" attr-type="submit" :loading="busy">查询图书</n-button>
        <n-button @click="open('https://www.gutenberg.org/ebooks/search/?query='+encodeURIComponent(query))">打开官网目录</n-button>
      </form>
      <p v-if="searchError" role="alert">{{ searchError }}。可用官网目录继续查找。</p>
      <p v-else-if="!searched">精选书目</p>
      <p v-else-if="!busy && !books.length && !catalog.length">两个书库均未匹配，可缩短关键词或使用作者名。</p>
      <div style="display:flex;flex-direction:column">
      <div :style="{order:catalogFirst ? -1 : 1}">
      <article v-for="item in catalog" :key="item.key">
        <h3>{{item.title}}</h3><p>{{item.author_name?.join("、")}} {{item.first_publish_year}}</p>
        <n-button size="small" @click="open('https://openlibrary.org'+item.key)">查看馆藏与借阅</n-button>
      </article>
      </div>
      <div>
      <article v-for="book in books" :key="book.id">
        <h3>{{ book.title }}</h3>
        <p v-if="book.authors.length">{{ book.authors.map(author=>author.name).join('、') }}</p>
        <n-space>
          <n-button v-if="bookFile(book,'html')" size="small" @click="open(bookFile(book,'html')!)">在线阅读</n-button>
          <n-button v-if="bookFile(book,'epub')" size="small" @click="open(bookFile(book,'epub')!)">下载 EPUB</n-button>
          <n-button size="small" @click="open('https://www.gutenberg.org/ebooks/'+book.id)">图书详情</n-button>
        </n-space>
      </article>
      </div></div>
    </n-card>
  </main>
</template>

<style scoped>
select {font:inherit;color:inherit;background:var(--ty-surface);padding:7px;border:1px solid var(--ty-border);border-radius:6px}
.teacher-utility { max-width:920px; margin-inline:auto; }
h2 { margin-top:0; }
.tempo { font-size:3rem; font-variant-numeric:tabular-nums; margin-block:14px; }
.tempo small { font-size:1rem; }
.book-search { display:flex; gap:8px; flex-wrap:wrap; }
.book-search :deep(.n-input) { flex:1 1 220px; }
.capture-panel { display:grid; gap:12px; }
.capture-panel p { margin:8px 0; }
kbd { margin-left:8px; font-size:.8em; opacity:.75; }
article { border-top:1px solid var(--ty-border); margin-top:14px; padding-top:10px; }
article h3, article p { margin:0 0 6px; }
</style>
