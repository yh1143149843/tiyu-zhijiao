<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { NButton, NDropdown, useMessage } from "naive-ui";

defineProps<{ collapsed: boolean }>();

const message = useMessage();
const shortcuts = { KeyR: "region", KeyL: "scroll", KeyF: "screen" } as const;
const options = [
  { label: "区域截图 · Ctrl+Shift+R", key: "region" },
  { label: "滚动长图 · Ctrl+Shift+L", key: "scroll" },
  { label: "全屏截图 · Ctrl+Shift+F", key: "screen" },
];
function capture(mode: string) {
  void invoke("sharex_capture", { mode, workflow: null }).catch(error => message.error(String(error)));
}
function onKeydown(event: KeyboardEvent) {
  if (event.repeat || !event.ctrlKey || !event.shiftKey || event.altKey || event.metaKey) return;
  const mode = shortcuts[event.code as keyof typeof shortcuts];
  if (!mode) return;
  event.preventDefault();
  capture(mode);
}
onMounted(() => window.addEventListener("keydown", onKeydown, true));
onUnmounted(() => window.removeEventListener("keydown", onKeydown, true));
</script>

<template>
  <n-dropdown trigger="click" placement="right-end" :options="options" @select="capture">
    <n-button class="capture-entry" size="small" quaternary aria-label="截图菜单" title="截图菜单">{{ collapsed ? "截图" : "▣ 截图" }}</n-button>
  </n-dropdown>
</template>

<style scoped>
.capture-entry { flex:none; align-self:flex-start; margin:2px 8px; }
</style>
