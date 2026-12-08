<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { NAlert, NButton, NCard, NInput, NPopconfirm, NSelect, NSpace, NSwitch, useMessage } from "naive-ui";
import { api } from "../api";
import { createUnitSlides, unitThemes, type UnitTheme } from "../utils/unitPresentation";

const draftKey = "tiyu.ppt-master.draft";
const handoffKey = "tiyu.ppt-master.handoff";
const incoming = ref(sessionStorage.getItem(handoffKey));
let draft: { title?: string; content?: string; theme?: UnitTheme; diagram?: boolean; animated?: boolean; layout?: "cards" | "notes" } = {};
try { draft = JSON.parse(localStorage.getItem(draftKey) ?? "{}") ?? {}; } catch { /* use empty draft */ }
const message = useMessage();
const title = ref<string>(draft.title ?? "");
const content = ref<string>(draft.content ?? "");
const theme = ref<UnitTheme>(draft.theme && Object.prototype.hasOwnProperty.call(unitThemes, draft.theme) ? draft.theme : "field");
const diagram = ref<boolean>(draft.diagram ?? true);
const animated = ref<boolean>(draft.animated ?? false);
const layout = ref<"cards" | "notes">(draft.layout ?? "cards");
const slideIndex = ref(0);
const busy = ref(false);
const importing = ref(false);
const templateOptions = Object.entries(unitThemes).map(([value, spec]) => ({ value, label: spec.label }));
const slides = computed(() => title.value.trim() && content.value.trim()
  ? createUnitSlides(title.value.trim(), content.value, theme.value, diagram.value, layout.value) : []);
const preview = computed(() => slides.value[slideIndex.value]
  ? "data:image/svg+xml;charset=utf-8," + encodeURIComponent(slides.value[slideIndex.value]) : "");
const lessonPages = computed(() => slides.value.flatMap((svg, index) => {
  const label = /font-size="32"[^>]*>(第\s*\d+\s*课时[^<]*)<\/text>/.exec(svg)?.[1];
  return label && !/目标与评价|（续）/.test(label) ? [{ label, value: index }] : [];
}));

watch([title, content, theme, diagram, animated, layout], () => {
  localStorage.setItem(draftKey, JSON.stringify({
    title: title.value, content: content.value, theme: theme.value,
    diagram: diagram.value, animated: animated.value, layout: layout.value,
  }));
});
watch(slides, (next) => { slideIndex.value = Math.max(0, Math.min(slideIndex.value, next.length - 1)); });

function loadLesson() {
  if (!incoming.value) return;
  const lesson = JSON.parse(incoming.value);
  title.value = lesson.title;
  content.value = lesson.content;
  layout.value = "cards";
  slideIndex.value = 0;
  incoming.value = null;
  sessionStorage.removeItem(handoffKey);
}
if (!content.value.trim()) loadLesson();

