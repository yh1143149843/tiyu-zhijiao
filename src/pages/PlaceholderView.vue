<script setup lang="ts">
import { NEmpty } from "naive-ui";

defineProps<{ title: string; desc: string }>();
</script>

<template>
  <div>
    <h2 style="margin-top: 0">{{ title }}</h2>
    <n-empty description="该模块规划中,将在后续版本开放">
      <template #extra>
        <span style="color: #5f6670; font-size: 13px">{{ desc }}</span>
      </template>
    </n-empty>
  </div>
</template>
