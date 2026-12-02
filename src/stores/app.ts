import { defineStore } from "pinia";
import { ref } from "vue";

/** 全局轻量状态:记住用户在成绩页最近选择的班级与项目 */
export const useAppStore = defineStore("app", () => {
  const selectedClassId = ref<number | null>(null);
  const selectedItemId = ref<number | null>(null);
  return { selectedClassId, selectedItemId };
});
