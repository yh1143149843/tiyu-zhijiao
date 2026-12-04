<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { NButton, NCard, NInput, NSelect, NSpace, useDialog, useMessage } from "naive-ui";
import { api } from "../api";

type Field = "track" | "basketball" | "football" | "volleyball" | "badminton" | "tennis" | "table-tennis" | "blank";
const teams = {
  blue: {label:"蓝队", color:"#1f55ad"}, red: {label:"红队", color:"#a72c41"},
  green: {label:"绿队", color:"#286234"}, yellow: {label:"黄队", color:"#936000"},
  purple: {label:"紫队", color:"#713995"}, orange: {label:"橙队", color:"#a64415"},
} as const;
type Team = keyof typeof teams;
type Tool = Team | "cone" | "arrow" | "dashed" | "text";
type Point = { x: number; y: number };
type Mark = { tool: Tool; from: Point; to: Point; label: string; role?: string };
const W = 1000, H = 620;
const key = "tiyu.sports-drawing";
const field = ref<Field>("track");
const marks = ref<Mark[]>([]);
try {
  const data = JSON.parse(localStorage.getItem(key) ?? "null");
  if (data && ["track","basketball","football","volleyball","badminton","tennis","table-tennis","blank"].includes(data.field)) {
    field.value = data.field;
    if (Array.isArray(data.marks)) marks.value = data.marks;
  }
} catch { /* start with a blank drawing */ }
const selected = ref<Tool | "move">("blue");
const role = ref<string | null>(null);
const roles = ["球员", "队长", "二传", "自由人", "主攻", "副攻", "接应", "守门员", "裁判", "教练"];
const moves = ref<{ index: number; original: Mark }[]>([]);
let moving: { index: number; original: Mark; pointer: Point } | null = null;
const label = ref("");
const canvas = ref<HTMLCanvasElement | null>(null);
const message = useMessage();
const dialog = useDialog();
const exporting = ref(false);
let gesture: Point | null = null;
let cursor: Point | null = null;
const fields = [
  { value:"track", label:"田径场" }, { value:"basketball", label:"篮球场" },
  { value:"football", label:"足球场" }, { value:"volleyball", label:"排球场" },
  { value:"badminton", label:"羽毛球场" }, { value:"tennis", label:"网球场" },
  { value:"table-tennis", label:"乒乓球台" }, { value:"blank", label:"空白画布" },
];
const tools: { value: Tool; label: string }[] = [
  { value:"cone", label:"标志桶" }, { value:"arrow", label:"战术箭头" },
  { value:"dashed", label:"虚线路线" }, { value:"text", label:"文字标注" },
];

