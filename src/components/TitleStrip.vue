<script setup lang="ts">
import {ref,computed,onUnmounted} from "vue";
import {invoke} from "@tauri-apps/api/core";
import {NPopover} from "naive-ui";
import WeatherStrip from "./WeatherStrip.vue";
const maximized=ref(false);
async function act(action:string){
  if(!("__TAURI_INTERNALS__" in window))return;
  try {maximized.value=await invoke<boolean>("window_action",{action})}
  catch(e){if(action!=="state")alert("窗口操作失败 "+String(e))}
}
function drag(e:MouseEvent){
  if(e.button!==0 || !(e.target instanceof Element) || e.target.closest(".status,.actions"))return;
  e.preventDefault();
  void act(e.detail===2?"toggle":"drag");
}
function syncSize(){void act("state")}
void syncSize();
window.addEventListener("resize",syncSize);
onUnmounted(()=>window.removeEventListener("resize",syncSize));
const zones=(Intl as typeof Intl & {supportedValuesOf:(k:string)=>string[]}).supportedValuesOf("timeZone");
const zone=ref(localStorage.getItem("ty.zone")||"Asia/Shanghai");
if(!zones.includes(zone.value))zone.value="Asia/Shanghai";
const format=ref(localStorage.getItem("ty.hour")||"24");
const now=ref(Date.now());
const timer=setInterval(()=>now.value=Date.now(),1000);
onUnmounted(()=>clearInterval(timer));
const formatter=computed(()=>new Intl.DateTimeFormat("zh-CN",{timeZone:zone.value,hour:"2-digit",minute:"2-digit",second:"2-digit",hour12:format.value==="12"}));
const dateText=computed(()=>new Intl.DateTimeFormat("zh-CN",{timeZone:zone.value,year:"numeric",month:"numeric",day:"numeric",weekday:"short"}).format(now.value).replace("周"," 周"));
const names:Record<string,string>={"Asia/Shanghai":"北京","Asia/Tokyo":"东京","Europe/London":"伦敦","America/New_York":"纽约","Asia/Hong_Kong":"香港","Australia/Sydney":"悉尼"};
function save(){localStorage.setItem("ty.zone",zone.value);localStorage.setItem("ty.hour",format.value)}
</script>
<template>
<header class="bar" @mousedown="drag">
<b>体育智教 · 教师工作台</b>
<div class="status"><WeatherStrip/>
<n-popover trigger="click" placement="bottom">
<template #trigger><button class="clock" title="更换地区与时间显示"><span>{{dateText}}</span><span>{{names[zone]||zone.split("/").pop()}}时间</span><strong>{{formatter.format(now)}}</strong></button></template>
<div class="prefs"><strong>地区与时间</strong>
<select v-model="zone" aria-label="时区" @change="save"><option v-for="z in [...new Set([...Object.keys(names),...zones])]" :key="z" :value="z">{{names[z]}} {{z}}</option></select>
<select v-model="format" aria-label="时间制" @change="save"><option value="24">24 小时制</option><option value="12">12 小时制</option></select>
<small>显示所选地区的当地时间，待办提醒仍按北京时间。</small></div>
</n-popover></div>
<div class="actions">
  <button title="最小化" aria-label="最小化" @click="act('minimize')">
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 8.5h11"/></svg>
  </button>
  <button :title="maximized?'还原':'最大化'" :aria-label="maximized?'还原':'最大化'" @click="act('toggle')">
    <svg viewBox="0 0 16 16" aria-hidden="true">
      <path v-if="maximized" d="M5.5 5.5v-3h8v8h-3M2.5 5.5h8v8h-8z"/>
      <rect v-else x="3" y="3" width="10" height="10" rx="1"/>
    </svg>
  </button>
  <button title="关闭" aria-label="关闭" @click="act('close')">
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 3l10 10M13 3L3 13"/></svg>
  </button>
</div>
</header></template>
<style scoped>
.bar{height:36px;box-sizing:border-box;position:relative;z-index:10;background:var(--ty-surface);color:var(--ty-text);display:flex;align-items:center;justify-content:space-between;user-select:none;font:13px "Microsoft YaHei",sans-serif;padding-left:16px}
.status,.actions{display:flex;align-items:center}.status{position:absolute;right:162px;gap:12px}
button{background:none;border:none;color:inherit;cursor:pointer}.bar>b{flex:none;white-space:nowrap}
.actions{gap:2px;padding-right:5px}
.actions button{display:grid;place-items:center;width:42px;height:30px;padding:0;border-radius:7px;transition:background-color .15s,color .15s}
.actions svg{width:16px;height:16px;fill:none;stroke:currentColor;stroke-width:1.35;stroke-linecap:round;stroke-linejoin:round;pointer-events:none}
button:hover{background:var(--ty-tint)}.actions button:last-child:hover{background:#c42b1c;color:white}
.clock{font:inherit;font-variant-numeric:tabular-nums;color:var(--ty-accent);padding:5px 10px;display:flex;align-items:center;gap:10px;border-radius:16px}.clock span{color:var(--ty-text);font-size:12px}.clock strong{font-size:16px;letter-spacing:.4px}.clock span+span{opacity:.78}@media(max-width:1120px){.status{right:144px;gap:3px;font-size:12px}.clock{gap:6px}}
.prefs{display:grid;gap:10px}.prefs select{padding:6px;color:var(--ty-text);background:var(--ty-surface);border:1px solid var(--ty-border);border-radius:6px}
</style>