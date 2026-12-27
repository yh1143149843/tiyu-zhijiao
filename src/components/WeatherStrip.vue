<script setup lang="ts">
import {cnAir,pollutants} from '../utils/cnAir';
import {computed,ref,onMounted,onUnmounted} from "vue";
import {NPopover,NButton,NInput} from "naive-ui";
type City={name:string;latitude:number;longitude:number;admin1?:string;timezone?:string};
const city=ref<City>({name:"成都",latitude:30.67,longitude:104.06});
try {city.value=JSON.parse(localStorage.getItem("ty.weather.city")||"null")||city.value}catch{}
const keyword=ref("");
const cities=ref<City[]>([]);
const hint=ref("");
const weather=ref("");
const air=ref("");
const level=computed(()=>{
  const v=Number(air.value.split(" ").pop());
  return Number.isFinite(v)?[50,100,150,200,300,Infinity].findIndex(x=>v<=x):6;
});
const levels=["优","良","轻度污染","中度污染","重度污染","严重污染",""];
const dots=["#16a463","#e6b300","#ed8324","#e04449","#9957c7","#852240","#899491"];
const detail=ref("");
const updated=ref("");
let timer:number;
let run=0;
async function load(url:string){
  const response=await fetch(url,{signal:AbortSignal.timeout(12000)});
  if(!response.ok)throw Error("天气服务暂不可用");
  return response.json();
}
async function search(){
  if(!keyword.value.trim())return;
  cities.value=[];
  hint.value="查询中…";
  try{
    cities.value=(await load("https://geocoding-api.open-meteo.com/v1/search?language=zh&count=8&name="+encodeURIComponent(keyword.value.trim()))).results||[];
    hint.value=cities.value.length?"":"未找到，请试市名";
  }catch{hint.value="城市查询失败，请重试"}
}
function describe(code:number){
  if(code===0)return "晴";
  if(code<=3)return ["晴","少云","多云","阴"][code];
  if(code<=48)return "雾";
  if(code<=67)return "雨";
  if(code<=77)return "雪";
  if(code<=82)return "阵雨";
  return code<=86?"阵雪":"雷雨";
}
function daily(){
  const day=new Date().toLocaleDateString("sv-SE",{timeZone:city.value.timezone||"Asia/Shanghai"});
  const key="ty.cn2026.daily."+city.value.latitude+","+city.value.longitude;
  if(localStorage.getItem(key)===day){
    const [w,a,d,t]=JSON.parse(localStorage.getItem(key+".data")||'["今日未获取，请刷新","","",""]');
    weather.value=w;air.value=a;detail.value=d;updated.value=t;return;
  }
  void refresh();
}
async function refresh(){
  const key="ty.cn2026.daily."+city.value.latitude+","+city.value.longitude;
  const tz=city.value.timezone||"Asia/Shanghai";
  const day=new Date().toLocaleDateString("sv-SE",{timeZone:tz});
  localStorage.setItem(key,day);
  localStorage.removeItem(key+".data");
  const id=++run;
  const params="latitude="+city.value.latitude+"&longitude="+city.value.longitude+"&timezone="+encodeURIComponent(tz);
  const [w,a]=await Promise.allSettled([
    load("https://api.open-meteo.com/v1/forecast?"+params+"&current=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min,precipitation_probability_max&forecast_days=1"),
    load("https://air-quality-api.open-meteo.com/v1/air-quality?"+params+"&current="+pollutants)
  ]);
  if(id!==run)return;
  const info=w.status==="fulfilled"?w.value:null;
  const quality=a.status==="fulfilled"?a.value.current:null;
  weather.value=Number.isFinite(info?.current?.temperature_2m)?describe(info.current.weather_code)+" "+Math.round(info.current.temperature_2m)+"°C":"天气暂缺";
  detail.value=info?.daily?Math.round(info.daily.temperature_2m_min[0])+"～"+Math.round(info.daily.temperature_2m_max[0])+"°C · 降水概率 "+(info.daily.precipitation_probability_max[0]??"—")+"%":"";
  const score=cnAir(quality);
  air.value=score===null?"国标 AQI 暂缺":"国标 AQI "+score;
  updated.value=day+" · 天气 "+(info?.current?.time?.slice(11)||"—")+" · 空气 "+(quality?.time?.slice(11)||"—")+" · PM2.5 "+(quality?.pm2_5??"—")+" μg/m³";
  localStorage.setItem(key+".data",JSON.stringify([weather.value,air.value,detail.value,updated.value]));
}
function choose(c:City){
  city.value=c;localStorage.setItem("ty.weather.city",JSON.stringify(c));
  cities.value=[];keyword.value="";weather.value=air.value=detail.value=updated.value="";run++;daily();
}
onMounted(()=>{daily();timer=window.setInterval(daily,60000)});
onUnmounted(()=>{run++;clearInterval(timer)});
</script>
<template>
<n-popover trigger="click" placement="bottom">
<template #trigger><button class="forecast" aria-label="天气与空气质量"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"><circle cx="9" cy="9" r="4" fill="#f3bf51" stroke="#df9626"/><path d="M9 1v2M1 9h2M3 3l1.5 1.5M15 3l-1 1" stroke="#df9626"/><path d="M7 20a4 4 0 1 1 1-8 6 6 0 0 1 11 2 3 3 0 0 1 0 6Z" fill="var(--ty-surface)"/></svg><b>{{city.name}}</b>{{weather||"更新中…"}}<span v-if="air"><i :style="{background:dots[level]}"></i>{{air}} {{levels[level]}}</span></button></template>
<div class="panel"><strong>{{city.name}} · {{weather}}　{{air}}</strong><span>{{detail}}</span><small>{{updated}}</small>
<small>Open-Meteo · CAMS 模型估算（HJ 633—2026，非监测站实测） · 每日一次 · 可手动刷新</small>
<form @submit.prevent="search"><n-input v-model:value="keyword" placeholder="输入城市名"/><n-button attr-type="submit">查找</n-button><n-button @click="refresh">刷新</n-button></form>
<span v-if="hint">{{hint}}</span><n-button v-for="c in cities" :key="c.latitude+','+c.longitude" @click="choose(c)">{{c.admin1}} {{c.name}}</n-button></div>
</n-popover>
</template>
<style scoped>
.forecast{display:flex;align-items:center;gap:7px;border:0;background:var(--ty-tint);color:var(--ty-accent);font:inherit;padding:3px 5px 3px 10px;border-radius:16px;white-space:nowrap;cursor:pointer}
.forecast b{max-width:88px;overflow:hidden;text-overflow:ellipsis}
.forecast span{display:flex;align-items:center;gap:6px;border-radius:14px;padding:4px 9px;font-size:12px;background:var(--ty-surface);color:var(--ty-text)}
i{width:8px;height:8px;border-radius:50%}.panel{display:grid;gap:9px;max-width:340px}form{display:flex;gap:6px}
</style>