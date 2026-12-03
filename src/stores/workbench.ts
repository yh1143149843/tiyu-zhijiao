import { ref, watch } from "vue";

export interface Todo {
  id: string;
  title: string;
  date: string;
  time: string;
  done: boolean;
  reminded: boolean;
}

const storageKey = "tiyu-workbench-todos";
function loadTodos(): Todo[] {
  try {
    const data = JSON.parse(localStorage.getItem(storageKey) ?? "[]");
    return Array.isArray(data) ? data : [];
  } catch {
    return [];
  }
}

export const todos = ref<Todo[]>(loadTodos());
watch(todos, value => localStorage.setItem(storageKey, JSON.stringify(value)), { deep: true, flush: "sync" });

export function beijingDate(now: Date) {
  return now.toLocaleDateString("sv-SE", { timeZone: "Asia/Shanghai" });
}
