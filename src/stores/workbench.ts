import { ref, watch } from "vue";

export interface Todo {
  id: string;
  title: string;
  date: string;
  time: string;
  done: boolean;
  reminded: boolean;
  /** 提前提醒分钟数:0=准时提醒;-1=不提醒;5/15/30/60/1440=提前相应时间 */
  remindBefore: number;
}

const storageKey = "tiyu-workbench-todos";
function loadTodos(): Todo[] {
  try {
    const data = JSON.parse(localStorage.getItem(storageKey) ?? "[]");
    return Array.isArray(data)
      ? data.map((item: Partial<Todo>) => ({
          ...item,
          remindBefore: typeof item.remindBefore === "number" ? item.remindBefore : 0,
        }) as Todo)
      : [];
  } catch {
    return [];
  }
}

export const todos = ref<Todo[]>(loadTodos());
watch(todos, value => localStorage.setItem(storageKey, JSON.stringify(value)), { deep: true, flush: "sync" });

export function beijingDate(now: Date) {
  return now.toLocaleDateString("sv-SE", { timeZone: "Asia/Shanghai" });
}
