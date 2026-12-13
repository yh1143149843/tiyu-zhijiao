<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { NAlert, NButton, NCard, NInput, NPopconfirm, NSelect, NSpace, NSwitch, useMessage } from "naive-ui";
import { api } from "../api";
import { createUnitSlides, unitThemes, type UnitTheme } from "../utils/unitPresentation";

const draftKey = "tiyu.ppt-master.draft";
const handoffKey = "tiyu.ppt-master.handoff";
const incoming = ref(sessionStorage.getItem(handoffKey));
let draft: { scripts?:Record<number,string>;  title?: string; content?: string; theme?: UnitTheme; diagram?: boolean; animated?: boolean; layout?: "cards" | "notes" } = {};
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
const original = computed(() => title.value.trim() && content.value.trim()
  ? createUnitSlides(title.value.trim(), content.value, theme.value, diagram.value, layout.value) : []);
const scripts=ref<Record<number,string>>(draft.scripts??{});
const single=ref(false);
const singleTitle=ref("");
const singleBody=ref("");
const singleNote=ref("");
const singlePages=computed(()=>!singleTitle.value.trim()||!singleBody.value.trim()?[]:createUnitSlides(singleTitle.value,"## "+singleTitle.value+"\n"+singleBody.value,theme.value,false,"cards").slice(2));
const slides=computed(()=>single.value?singlePages.value.slice(0,1):original.value);
const note=computed({
  get:()=>single.value?singleNote.value:scripts.value[slideIndex.value]||"",
  set:(text:string)=>{if(single.value)singleNote.value=text;else scripts.value[slideIndex.value]=text}
});
const savedIndex=ref(0);
function toggleSingle(){
  if(!single.value){
    savedIndex.value=slideIndex.value;
    singleTitle.value=title.value.trim().slice(0,24);
    singleBody.value=content.value.split(/\r?\n/).filter(line=>line.trim()&&!line.startsWith("#")).slice(0,4).join("\n");
    singleNote.value="";
  }
  single.value=!single.value;
  slideIndex.value=single.value?0:savedIndex.value;
}
const instruction=ref("把动作要领改写为小学生能听懂的简短口令");
const editing=ref(false);
const result=ref("");
const source=ref("");
const selection=ref({start:0,end:0});
const template=ref("skill");
const templates=[
  {label:"专项技能新授",value:"skill",sections:["课堂目标","动作分解","分组练习","易错纠正","课堂评价"]},
  {label:"运动会动员",value:"meet",sections:["活动主题","比赛项目","分工与流程","安全与应急","赛风与纪律"]},
  {label:"体测分析汇报",value:"review",sections:["测试范围","成绩概览","薄弱项目","改进安排","复测计划"]},
];
function resetPages(){
  scripts.value={};slideIndex.value=0;single.value=false;result.value="";
}
function useTemplate(){
  const chosen=templates.find(t=>t.value===template.value)!;
  const subject=title.value.trim()||chosen.label;
  const lines=content.value.split(/\r?\n/).map(x=>x.trim()).filter(x=>x&&!x.startsWith("#"));
  const count=Math.max(1,Math.ceil(lines.length/chosen.sections.length));
  const prompts:Record<string,string[]>={
    skill:["观察示范，指出一个关键动作，并在练习中向同伴展示。","先完整示范，再慢速分解。学生说出动作顺序并徒手模仿。","两人一组，轮流练习与观察。每轮结束交换角色。","观察员每次只提出一个改进点，练习者调整后再试一次。","展示一次完整动作，说出本次进步和下一步目标。"],
    meet:["以班级为单位参与，明确集合地点、检录顺序和离场路线。","按径赛、田赛、集体项目核对名单，标记兼项冲突。","领队清点人数，检录员核对号码，裁判记录并复核成绩。","确认医疗点和疏散通道。遇突发情况暂停比赛并通知现场负责人。","尊重判罚，按规定渠道反馈异议。赛后清点器材和人数。"],
    review:["核对年级、班级、实测人数与免测人数。","分别汇总各项目的参与人数和达标情况，注明统计口径。","结合上期成绩，找出需要优先改进的项目。","按学生基础分组，安排专项练习，逐周记录完成情况。","统一复测条件，比较前后成绩并反馈个人进步。"]
  };
  title.value=subject;
  content.value=chosen.sections.map((heading,i)=>{
    const body=lines.slice(i*count,(i+1)*count).join("\n");
    return "## "+heading+"\n"+(body||prompts[chosen.value][i]);
  }).join("\n\n");
  resetPages();
}
function pageText(){
  const doc=new DOMParser().parseFromString(slides.value[slideIndex.value],"image/svg+xml");
  return Array.from(doc.querySelectorAll("text")).map(n=>n.textContent).filter(s=>s&&!/^\d+$/.test(s)).join("\n");
}
async function writeAI(speech:boolean){
  const page=slideIndex.value;
  const originalPage=slides.value[page];
  const body=content.value;
  const box=document.querySelector<HTMLTextAreaElement>('textarea[aria-label="课件内容"]');
  const start=box?.selectionStart??0,end=box?.selectionEnd??0;
  const input=speech?pageText():start!==end?body.slice(start,end):body;
  if(input.length>3700){message.warning("请先在课件内容中选中一段不超过 3700 字的文字");return}
  editing.value=true;
  try{
    const request=speech?"根据本页撰写一段约120字的中文演讲稿，用自然口语，直接输出讲稿。":
      "按要求修改下面的课件，保留 Markdown 标题层级和事实，只输出修改后的正文。要求："+instruction.value;
    const reply=await api.aiChat("","","",[{role:"user",content:request+"\n主题："+(single.value?singleTitle.value:title.value)+"\n材料：\n"+input}],true,"chat");
    if(!reply.content.trim())throw Error("模型没有返回内容");
    if(body!==content.value || originalPage!==slides.value[page])throw Error("课件内容已变化，请重新生成");
    if(speech){
      if(single.value)singleNote.value=reply.content.trim();else scripts.value[page]=reply.content.trim();
      slideIndex.value=page;
    }else{
      source.value=body;selection.value=start===end?{start:0,end:body.length}:{start,end};
      result.value=reply.content.trim();
    }
  }catch(error){message.error(String(error))}
  finally{editing.value=false}
}
function applyEdit(){
  if(source.value!==content.value){message.warning("原文已变化，请重新编辑");return}
  content.value=source.value.slice(0,selection.value.start)+result.value+source.value.slice(selection.value.end);
  result.value="";
}
const preview = computed(() => slides.value[slideIndex.value]
  ? "data:image/svg+xml;charset=utf-8," + encodeURIComponent(slides.value[slideIndex.value]) : "");
