<script setup lang="ts">
import {ref,computed,onUnmounted} from "vue";
import {getCurrentWindow} from "@tauri-apps/api/window";
import {NPopover} from "naive-ui";
import WeatherStrip from "./WeatherStrip.vue";
const win="__TAURI_INTERNALS__" in window ? getCurrentWindow():null;
const zones=(Intl as typeof Intl & {supportedValuesOf:(k:string)=>string[]}).supportedValuesOf("timeZone");
const zone=ref(localStorage.getItem("ty.zone")||"Asia/Shanghai");
if(!zones.includes(zone.value))zone.value="Asia/Shanghai";
const format=ref(localStorage.getItem("ty.hour")||"24");
const now=ref(Date.now());
const timer=setInterval(()=>now.value=Date.now(),1000);
onUnmounted(()=>clearInterval(timer));
const formatter=computed(()=>new Intl.DateTimeFormat("zh-CN",{timeZone:zone.value,month:"2-digit",day:"2-digit",weekday:"short",hour:"2-digit",minute:"2-digit",second:"2-digit",hour12:format.value==="12"}));
const names:Record<string,string>={"Asia/Shanghai":"北京","Asia/Tokyo":"东京","Europe/London":"伦敦","America/New_York":"纽约","Asia/Hong_Kong":"香港","Australia/Sydney":"悉尼"};
function save(){localStorage.setItem("ty.zone",zone.value);localStorage.setItem("ty.hour",format.value)}
</script>
<template>
<header class="bar" data-tauri-drag-region>
<b data-tauri-drag-region>体育智教 · 教师工作台</b>
<div class="status"><WeatherStrip/>
<n-popover trigger="click" placement="bottom">
<template #trigger><button class="clock" title="更换地区与时间显示">{{names[zone]||zone.split("/").pop()}}时间　{{formatter.format(now)}}</button></template>
<div class="prefs"><strong>地区与时间</strong>
<select v-model="zone" aria-label="时区" @change="save"><option v-for="z in [...new Set([...Object.keys(names),...zones])]" :key="z" :value="z">{{names[z]}} {{z}}</option></select>
<select v-model="format" aria-label="时间制" @change="save"><option value="24">24 小时制</option><option value="12">12 小时制</option></select>
<small>显示所选地区的当地时间，待办提醒仍按北京时间。</small></div>
</n-popover></div>
<div class="actions"><button title="最小化" @click="win?.minimize()">—</button><button title="最大化或还原" @click="win?.toggleMaximize()">□</button><button title="关闭" @click="win?.close()">×</button></div>
</header></template>
<style scoped>
.bar{height:36px;box-sizing:border-box;position:relative;background:var(--ty-surface);color:var(--ty-text);display:flex;align-items:center;justify-content:space-between;user-select:none;font:13px "Microsoft YaHei",sans-serif;padding-left:16px}
.status,.actions{display:flex;align-items:center}.status{position:absolute;right:162px;gap:12px}
button{background:none;border:none;color:inherit;cursor:pointer}.actions button{width:46px;height:34px;font-size:17px}button:hover{background:var(--ty-tint)}.actions button:last-child:hover{background:#c42b1c;color:white}
.clock{font:inherit;font-variant-numeric:tabular-nums;color:var(--ty-accent);padding:5px 10px;border-left:1px solid var(--ty-border)}
.prefs{display:grid;gap:10px}.prefs select{padding:6px;color:var(--ty-text);background:var(--ty-surface);border:1px solid var(--ty-border);border-radius:6px}
</style>