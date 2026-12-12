<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { NButton, NCard, NInput, NInputNumber, NSelect, NSpace, useDialog, useMessage } from "naive-ui";
import { api } from "../api";
import { generateMatches, parseTeamNames, type CompetitionFormat, type Match } from "../utils/tournament";

const key = "tiyu.tournament.v1";
const brief = ref("");
function fromBrief() {
  const text=brief.value.trim();
  const rule=[...formats].sort((a,b)=>b.label.length-a.label.length).find(item=>text.includes(item.label));
  const roster=text.match(/(?:参赛队伍|参赛学校|队伍|名单)\s*[:：]\s*([^。\n；;]+)/)?.[1] ??
    text.split(/[。\n；;]/).find(part=>parseTeamNames(part).length>=2);
  if (!roster) {message.warning("请用顿号列出队名，如甲校、乙校、丙校");return;}
  const cleaned=roster.replace(/^(请为|请给|为)/,"").replace(/(?:进行|采用|实行|打|，)?(?:单循环|双循环|单淘汰|交叉赛).*$/,"");
  const list=parseTeamNames(cleaned);
  if(list.length<2 || new Set(list).size!==list.length){message.warning("请检查参赛名单");return;}
  const duration=text.match(/每场\s*(\d+)\s*分钟/);
  const count=text.match(/(\d+)\s*(?:个|块|片)?场地/);
  if(duration) minutes.value=Math.max(1,Number(duration[1]));
  if(count) courts.value=Math.min(32,Math.max(1,Number(count[1])));
  const date=text.match(/(\d{4}-\d\d-\d\d)[ T](\d\d:\d\d)/);
  if(date) start.value=date[1]+"T"+date[2];
  teamText.value=list.join("、");
  format.value=text.includes("交叉") ? "cross" : text.includes("季军") ? "bronze" : rule?.value ?? "single";
  groups.value=1;
  generate();
}
const start = ref("");
const minutes = ref(30);
const courts = ref(1);
const name = ref("");
const teamText = ref("");
const format = ref<CompetitionFormat>("single");
const matches = ref<Match[]>([]);
const currentFormat = ref<CompetitionFormat>("single");
const groups = ref(1);
const isLeague = computed(() => format.value === "single" || format.value === "double");
const formats: { label: string; value: CompetitionFormat }[] = [
  {label:"单循环",value:"single"},{label:"双循环",value:"double"},
  {label:"单淘汰",value:"knockout"},{label:"单淘汰＋季军赛",value:"bronze"},
  {label:"两组循环＋交叉半决赛＋决赛",value:"cross"},{label:"自定义编排",value:"custom"},
];
try {
  const saved = JSON.parse(localStorage.getItem(key) ?? "null");
  if (saved && Array.isArray(saved.matches) && formats.some(option => option.value === saved.format)) {
    name.value = saved.name ?? "";
    teamText.value = saved.teamText ?? "";
    format.value = saved.format;
    currentFormat.value = saved.currentFormat ?? saved.format;
    matches.value = saved.matches;
    groups.value = Number.isInteger(saved.groups) && saved.groups >= 1 && saved.groups <= 8 ? saved.groups : 1;
  }
} catch { /* use blank planner */ }
watch([name, teamText, format, matches, currentFormat, groups], () => {
  localStorage.setItem(key, JSON.stringify({
    name:name.value,teamText:teamText.value,format:format.value,matches:matches.value,currentFormat:currentFormat.value,groups:groups.value,
  }));
}, {deep:true});
const teamNames = computed(() => parseTeamNames(teamText.value));
const duplicates = computed(() => [...new Set(teamNames.value.filter((team, index) => teamNames.value.indexOf(team) !== index))]);
const teamOptions = computed(() => [...new Set(teamNames.value)].map(team => ({label:team,value:team})));
const message = useMessage();
const dialog = useDialog();
const exporting = ref(false);
const generating = ref(false);

