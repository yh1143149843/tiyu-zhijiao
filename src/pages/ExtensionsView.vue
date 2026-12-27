<script setup lang="ts">
import {onMounted,ref} from "vue";
import {invoke} from "@tauri-apps/api/core";
import {NCard,NButton,useMessage} from "naive-ui";
import {useRouter} from "vue-router";
const router=useRouter(), message=useMessage();
const items=ref([
  {kind:"image",name:"AI 生图",path:"/image-gen",desc:"文生图、参考图重绘 · Windows x64 / Vulkan。安装包约 31 MB，首次安装还会从 Hugging Face 下载约 2 GB 的 SD 1.5 模型。",ready:false},
  {kind:"avatar",name:"离线数字人",path:"/avatar",desc:"3D 角色、口型分析与视频制作 · 约 95 MB，需要 WebGL 2。高阶视频对口型需另配 LatentSync。",ready:false}
]);
const busy=ref(""),error=ref("");
async function refresh(){
  for(const item of items.value)item.ready=await invoke<boolean>("extension_ready",{kind:item.kind}).catch(()=>false);
}
async function install(kind:string){
  if(busy.value)return;
  busy.value=kind;error.value="";
  try{
    await invoke("install_extension",{kind});
    await refresh();
    message.success("扩展已安装");
  }catch(e){error.value=String(e)+"。可从 GitHub v0.6.4 下载 TiyuZhijiao-"+kind+"-1.exe 安装，再点重新检测。"}
  finally{busy.value=""}
}
onMounted(refresh);
</script>
<template>
<section style="max-width:920px">
<h2>扩展中心</h2>
<p>按需安装，更新主程序时保留已安装的扩展。安装期间请留在本页。</p>
<n-card v-for="item in items" :key="item.kind" :title="item.name" style="margin:16px 0">
<template #header-extra>{{item.ready?"已安装":"可选安装"}}</template>
<p>{{item.desc}}</p>
<n-button v-if="item.ready" type="primary" @click="router.push(item.path)">打开{{item.name}}</n-button>
<n-button v-else type="primary" :disabled="!!busy" :loading="busy===item.kind" @click="install(item.kind)">{{busy===item.kind?"下载、校验并安装中":"下载并安装"}}</n-button>
<n-button v-if="item.kind==='image'&&!item.ready" text style="margin-left:18px" @click="router.push(item.path)">使用已有 ComfyUI</n-button>
</n-card>
<n-button :disabled="!!busy" @click="refresh">重新检测</n-button>
<p role="alert">{{error}}</p>
</section>
</template>