function fieldLines(ctx: CanvasRenderingContext2D) {
  ctx.fillStyle = { blank:"#faf9f4", track:"#a54e3e", basketball:"#b87b46", football:"#367552",
    volleyball:"#247674", badminton:"#277865", tennis:"#315e7e", "table-tennis":"#315e61" }[field.value];
  ctx.fillRect(0, 0, W, H);
  ctx.strokeStyle = "#fff8e8";
  ctx.lineWidth = 3;
  if (field.value === "track") {
    for (let i = 0; i < 7; i++) {
      const margin = 30 + i * 17;
      ctx.beginPath();
      ctx.roundRect(margin, margin, W - 2 * margin, H - 2 * margin, 280 - i * 17);
      if (i === 6) { ctx.fillStyle = "#47764e"; ctx.fill(); }
      ctx.stroke();
    }
  } else if (field.value === "volleyball") {
    const meter = 40;
    const courtL = 18 * meter, courtW = 9 * meter;
    const left = (W - courtL) / 2, top = (H - courtW) / 2;
    const right = left + courtL, bottom = top + courtW;
    const midX = W / 2;
    const free = 3 * meter;
    ctx.fillStyle = "#205f60";
    ctx.fillRect(left-free, top-free, courtL+2*free, courtW+2*free);
    ctx.fillStyle = "#c77648";
    ctx.fillRect(left, top, courtL, courtW);
    ctx.fillStyle = "#df9260";
    ctx.fillRect(midX-3*meter, top, 6*meter, courtW);
    ctx.lineWidth = .05 * meter;
    ctx.strokeRect(left+ctx.lineWidth/2, top+ctx.lineWidth/2, courtL-ctx.lineWidth, courtW-ctx.lineWidth);
    ctx.beginPath();
    const attacks = [-1, 1].map(side => midX + side*(3*meter-ctx.lineWidth/2));
    for (const x of [...attacks, midX]) {
      ctx.moveTo(x, top); ctx.lineTo(x, bottom);
    }
    for (const x of attacks) {
      for (const dir of [-1,1]) {
        const edge = dir < 0 ? top : bottom;
        for (let i = 0; i < 5; i++) {
          const start = edge + dir*(.20+i*.35)*meter;
          ctx.moveTo(x,start); ctx.lineTo(x,start+dir*.15*meter);
        }
      }
    }
    for (const dir of [-1,1]) {
      const edge = dir < 0 ? left : right;
      const x = edge + dir*.20*meter;
      for (const y of [top+ctx.lineWidth/2,bottom-ctx.lineWidth/2]) {
        ctx.moveTo(x,y); ctx.lineTo(x+dir*.15*meter,y);
      }
    }
    ctx.stroke();
  } else if (field.value === "basketball") {
    const meter = 30;
    const length = 28 * meter, width = 15 * meter;
    const top = (H - width) / 2, left = (W - length) / 2;
    ctx.strokeRect(left, top, length, width);
    ctx.beginPath();
    ctx.moveTo(W/2, top); ctx.lineTo(W/2, top+width); ctx.stroke();
    ctx.beginPath(); ctx.arc(W/2,H/2,1.8*meter,0,Math.PI*2); ctx.stroke();
    const radius = 6.75 * meter;
    const corner = (7.5 - .9) * meter;
    const angle = Math.asin(corner / radius);
    for (const side of [1, -1]) {
      ctx.save();
      ctx.translate(side === 1 ? left : W-left, H/2);
      ctx.scale(side, 1);
      const hoop = 1.575 * meter;
      const arcEnd = hoop + radius * Math.cos(angle);
      ctx.beginPath();
      ctx.moveTo(0, -corner); ctx.lineTo(arcEnd, -corner);
      ctx.arc(hoop, 0, radius, -angle, angle);
      ctx.lineTo(0,corner); ctx.stroke();
      ctx.strokeRect(0, -2.45*meter, 5.8*meter, 4.9*meter);
      ctx.beginPath(); ctx.arc(5.8*meter,0,1.8*meter,-Math.PI/2,Math.PI/2); ctx.stroke();
      ctx.beginPath(); ctx.arc(hoop,0,.225*meter,0,2*Math.PI); ctx.stroke();
      ctx.beginPath(); ctx.arc(hoop,0,1.3*meter,-Math.PI/2,Math.PI/2); ctx.stroke();
      ctx.restore();
    }
  } else if (field.value === "football") {
    ctx.strokeRect(48, 48, 904, 524);
    ctx.beginPath(); ctx.moveTo(500,48); ctx.lineTo(500,572); ctx.stroke();
    ctx.beginPath(); ctx.arc(500,310,78,0,2*Math.PI); ctx.stroke();
    for (const x of [48, 797]) ctx.strokeRect(x,165,155,290);
    for (const x of [203, 797]) {
      ctx.beginPath();
      ctx.arc(x,310,65,x<500?-Math.PI/2:Math.PI/2,x<500?Math.PI/2:Math.PI*1.5);
      ctx.stroke();
    }
  } else if (field.value !== "blank") {
    const kind = field.value;
    const specs = {
      badminton: {length:13.4,width:6.1,singles:5.18,front:1.98,back:5.94},
      tennis: {length:23.77,width:10.97,singles:8.23,front:6.4,back:0},
      "table-tennis": {length:2.74,width:1.525,singles:1.525,front:0,back:0},
    }[kind];
    const scale = Math.min(760/specs.length, 420/specs.width);
    const width = specs.width * scale, length = specs.length * scale;
    const left = (W-length)/2, top = (H-width)/2;
    function line(x1:number,y1:number,x2:number,y2:number) {
      ctx.beginPath(); ctx.moveTo(x1,y1); ctx.lineTo(x2,y2); ctx.stroke();
    }
    ctx.strokeRect(left,top,length,width);
    line(W/2,top-8,W/2,top+width+8);
    for (const direction of [-1,1]) {
      const y = H/2 + direction*specs.singles*scale/2;
      if (specs.singles !== specs.width) line(left,y,left+length,y);
      const x = W/2 + direction*specs.front*scale;
      if (specs.front) line(x,H/2-specs.singles*scale/2,x,H/2+specs.singles*scale/2);
      if (specs.back) {
        const back = W/2+direction*specs.back*scale;
        line(back,top,back,top+width);
      }
      const middleEnd = kind === "tennis" ? x : W/2+direction*length/2;
      line(kind === "badminton" ? x : W/2,H/2,middleEnd,H/2);
    }
  }
}