function addCustom() {
  matches.value.push({ id: Math.max(0, ...matches.value.map(match => match.id)) + 1, round:"", home:"", away:"", time:"", venue:"" });
}
function generate() {
  if (generating.value) return;
  if (!teamText.value.trim() && parseTeamNames(name.value).length >= 2) teamText.value=name.value;
  const selected = format.value;
  const teams = [...teamNames.value];
  if (selected !== "custom" && (teams.length < 2 || duplicates.value.length)) {
    message.warning(duplicates.value.length ? "请先修正重复队名" : "请输入至少两支队伍");
    return;
  }
  if (selected !== "custom" && teams.length > 64) { message.warning("自动编排最多支持 64 支队伍"); return; }
  async function apply() {
    generating.value = true;
    try {
      matches.value = selected === "custom" ? [] : await generateMatches(teams, selected, groups.value);
      if (selected !== "custom") {
        const clock = start.value ? new Date(start.value) : null;
        let slot=0;
        let used=0;
        let previous="";
        for (const row of matches.value) {
          const round=row.round.replace(/^第 \d+ 组 · /,"");
          if (used >= (courts.value || 1) || (previous && previous!==round)) {slot++;used=0;}
          previous=round;
          row.venue=String(++used)+" 号场";
          if(clock) {
            const time=new Date(clock.getTime()+slot*(minutes.value || 30)*60000);
            row.time=new Date(time.getTime()-time.getTimezoneOffset()*60000).toISOString().slice(0,16);
          }
        }
      }
      currentFormat.value = selected;
      if (selected === "custom") addCustom();
      else message.success(`已生成 ${matches.value.length} 场比赛`);
    } catch (error) { message.warning(error instanceof Error ? error.message : String(error)); }
    finally { generating.value = false; }
  }
  if (matches.value.length) {
    dialog.warning({ title:"重新编排", content:"将替换当前赛程和已填写的时间、场地。", positiveText:"重新编排", negativeText:"取消", onPositiveClick:apply });
  } else apply();
}

function deleteAll() {
  dialog.warning({
    title:"删除全部赛程", content:"将删除当前所有场次及其时间、场地。赛事名称和参赛队伍会保留，可重新生成赛程。",
    positiveText:"删除全部赛程", negativeText:"取消",
    onPositiveClick:() => { matches.value = []; message.success("已删除全部赛程"); },
  });
}

