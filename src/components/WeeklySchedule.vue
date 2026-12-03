<script setup lang="ts">
import { computed } from "vue";
import { NEmpty } from "naive-ui";
import type { ScheduleBlank, ScheduleCellPayload } from "../types";
const props = defineProps<{ lessons: ScheduleCellPayload[]; blanks: ScheduleBlank[] }>();
const populated = computed(() => props.lessons.filter(cell => cell.subject.trim()));
const keyOf = (day: number, period: number) => `${day}-${period}`;
const cells = computed(() => Object.fromEntries(populated.value.map(cell => [keyOf(cell.day_of_week, cell.period), cell])));
const visibleDays = computed(() => ["周一","周二","周三","周四","周五","周六","周日"]
  .map((label, index) => ({ label, v: index + 1 }))
  .filter(day => day.v <= 5 || populated.value.some(cell => cell.day_of_week === day.v)));
const displayPeriods = computed(() => Math.max(1, ...populated.value.map(cell => cell.period), ...props.blanks.map(blank => blank.after)));
function blanksAfter(period: number) {
  const rows = new Map<string, ScheduleBlank>();
  for (const blank of props.blanks.filter(item => item.after === period)) {
    const label = blank.text.split(/[（(]/)[0].replace(/\s/g, "");
    const key = (blank.cells ? "activity:" : "break:") + (label || rows.size);
    const old = rows.get(key);
    if (!old || blank.text.length >= old.text.length) rows.set(key, blank);
  }
  return [...rows.values()];
}
const activity = (row: ScheduleBlank, day: number) => row.cells?.find(cell => cell.day_of_week === day);
</script>
<template>
      <n-empty v-if="!populated.length" description="导入课表文件后，这里会显示每周的课程与安排。" style="padding:32px 0" />
      <div v-else class="week-scroll">
        <table class="week">
          <thead><tr><th scope="col">节次</th><th v-for="d in visibleDays" :key="d.v" scope="col">{{ d.label }}</th></tr></thead>
          <tbody>
            <template v-for="period in [0, ...Array.from({length:displayPeriods}, (_, i) => i + 1)]" :key="period">
              <tr v-if="period > 0">
                <th scope="row">第{{ period }}节</th>
                <td v-for="d in visibleDays" :key="d.v">
                  <div v-if="cells[keyOf(d.v, period)]?.subject.trim()" class="lesson">
                    <strong>{{ cells[keyOf(d.v, period)].subject }}</strong>
                    <span>{{ cells[keyOf(d.v, period)].class_name }}</span>
                    <span>{{ [cells[keyOf(d.v, period)].location, cells[keyOf(d.v, period)].note].filter(Boolean).join(" · ") }}</span>
                  </div>
                  <span v-else class="empty-slot">—</span>
                </td>
              </tr>
              <tr v-for="(item, i) in blanksAfter(period)" :key="'break-' + i" class="week-break">
                <template v-if="item.cells">
                  <th scope="row">{{ item.text }}</th>
                  <td v-for="day in visibleDays" :key="day.v">
                    <div v-if="activity(item, day.v)" class="lesson">
                      <strong>{{ activity(item, day.v)?.subject }}</strong>
                      <span>{{ activity(item, day.v)?.class_name }}</span>
                      <span>{{ activity(item, day.v)?.note }}</span>
                    </div>
                    <span v-else class="empty-slot">—</span>
                  </td>
                </template>
                <template v-else>
                  <th scope="row">间隔</th><td :colspan="visibleDays.length">{{ item.text }}</td>
                </template>
              </tr>
            </template>
          </tbody>
        </table>
      </div>
</template>
<style scoped>
.week-scroll { container-type:inline-size; }
.week { width:100%; border-collapse:collapse; table-layout:fixed; font-size:clamp(9px, 2.1cqi, 17px); }
.week th, .week td { border:1px solid var(--ty-border); padding:clamp(2px, .9cqi, 10px); }
.week thead th { background:var(--ty-accent); color:white; }
.week thead th:first-child { width:10%; }
.week tbody th { background:var(--ty-surface); color:var(--ty-text); }
.week td { vertical-align:top; }
.lesson { background:var(--ty-tint); color:var(--ty-text); min-height:clamp(42px, 11cqi, 110px); border-radius:6px; padding:clamp(2px, 1cqi, 12px); display:grid; grid-template-rows:minmax(1em,auto) minmax(1em,auto) minmax(1em,auto); align-content:space-between; gap:2px; overflow-wrap:anywhere; }
.lesson span { font-size:.84em; }
.empty-slot { display:block; color:#6d8075; text-align:center; padding:8px; }
.week-break td, .week-break th { background:var(--ty-tint); color:var(--ty-text); }
</style>
