<script setup lang="ts">
import {ref} from "vue";

import {invoke} from "@tauri-apps/api/core";
import {NCard,NButton,NSpace} from "naive-ui";
const video=ref(""),audio=ref(""),status=ref(""),busy=ref(false),steps=ref(20),scale=ref(1.5);
async function pick(face:boolean){
  const file=await invoke<string|null>("plugin:dialog|open",{options:{multiple:false,filters:[{name:face?"人物视频":"配音",extensions:face?["mp4","mov","mkv","webm"]:["wav","mp3","m4a","aac","flac"]}]}});
  if(file)(face?video:audio).value=file;
}
async function render(){
  busy.value=true;
  try{
    const destination=await invoke<string|null>("plugin:dialog|save",{options:{defaultPath:"数字人配音.mp4",filters:[{name:"视频",extensions:["mp4"]}]}});
    if(!destination)return;
    status.value="本机正在处理，请保持页面开启…";
    status.value=await invoke<string>("latent_video",{video:video.value,audio:audio.value,destination,steps:steps.value,scale:scale.value});
  }catch(e){status.value=String(e)}finally{busy.value=false}
}
</script>
<template>
<n-card title="视频对口型 · LatentSync 1.5" size="small" style="margin-bottom:16px">
<p>使用已获授权的单人正脸视频和配音，建议先试 3～5 秒。需要本地模型、FFmpeg 和 NVIDIA 显卡。</p>
<n-space vertical>
<div><n-button :disabled="busy" @click="pick(true)">选人物视频</n-button>　{{video||"MP4 / MOV / MKV / WebM"}}</div>
<div><n-button :disabled="busy" @click="pick(false)">选择配音</n-button>　{{audio||"WAV / MP3 / M4A / AAC / FLAC"}}</div>
<n-space align="center"><label>推理步数 {{steps}} <input type="range" min="20" max="50" v-model.number="steps" :disabled="busy"/></label>
<label>引导强度 {{scale}} <input type="range" min="1" max="3" step=".1" v-model.number="scale" :disabled="busy"/></label>
<n-button type="primary" :loading="busy" :disabled="!video||!audio||busy" @click="render">生成 MP4</n-button></n-space>
<div role="status">{{status}}</div></n-space>
</n-card></template>