async function exportCsv() {
  if (!matches.value.length || exporting.value) return;
  if (matches.value.some(match => !match.home || !match.away || match.home === match.away)) {
    message.warning("请先为每场比赛填写两支不同队伍");
    return;
  }
  const rows = [["场次","轮次","队伍一","队伍二","时间","场地"], ...matches.value.map(match =>
    [String(match.id),match.round,match.home,match.away,match.time,match.venue])];
  const csv = rows.map(row => row.map(value => '"' + (/^[\s]*[=+@-]/.test(value) ? "'" : "") + value.replace(/"/g,'""') + '"').join(",")).join("\r\n");
  exporting.value = true;
  try {
    await api.saveTextFile(csv, (name.value.trim().replace(/[<>:"/\\|?*]/g,"-").slice(0,60) || "体育赛事") + "-赛程.csv");
    message.success("已导出赛程");
  } catch (error) {
    if (!String(error).includes("取消")) message.error(String(error));
  } finally { exporting.value = false; }
}
</script>

<template>
  <main class="tournament">
    <h2>体育赛事编排</h2>
    <n-card size="small">
      <n-space vertical style="margin-bottom:16px">
        <n-input v-model:value="brief" type="textarea" :rows="2" placeholder="例如：参赛队伍：甲校、乙校、丙校、丁校；双循环；2026-12-15 09:00；每场30分钟；2块场地" />
        <n-button :disabled="!brief.trim()" @click="fromBrief">按描述生成赛程</n-button>
      </n-space>
      <div class="tournament-inputs">
        <label>赛事名称<n-input v-model:value="name" placeholder="例如：校园排球联赛" /></label>
        <label>赛制<n-select v-model:value="format" :options="formats" /></label>
        <label class="teams-field">参赛队伍（支持顿号、逗号或换行）<n-input v-model:value="teamText" type="textarea" :input-props="{'aria-label':'参赛队伍'}" :autosize="{minRows:4,maxRows:8}" placeholder="例如：甲校、乙校、丙校、丁校" /></label>
      </div>
      <div v-if="teamNames.length" class="team-preview">
        <strong>识别到 {{ teamOptions.length }} 支队伍</strong>
        <span v-for="team in teamOptions" :key="team.value">{{ team.label }}</span>
      </div>
      <p v-if="duplicates.length" role="alert">重复队名：{{ duplicates.join("、") }}</p>
      <n-space v-if="isLeague" align="center" style="margin-bottom:12px">
        <label for="tournament-groups">循环赛分组数</label>
        <n-input-number id="tournament-groups" :value="groups" :min="1" :max="8" :step="1" @update:value="groups = $event ?? 1" />
      </n-space>
      <p v-if="format === 'knockout'" class="muted">录入顺序作为种子顺序。首轮轮空队伍自动晋级。</p>
      <p v-if="format === 'custom'" class="muted">逐场选择对阵队伍，并填写轮次、时间、场地。</p>
      <n-space align="center" style="margin-bottom:14px">
        <label>开赛时间 <input type="datetime-local" v-model="start" /></label>
        <label>每场含间歇（分钟）<n-input-number v-model:value="minutes" :min="1" :precision="0" /></label>
        <label>并行场地数<n-input-number v-model:value="courts" :min="1" :max="32" :precision="0" /></label>
      </n-space>
      <n-button type="primary" :loading="generating" @click="generate">{{ format === 'custom' ? '开始自定义' : '生成赛程' }}</n-button>
    </n-card>
    <n-card v-if="matches.length" size="small" class="match-card">
      <template #header>{{ formats.find(option => option.value === currentFormat)?.label }}赛程 · {{ matches.length }} 场</template>
      <template #header-extra>
        <n-space>
          <n-button v-if="currentFormat === 'custom'" size="small" @click="addCustom">新增场次</n-button>
          <n-button size="small" type="error" secondary :disabled="generating || exporting" @click="deleteAll">删除全部赛程</n-button>
          <n-button size="small" :loading="exporting" @click="exportCsv">导出 CSV</n-button>
        </n-space>
      </template>
      <div class="match-scroll">
        <table>
          <thead><tr><th>场次</th><th>轮次</th><th>队伍一</th><th>队伍二</th><th>时间</th><th>场地</th><th v-if="currentFormat === 'custom'">操作</th></tr></thead>
          <tbody>
            <tr v-for="match in matches" :key="match.id">
              <td>{{ match.id }}</td>
              <td><n-input v-if="currentFormat === 'custom'" v-model:value="match.round" size="small" placeholder="轮次" /><template v-else>{{ match.round }}</template></td>
              <td><n-select v-if="currentFormat === 'custom'" v-model:value="match.home" :options="teamOptions" size="small" placeholder="选择队伍" /><template v-else>{{ match.home }}</template></td>
              <td><n-select v-if="currentFormat === 'custom'" v-model:value="match.away" :options="teamOptions" size="small" placeholder="选择队伍" /><template v-else>{{ match.away }}</template></td>
              <td><input v-model="match.time" type="datetime-local" :aria-label="'第'+match.id+'场时间'" /></td>
              <td><n-input v-model:value="match.venue" size="small" placeholder="例如：1 号场" /></td>
              <td v-if="currentFormat === 'custom'"><n-button size="small" text @click="matches = matches.filter(row => row.id !== match.id)">删除</n-button></td>
            </tr>
          </tbody>
        </table>
      </div>
    </n-card>
  </main>
</template>

<style scoped>
.tournament { max-width:1120px; margin:0 auto; }
.tournament h2 { margin-top:0; }
.tournament-inputs { display:grid; grid-template-columns:2fr 1fr; gap:12px; margin-bottom:12px; }
.tournament-inputs label { display:grid; gap:5px; }
.teams-field { grid-column:1/-1; }
.team-preview { display:flex; flex-wrap:wrap; gap:6px; align-items:center; margin:8px 0 12px; }
.team-preview span { background:var(--ty-tint); padding:3px 7px; border-radius:5px; }
.muted { opacity:.75; }
.match-card { margin-top:14px; }
.match-scroll { overflow:auto; max-height:56vh; }
table { width:100%; min-width:680px; border-collapse:collapse; text-align:left; }
th,td { padding:7px; border-bottom:1px solid var(--ty-border); }
thead { position:sticky; top:0; background:var(--ty-surface); z-index:1; }
td input { font:inherit; color:var(--ty-text); background:var(--ty-surface); border:1px solid var(--ty-border); padding:4px; border-radius:4px; }
</style>