function drawMark(ctx: CanvasRenderingContext2D, mark: Mark) {
  const { from: {x,y}, to, tool, label } = mark;
  ctx.save();
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.font = "bold 22px sans-serif";
  if (tool === "arrow" || tool === "dashed") {
    const angle = Math.atan2(to.y-y,to.x-x);
    ctx.strokeStyle="#ffeb80"; ctx.fillStyle="#ffeb80"; ctx.lineWidth=6; ctx.lineCap="round";
    if (tool === "dashed") ctx.setLineDash([12,9]);
    ctx.beginPath(); ctx.moveTo(x,y); ctx.lineTo(to.x,to.y); ctx.stroke();
    ctx.setLineDash([]);
    ctx.beginPath(); ctx.moveTo(to.x,to.y);
    ctx.lineTo(to.x-22*Math.cos(angle-.45),to.y-22*Math.sin(angle-.45));
    ctx.lineTo(to.x-22*Math.cos(angle+.45),to.y-22*Math.sin(angle+.45)); ctx.fill();
  } else if (tool === "text") {
    ctx.strokeStyle="#172620"; ctx.fillStyle="#fff"; ctx.lineWidth=5;
    ctx.strokeText(label,x,y); ctx.fillText(label,x,y);
  } else if (tool === "cone") {
    ctx.fillStyle="#ffb84f"; ctx.strokeStyle="#412311"; ctx.lineWidth=3;
    ctx.beginPath(); ctx.moveTo(x,y-15);ctx.lineTo(x+13,y+13);ctx.lineTo(x-13,y+13);ctx.closePath();ctx.fill();ctx.stroke();
  } else {
    ctx.fillStyle=teams[tool].color; ctx.strokeStyle="#fff";ctx.lineWidth=3;
    ctx.beginPath();ctx.arc(x,y,19,0,Math.PI*2);ctx.fill();ctx.stroke();
    ctx.fillStyle="#fff";
    ctx.beginPath();ctx.arc(x,y-6,4.6,0,Math.PI*2);ctx.fill();
    ctx.beginPath();ctx.roundRect(x-8,y+1,16,9,[5,5,2,2]);ctx.fill();
    const caption = [label, mark.role].filter(Boolean).join(" · ");
    if (caption) {
      ctx.font="bold 15px sans-serif";ctx.strokeStyle="#1a261f";ctx.lineWidth=4;
      ctx.strokeText(caption,x,y+29);ctx.fillText(caption,x,y+29);
    }
  }
  ctx.restore();
}

function render() {
  const ctx = canvas.value?.getContext("2d");
  if (!ctx) return;
  ctx.setTransform(ctx.canvas.width / W, 0, 0, ctx.canvas.height / H, 0, 0);
  fieldLines(ctx);
  for (const mark of marks.value) drawMark(ctx, mark);
  if (gesture && cursor && (selected.value === "arrow" || selected.value === "dashed")) drawMark(ctx, { tool:selected.value, from:gesture, to:cursor, label:"" });
}
function point(event: PointerEvent): Point {
  const rect = canvas.value!.getBoundingClientRect();
  return {x:Math.min(W,Math.max(0,(event.clientX-rect.left)*W/rect.width)),
    y:Math.min(H,Math.max(0,(event.clientY-rect.top)*H/rect.height))};
}
function start(event: PointerEvent) {
  if (event.button !== 0) return;
  const from = point(event);
  const tool = selected.value;
  if (tool === "move") {
    const index = marks.value.map(mark => mark.tool in teams && Math.hypot(mark.from.x-from.x, mark.from.y-from.y) <= 24).lastIndexOf(true);
    if (index < 0) return;
    moving = {index, original:{...marks.value[index]}, pointer:from};
    canvas.value?.setPointerCapture(event.pointerId);
  } else if (tool === "arrow" || tool === "dashed") {
    gesture = from; cursor = from;
    canvas.value?.setPointerCapture(event.pointerId);
  } else {
    if (tool === "text" && !label.value.trim()) { message.info("先填写要放置的文字"); return; }
    moves.value = [];
    marks.value.push({tool,from,to:from,label:label.value.trim().slice(0,tool==="text"?50:3), role:tool in teams ? role.value ?? undefined : undefined});
  }
}
function move(event: PointerEvent) {
  if (moving) {
    const to = point(event);
    const from = {
      x: Math.min(W, Math.max(0, moving.original.from.x + to.x-moving.pointer.x)),
      y: Math.min(H, Math.max(0, moving.original.from.y + to.y-moving.pointer.y)),
    };
    marks.value[moving.index] = {...moving.original,from,to:from};
  } else if (gesture) { cursor=point(event);render(); }
}
function cancel() {
  if (moving) { marks.value[moving.index] = moving.original; moving=null; }
  gesture=null; cursor=null; render();
}
function undo() {
  const moved = moves.value.pop();
  if (moved) marks.value[moved.index] = moved.original;
  else marks.value.pop();
}
function end(event: PointerEvent) {
  if (moving) {
    if (Math.hypot(point(event).x-moving.pointer.x,point(event).y-moving.pointer.y)>2) moves.value.push(moving);
    moving=null;
    return;
  }
  if (!gesture) return;
  const to=point(event);
  if (Math.hypot(to.x-gesture.x,to.y-gesture.y)>7 && (selected.value === "arrow" || selected.value === "dashed")) {
    moves.value = [];
    marks.value.push({tool:selected.value,from:gesture,to,label:""});
  }
  cancel();
}
function clearDrawing() {
  dialog.warning({title:"清空绘图",content:"清除画布上的人物、路线和文字。",positiveText:"清空",negativeText:"取消",onPositiveClick:()=>{marks.value=[];moves.value=[];}});
}
async function exportPng() {
  if (!canvas.value || exporting.value) return;
  exporting.value=true;
  try {
    const blob = await new Promise<Blob | null>(resolve => canvas.value!.toBlob(resolve,"image/png"));
    if (!blob) throw new Error("无法生成 PNG");
    await api.saveBinaryFile(Array.from(new Uint8Array(await blob.arrayBuffer())), "体育绘图.png");
    message.success("已保存 PNG");
  } catch (error) {
    if (!String(error).includes("取消")) message.error(String(error));
  } finally { exporting.value=false; }
}
let observer: ResizeObserver | undefined;
onMounted(() => {
  if (!canvas.value) return;
  observer = new ResizeObserver(([entry]) => {
    const target = canvas.value;
    if (!target || !entry.contentRect.width) return;
    const ratio = Math.min(devicePixelRatio || 1, 2);
    target.width = Math.round(entry.contentRect.width * ratio);
    target.height = Math.round(entry.contentRect.height * ratio);
    render();
  });
  observer.observe(canvas.value);
  render();
});
onUnmounted(() => observer?.disconnect());
watch([field,marks],()=> {
  render();
  localStorage.setItem(key,JSON.stringify({field:field.value,marks:marks.value}));
},{deep:true});
</script>

