<script setup lang="ts">
import { computed } from "vue";
import type { ScheduleBlank, ScheduleCellPayload } from "../types";
const props = defineProps<{ lessons: ScheduleCellPayload[]; blanks: ScheduleBlank[]; editing?: boolean; periods?: number; cellStyle?: (day: number, period: number, row?: ScheduleBlank) => { backgroundColor?: string; color?: string } }>();
const emit = defineEmits<{ edit: [day: number, period: number, row?: ScheduleBlank] }>();
const populated = computed(() => props.lessons.filter(cell => cell.subject.trim()));
const keyOf = (day: number, period: number) => `${day}-${period}`;
const cells = computed(() => Object.fromEntries(populated.value.map(cell => [keyOf(cell.day_of_week, cell.period), cell])));
const visibleDays = computed(() => ["周一","周二","周三","周四","周五","周六","周日"]
  .map((label, index) => ({ label, v: index + 1 }))
  .filter(day => props.editing || day.v <= 5 || populated.value.some(cell => cell.day_of_week === day.v)));
const times=computed(()=>props.blanks.find(b=>b.periodTimes)?.periodTimes);
const displayPeriods = computed(() => Math.max(props.editing ? props.periods ?? 8 : times.value ? Math.max(...Object.keys(times.value).map(Number)) : 8, ...populated.value.map(cell => cell.period), ...props.blanks.map(blank => blank.after)));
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
const noonAfter = computed(() => props.blanks.find(row =>
  /中午|午间|午训|午休|午餐/.test(row.text) && row.cells)?.after
  ?? props.blanks.find(row => /午餐|午休/.test(row.text))?.after ?? 4);
const showMorning = computed(() => !props.blanks.some(row => row.after === 0 && /上午|晨间|早晨/.test(row.text)));
const showNoon = computed(() => !props.blanks.some(row => row.cells && /中午|午间/.test(row.text)));
const activity = (row: ScheduleBlank, day: number) => row.cells?.find(cell => cell.day_of_week === day);
</script>
<template>
      <div class="week-scroll">
        <table class="week">
          <thead><tr><th scope="col">节次</th><th v-for="d in visibleDays" :key="d.v" scope="col">{{ d.label }}</th></tr></thead>
          <tbody>
            <tr v-if="showMorning && !times" class="time-block"><th scope="row">上午</th><td :colspan="visibleDays.length">—</td></tr>
            <template v-for="period in [0, ...Array.from({length:displayPeriods}, (_, i) => i + 1)]" :key="period">
              <tr v-if="period > 0">
                <th scope="row">第{{ period }}节<small v-if="times?.[period]" style="display:block;font-size:.8em">{{times[period]}}</small></th>
                <td v-for="d in visibleDays" :key="d.v" :style="cellStyle?.(d.v, period)">
                  <slot name="cell" :day="d.v" :period="period">
                  <button type="button" class="edit-hit" :aria-label="`${d.label}第${period}节`" @click="emit('edit', d.v, period)" />
                  <div v-if="cells[keyOf(d.v, period)]?.subject.trim()" class="lesson">
                    <strong>{{ cells[keyOf(d.v, period)].subject }}</strong>
                    <span>{{ cells[keyOf(d.v, period)].class_name }}</span>
                    <span>{{ [cells[keyOf(d.v, period)].location, cells[keyOf(d.v, period)].note].filter(Boolean).join(" · ") }}</span>
                  </div>
                  <span v-else class="empty-slot">—</span>
                  </slot>
                </td>
              </tr>
              <tr v-for="(item, i) in blanksAfter(period)" :key="'break-' + i" class="week-break">
                <template v-if="item.cells">
                  <th scope="row">{{ item.after === 0 && /晨间|早晨/.test(item.text) ? "上午" : /午间/.test(item.text) ? "中午" : item.text }}</th>
                  <td v-for="day in visibleDays" :key="day.v" :style="cellStyle?.(day.v, period, item)">
                    <slot name="cell" :day="day.v" :period="period" :row="item">
                    <button type="button" class="edit-hit" :aria-label="`${day.label}${item.text}`" @click="emit('edit', day.v, period, item)" />
                    <div v-if="activity(item, day.v)" class="lesson">
                      <strong>{{ activity(item, day.v)?.subject }}</strong>
                      <span>{{ activity(item, day.v)?.class_name }}</span>
                      <span>{{ activity(item, day.v)?.note }}</span>
                    </div>
                    <span v-else class="empty-slot">—</span>
                  </slot>
                  </td>
                </template>
                <template v-else>
                  <th scope="row">—</th><td :colspan="visibleDays.length" :style="cellStyle?.(0, period, item)">
                    <slot name="cell" :day="0" :period="period" :row="item">
                    <button type="button" class="edit-hit" :aria-label="`编辑第${period}节后备注`" @click="emit('edit', 0, period, item)" />
                    {{ item.text.trim() || "—" }}
                    </slot>
                  </td>
                </template>
              </tr>
              <tr v-if="!times && period === noonAfter && showNoon" class="time-block"><th scope="row">中午</th><td :colspan="visibleDays.length">—</td></tr>
              <tr v-if="!times && period === noonAfter" class="time-block"><th scope="row">下午</th><td :colspan="visibleDays.length">—</td></tr>
            </template>
          </tbody>
        </table>
      </div>
</template>
<style scoped>
.week-scroll { width:100%; min-width:0; container-type:inline-size; }
.week { width:100%; border-collapse:collapse; table-layout:fixed; font-size:clamp(9px, min(1.9cqi, 1.45vh), 15px); }
.week th, .time-block td { background:var(--ty-tint); text-align:center; }
.week td { overflow-wrap:anywhere; border:1px solid var(--ty-border); padding:clamp(2px, .24vh, 3px); }
.week thead tr > th { background:#28644f; color:#fff; }
.week thead th:first-child { width:clamp(38px,8%,86px); }
.week tbody tr > th { background:#e1f0e7; color:#1d4737; }
.time-block td { background:var(--ty-tint); text-align:center; }
.week td { vertical-align:top; position:relative; }
.edit-hit { position:absolute; inset:0; width:100%; border:0; background:transparent; cursor:pointer; }
.edit-hit:hover,.edit-hit:focus-visible { outline:2px solid var(--ty-accent); outline-offset:-2px; }
.lesson { background:var(--ty-tint); color:var(--ty-text); min-height:clamp(42px, 11cqi, 110px); border-radius:6px; padding:clamp(2px, 1cqi, 12px); display:grid; grid-template-rows:minmax(1em,auto) minmax(1em,auto) minmax(1em,auto); align-content:space-between; gap:2px; overflow-wrap:anywhere; }
.lesson span { font-size:.84em; }
.empty-slot { display:block; color:#6d8075; text-align:center; padding:8px; }
.week-break td { background:var(--ty-tint); color:var(--ty-text); }
</style>
