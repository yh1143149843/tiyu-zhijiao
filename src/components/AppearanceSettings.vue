<script setup lang="ts">
import { NCard, NForm, NFormItem, NSelect } from "naive-ui";
import { accents, appearance } from "../stores/appearance";
</script>

<template>
  <n-card size="small" style="max-width:580px">
    <n-form label-placement="top">
      <n-form-item label="颜色模式">
        <n-select v-model:value="appearance.mode" :options="[{label:'跟随系统',value:'system'},{label:'浅色',value:'light'},{label:'深色',value:'dark'}]" />
      </n-form-item>
      <n-form-item label="视觉风格">
        <n-select v-model:value="appearance.style" :options="[{label:'舒展圆角',value:'soft'},{label:'紧凑简约',value:'compact'}]" />
      </n-form-item>
      <n-form-item label="字体大小">
        <n-select v-model:value="appearance.fontSize" :options="[{label:'小',value:13},{label:'标准',value:14},{label:'大',value:16},{label:'特大',value:18}]" />
      </n-form-item>
      <n-form-item label="字体颜色">
        <n-select v-model:value="appearance.fontColor" :options="[{label:'默认',value:'default'},{label:'高对比',value:'high'},{label:'主题色',value:'accent'}]" />
      </n-form-item>
      <n-form-item label="主题色">
        <n-select v-model:value="appearance.accent" :options="Object.entries(accents).map(([value, theme]) => ({ value, label: theme.label }))" />
      </n-form-item>
    </n-form>
  </n-card>
</template>