async function importText() {
  importing.value = true;
  try {
    const [path] = await api.pickAnyFiles(false, "选择 Word、Markdown 或文本文件");
    if (!path) return;
    const document = await api.parseTextFile(path);
    if (!document.trim()) throw new Error("文件中没有可读取的文字。");
    const name = /(?:^|[\\/])([^\\/]+)\.[^.]+$/.exec(path)?.[1] ?? "教学课件";
    title.value = document.match(/^#\s+(.+)$/m)?.[1] ?? name;
    content.value = document;
    slideIndex.value = 0;
  } catch (error) { message.error(String(error)); }
  finally { importing.value = false; }
}

async function exportPpt() {
  busy.value = true;
  try {
    const bytes = animated.value
      ? await api.renderUnitPptMaster(slides.value, true)
      : await (await import("../utils/exportPptx")).exportPptx(slides.value);
    const filename = title.value.trim().replace(/[<>:"/\\|?*]/g, "-").slice(0, 80) + ".pptx";
    await api.saveBinaryFile(bytes, filename);
    message.success("已保存可编辑的 PPTX");
  } catch (error) { if (!String(error).includes("取消")) message.error(String(error)); }
  finally { busy.value = false; }
}

async function exportMarkdown() {
  try {
    const filename = title.value.trim().replace(/[<>:"/\\|?*]/g, "-").slice(0, 80) + ".md";
    const body = /^#\s/.test(content.value.trim()) ? content.value : `# ${title.value.trim()}\n\n${content.value}`;
    await api.saveTextFile(body, filename);
    message.success("已保存课件 Markdown");
  } catch (error) { if (!String(error).includes("取消")) message.error(String(error)); }
}
</script>

<template>
  <main class="ppt-master">
    <h2>PPT Master</h2>
    <div class="editor-grid">
      <n-card title="课件内容" size="small">
        <n-space vertical>
          <n-space>
            <n-button :loading="importing" @click="importText">导入 Word / Markdown / 文本</n-button>
            <n-popconfirm v-if="incoming" @positive-click="loadLesson">
              <template #trigger><n-button>载入大单元教案</n-button></template>
              用刚发送的教案替换当前课件草稿？
            </n-popconfirm>
          </n-space>
          <n-input v-model:value="title" placeholder="课件标题" :input-props="{'aria-label':'课件标题'}" />
          <n-input v-model:value="content" type="textarea" :autosize="{minRows:16,maxRows:30}"
            placeholder="输入课件内容，可用 Markdown 二级标题划分章节" :input-props="{'aria-label':'课件内容'}" />
        </n-space>
      </n-card>
      <n-card title="逐页预览" size="small">
        <n-space vertical>
          <n-select v-model:value="theme" :options="templateOptions" aria-label="课件主题" />
          <n-select v-model:value="layout" aria-label="幻灯片版式"
            :options="[{label:'课堂任务卡',value:'cards'},{label:'教案讲义',value:'notes'}]" />
          <n-select v-if="lessonPages.length" :value="lessonPages.some(page => page.value === slideIndex) ? slideIndex : null"
            :options="lessonPages" placeholder="跳转到课时" aria-label="跳转到课时" @update:value="slideIndex = $event" />
          <img v-if="preview" :src="preview" :alt="'第 ' + (slideIndex + 1) + ' 页课件预览'" />
          <n-alert v-else type="info">填写标题和内容后预览课件。</n-alert>
          <n-space v-if="preview" align="center">
            <n-button size="small" :disabled="slideIndex === 0" @click="slideIndex--">上一页</n-button>
            <span>{{ slideIndex + 1 }} / {{ slides.length }}</span>
            <n-button size="small" :disabled="slideIndex >= slides.length - 1" @click="slideIndex++">下一页</n-button>
          </n-space>
          <n-space align="center">
            <label>场地图 <n-switch v-model:value="diagram" aria-label="场地图" /></label>
            <label>淡入动画 <n-switch v-model:value="animated" aria-label="淡入动画" /></label>
          </n-space>
          <n-space>
            <n-button type="primary" :disabled="!slides.length || slides.length > 160" :loading="busy" @click="exportPpt">保存 PPTX</n-button>
            <n-button :disabled="!slides.length" @click="exportMarkdown">导出 Markdown</n-button>
            <n-button text @click="api.openAiSource('https://github.com/hugohe3/ppt-master').catch(error => message.error(String(error)))">查看上游项目</n-button>
          </n-space>
          <n-alert v-if="slides.length > 160" type="warning">当前课件超过 160 页，请缩短内容后导出。</n-alert>
        </n-space>
      </n-card>
    </div>
  </main>
</template>

<style scoped>
.ppt-master h2 { margin-top: 0; }
.editor-grid { display: grid; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr); gap: 16px; align-items: start; }
img { display: block; width: 100%; aspect-ratio: 16/9; border: 1px solid var(--ty-border); border-radius: 8px; }
@media (max-width: 760px) { .editor-grid { grid-template-columns: 1fr; } }
</style>
