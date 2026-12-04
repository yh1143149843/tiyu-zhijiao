<script setup lang="ts">
import { onMounted, onUnmounted } from "vue";
import { useMessage } from "naive-ui";
import { todos } from "../stores/workbench";

const message = useMessage();
let timer: ReturnType<typeof setInterval>;

function remind() {
  const due = todos.value.filter(todo => {
    if (todo.done || todo.reminded || todo.remindBefore < 0) return false;
    const dueAt = Date.parse(`${todo.date}T${todo.time}:00+08:00`) - todo.remindBefore * 60_000;
    return dueAt <= Date.now();
  });
  if (!due.length) return;
  for (const todo of due) todo.reminded = true;
  message.warning("待办提醒 · " + due.map(todo => todo.title).join("、"), { duration: 0, closable: true });
}

onMounted(() => {
  remind();
  timer = setInterval(remind, 1000);
});
onUnmounted(() => clearInterval(timer));
</script>

<template><span hidden /></template>
