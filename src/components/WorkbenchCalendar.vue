<script setup lang="ts">
import { computed, ref, watch } from "vue";
const selected = defineModel<number>({ required: true });
const props = defineProps<{ today: string; todos: Map<string, number>; lessons: Map<number, number> }>();
function key(date: Date) {
  return [date.getFullYear(), String(date.getMonth()+1).padStart(2,"0"), String(date.getDate()).padStart(2,"0")].join("-");
}
const lunar = new Intl.DateTimeFormat("zh-CN-u-ca-chinese", { month: "long", day: "numeric" });
const lunarDays = "初一 初二 初三 初四 初五 初六 初七 初八 初九 初十 十一 十二 十三 十四 十五 十六 十七 十八 十九 二十 廿一 廿二 廿三 廿四 廿五 廿六 廿七 廿八 廿九 三十".split(" ");
function lunarLabel(date: Date) {
  const parts = lunar.formatToParts(date);
  const day = Number(parts.find(part => part.type === "day")?.value);
  return day === 1 ? parts.find(part => part.type === "month")?.value : lunarDays[day - 1];
}
function monthOf(timestamp: number) {
  const date = new Date(timestamp);
  return new Date(date.getFullYear(), date.getMonth(), 1, 12);
}
const month = ref(monthOf(selected.value));
watch(selected, value => { month.value = monthOf(value); });
const dates = computed(() => {
  const first = month.value;
  const offset = (first.getDay() + 6) % 7;
  return Array.from({ length: 42 }, (_, i) =>
    new Date(first.getFullYear(), first.getMonth(), i - offset + 1, 12)
  );
});
function move(delta: number) {
  month.value = new Date(month.value.getFullYear(), month.value.getMonth() + delta, 1, 12);
}
function goToday() {
  const time = new Date(props.today + "T12:00:00").getTime();
  selected.value = time;
  month.value = monthOf(time);
}
const selectedDay = computed(() => new Date(selected.value));
</script>

<template>
  <section class="month" aria-label="日历">
    <header>
      <div class="arrows">
        <button type="button" aria-label="上个月" @click="move(-1)">‹</button>
        <button type="button" aria-label="下个月" @click="move(1)">›</button>
      </div>
      <strong>{{ month.getFullYear() }}年{{ month.getMonth() + 1 }}月</strong>
      <button type="button" @click="goToday">今天</button>
    </header>
    <div class="month-grid">
      <span v-for="(day, i) in ['一','二','三','四','五','六','日']" :key="day" :class="{ weekend: i >= 5 }">{{ day }}</span>
      <button v-for="(date, i) in dates" :key="key(date)" type="button"
        :class="{ weekend: i % 7 >= 5, muted: date.getMonth() !== month.getMonth(), today: key(date) === today }"
        :aria-label="key(date)" :aria-pressed="key(date) === key(selectedDay)" @click="selected = date.getTime()">
        <strong>{{ date.getDate() }}</strong>
        <small>{{ lunarLabel(date) }}</small>
        <i v-if="todos.has(key(date))" class="todo-dot" title="有待办" />
      </button>
    </div>
    <footer>
      <strong>{{ key(selectedDay) }} · {{ lunarLabel(selectedDay) }}</strong>
      <span>{{ lessons.get(selectedDay.getDay() || 7) ?? 0 }} 节课 · {{ todos.get(key(selectedDay)) ?? 0 }} 项待办</span>
    </footer>
  </section>
</template>

<style scoped>
.month { container-type:inline-size; padding: .65rem; border-radius: 14px; color:var(--ty-text); background:linear-gradient(var(--ty-tint), var(--ty-surface) 36%); }
header { display:flex; justify-content:space-between; align-items:center; gap:4px; margin-bottom:.6em; }
header strong { font-size:clamp(.85rem,6cqi,1.5rem); white-space:nowrap; }
button { cursor:pointer; font:inherit; color:inherit; border:1px solid transparent; background:transparent; border-radius:8px; }
header button { background:var(--ty-surface); padding:.22em .42em; }
button:hover { background:var(--ty-tint); }
.arrows { display:flex; gap:2px; }
.month-grid { display:grid; grid-template-columns:repeat(7,minmax(0,1fr)); text-align:center; gap:3px; }
.month-grid > span { font-size:.8em; }
.month-grid button { aspect-ratio:1 / 1.03; display:grid; align-content:center; justify-items:center; position:relative; padding:0; min-width:0; line-height:1.16; }
.month-grid strong { font-size:clamp(.8rem,5.6cqi,1.4rem); }
.month-grid small { font-size:clamp(.55rem,3.5cqi,.85rem); white-space:nowrap; }
.weekend { color:var(--ty-weekend); }
.muted { opacity:.48; }
.today { background:var(--ty-tint); }
button[aria-pressed=true] { border-color:var(--ty-accent); box-shadow:inset 0 0 0 1px var(--ty-accent); }
.todo-dot { width:4px; height:4px; border-radius:50%; background:#ca7530; position:absolute; right:3px; top:3px; }
footer { display:grid; gap:3px; margin-top:.65em; padding:.6em; border-radius:8px; background:var(--ty-tint); font-size:.82em; }
</style>
