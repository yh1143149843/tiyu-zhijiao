<script setup lang="ts">
import {ref} from "vue";
import {invoke} from "@tauri-apps/api/core";
import {NButton,useMessage} from "naive-ui";
const working=ref(false);
const message=useMessage();
async function update(){
  if(working.value)return;
  working.value=true;
  const notice=message.loading("正在检查 GitHub 版本，有新版将自动下载并重启…",{duration:0});
  try{
    const result=await invoke<string>("update_windows");
    message.success(result);
  }catch(error){message.error(String(error),{duration:7000})}
  finally{notice.destroy();working.value=false}
}
</script>
<template>
<n-button size="small" text type="primary" :loading="working" title="检查正式版，自动安装新版并重启，请先保存工作" @click="update">{{working?"检查中":"更新"}}</n-button>
</template>