<template>
  <main class="drawing">
    <h2>体育绘图</h2>
    <n-card size="small">
      <div class="drawing-toolbar">
        <n-space wrap align="center">
          <n-select v-model:value="field" :options="fields" style="width:116px" aria-label="场地" />
          <n-select :value="selected in teams ? selected : null" :options="Object.entries(teams).map(([value, team]) => ({value,label:team.label}))"
            placeholder="队伍人物" style="width:108px" aria-label="队伍人物" @update:value="value => selected = value as Team" />
          <n-button v-for="tool in tools" :key="tool.value" size="small"
            :type="selected===tool.value?'primary':'default'" :aria-pressed="selected===tool.value" @click="selected=tool.value">{{ tool.label }}</n-button>
          <n-select v-if="selected in teams" v-model:value="role" :options="roles.map(value=>({label:value,value}))" style="width:100px"
            placeholder="角色" aria-label="球员角色" clearable />
          <n-button size="small" :type="selected==='move'?'primary':'default'" @click="selected='move'">移动人物</n-button>
          <n-input v-model:value="label" placeholder="号码或标注" :maxlength="50" style="width:112px" />
        </n-space>

      </div>
      <div class="drawing-caption">
        <p class="drawing-hint">点场地放置人物或标记，选择「移动人物」后拖动调整位置。</p>
        <n-space justify="end" class="drawing-actions">
          <n-button size="small" :disabled="!marks.length" @click="undo">撤销</n-button>
          <n-button size="small" :disabled="!marks.length" @click="clearDrawing">清空绘图</n-button>
          <n-button size="small" type="primary" :loading="exporting" @click="exportPng">导出 PNG</n-button>
        </n-space>
      </div>
      <canvas ref="canvas" :width="W" :height="H" aria-label="体育绘图画布"
        @pointerdown="start" @pointermove="move" @pointerup="end" @pointercancel="cancel" />
    </n-card>
  </main>
</template>

<style scoped>
.drawing { width:100%; }
.drawing h2 { margin-top:0; }
.drawing-hint { opacity:.75; margin:0; }
.drawing-caption { display:flex; flex-wrap:wrap; align-items:center; gap:8px; margin:10px 0 6px; }
canvas { display:block; width:100%; height:auto; aspect-ratio:1000 / 620; border-radius:10px; touch-action:none; cursor:crosshair; }
.drawing-toolbar { display:flex; flex-wrap:wrap; align-items:center; gap:8px; }
.drawing-actions { margin-left:auto; }
</style>