const lessonPages = computed(() => slides.value.flatMap((svg, index) => {
  const label = /font-size="32"[^>]*>(第\s*\d+\s*课时[^<]*)<\/text>/.exec(svg)?.[1];
  return label && !/目标与评价|（续）/.test(label) ? [{ label, value: index }] : [];
}));

watch([title, content, theme, diagram, animated, layout,scripts,single], () => {
  localStorage.setItem(draftKey, JSON.stringify({
    scripts:scripts.value,title: title.value, content: content.value, theme: theme.value,
    diagram: diagram.value, animated: animated.value, layout: layout.value,
  }));
},{deep:true});
watch(slides, (next) => { slideIndex.value = Math.max(0, Math.min(slideIndex.value, next.length - 1)); });

function loadLesson() {
  if (!incoming.value) return;
  const lesson = JSON.parse(incoming.value);
  resetPages();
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
    resetPages();
    content.value = document;
    slideIndex.value = 0;
  } catch (error) { message.error(String(error)); }
  finally { importing.value = false; }
}

async function exportCurrent(){
  try{
    const bytes=await (await import("../utils/exportPptx")).exportPptx([slides.value[slideIndex.value]],animated.value,[scripts.value[slideIndex.value]||""]);
    await api.saveBinaryFile(bytes,"课件-第"+(slideIndex.value+1)+"页.pptx");
  }catch(error){message.error(String(error))}
}
async function exportPpt() {
  busy.value = true;
  try {
    const bytes = await (await import("../utils/exportPptx")).exportPptx(slides.value, animated.value,slides.value.map((_,i)=>single.value?singleNote.value:scripts.value[i]||""));
    const filename = (single.value?singleTitle.value:title.value).trim().replace(/[<>:"/\\|?*]/g, "-").slice(0, 80) + ".pptx";
    await api.saveBinaryFile(bytes, filename);
    message.success("已保存可编辑的 PPTX");
  } catch (error) { if (!String(error).includes("取消")) message.error(String(error)); }
  finally { busy.value = false; }
}

async function exportMarkdown() {
  try {
    const filename = (single.value?singleTitle.value:title.value).trim().replace(/[<>:"/\\|?*]/g, "-").slice(0, 80) + ".md";
    const body = /^#\s/.test(content.value.trim()) ? content.value : `# ${title.value.trim()}\n\n${content.value}`;
    await api.saveTextFile(body, filename);
    message.success("已保存课件 Markdown");
  } catch (error) { if (!String(error).includes("取消")) message.error(String(error)); }
}
</script>

<template>
  <main class="ppt-master">
    <h2>PPT Master</h2>
    <n-space align="center" style="margin-bottom:16px">
      <n-select v-model:value="template" :options="templates" style="width:170px" />
      <n-popconfirm @positive-click="useTemplate"><template #trigger><n-button>按模板生成 PPT</n-button></template>将正文按模板重新分节并清除旧讲稿，继续吗？</n-popconfirm>
      <n-button @click="importText" :loading="importing">文档生成 PPT</n-button>
      <n-button @click="toggleSingle()">{{single?'恢复整套预览':'生成单页 PPT'}}</n-button>
      <n-button v-if="!single" :disabled="!slides.length" @click="exportCurrent()">导出当前页</n-button>
    </n-space>
    <n-alert v-if="single" style="margin-bottom:12px">单页模式 · 填写标题和最多四项内容，可单独保存为可编辑 PPTX。</n-alert>
    <div class="editor-grid">
      <n-card v-if="single" title="单页内容" size="small">
        <n-space vertical>
          <n-input v-model:value="singleTitle" maxlength="24" placeholder="单页标题"/>
          <n-input v-model:value="singleBody" type="textarea" :rows="8" placeholder="每行一项，最多四项"/>
          <n-alert v-if="singlePages.length>1" type="warning">内容已超出一页，请精简后保存。</n-alert>
        </n-space>
      </n-card>
      <n-card v-else title="课件内容" size="small">
        <n-space vertical>
          <n-space>
            <n-button :loading="importing" @click="importText">导入 Word / Markdown / 文本</n-button>
            <n-popconfirm v-if="incoming" @positive-click="loadLesson">
              <template #trigger><n-button>载入大单元教案</n-button></template>
              用刚发送的教案替换当前课件草稿？
            </n-popconfirm>
          </n-space>
          <n-input v-model:value="title" placeholder="课件标题" :input-props="{'aria-label':'课件标题'}" />
          <n-input v-model:value="content" type="textarea" :autosize="{minRows:9,maxRows:30}"
            placeholder="输入课件内容，可用 Markdown 二级标题划分章节" :input-props="{'aria-label':'课件内容'}" />
          <strong>本机 AI 编辑 · 可先选中一段正文</strong>
          <n-input v-model:value="instruction" placeholder="输入修改要求" />
          <n-button :loading="editing" :disabled="!content.trim()" @click="writeAI(false)">AI 编辑 PPT</n-button>
          <template v-if="result"><n-input v-model:value="result" type="textarea" :rows="6" /><n-space><n-button @click="applyEdit">应用修改</n-button><n-button @click="result=''">放弃</n-button></n-space></template>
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
            <label>淡入切换 <n-switch v-model:value="animated" aria-label="淡入切换" /></label>
          </n-space>
          <n-space>
            <n-button type="primary" :disabled="!slides.length || slides.length > 160 || (single && (!singleTitle.trim() || singlePages.length!==1))" :loading="busy" @click="exportPpt">保存 PPTX</n-button>
            <n-button v-if="!single" :disabled="!slides.length" @click="exportMarkdown">导出 Markdown</n-button>
            <n-button text @click="api.openAiSource('https://github.com/hugohe3/ppt-master').catch(error => message.error(String(error)))">查看上游项目</n-button>
          </n-space>
          <template v-if="preview">
            <n-button :loading="editing" @click="writeAI(true)">撰写演讲稿</n-button>
            <n-input v-model:value="note" type="textarea" :rows="4" placeholder="本页讲稿将写入 PPT 演讲者备注，调整分页后请核对。" />
          </template>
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
