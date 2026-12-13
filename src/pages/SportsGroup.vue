<script setup lang="ts">
import {computed,ref,watch,onMounted} from "vue";
import {NButton,NSpace,NCard,NSelect,NInput,useMessage,useDialog} from "naive-ui";
import {api} from "../api";
const props=defineProps<{team:boolean}>();
const title=props.team?"训练队":"扬长课";
const key=props.team?"sports.squads.v1":"sports.electives.v1";
type Member={id:string;name:string;className:string;role:string};
type RecordRow={state:string;result:string;note:string};
type Lesson={date:string;time:string;topic:string;goal:string;activity:string;safety:string;review:string;rows:Record<string,RecordRow>};
type Group={id:string;name:string;coach:string;place:string;term:string;goal:string;members:Member[];lessons:Lesson[]};
const message=useMessage();
const dialog=useDialog();
const groups=ref<Group[]>([]);
const groupId=ref("");
const index=ref(0);
const group=computed(()=>groups.value.find(g=>g.id===groupId.value));
const lesson=computed(()=>group.value?.lessons[index.value]);
const tab=ref("项目档案");
const tabs=["项目档案",props.team?"队员与分工":"选课名单",props.team?"训练计划":"课次安排","考勤与评价","阶段汇总"];
const classes=ref<{label:string;value:number}[]>([]);
const classId=ref<number|null>(null);
const selected=ref<number[]>([]);
const students=ref<{label:string;value:number;name:string}[]>([]);
const manual=ref("");
const newName=ref("");
const savingError=ref("");
try{
  groups.value=JSON.parse(localStorage.getItem(key) || "[]");
  groupId.value=groups.value[0]?.id || "";
}catch{savingError.value="原有档案读取失败，请先备份本机数据。"}
watch(groups,()=>{
  if(savingError.value)return;
  try{localStorage.setItem(key,JSON.stringify(groups.value))}
  catch{savingError.value="本机存储空间不足，请立即导出当前记录。"}
},{deep:true,flush:"post"});
onMounted(async()=>{
  try{classes.value=(await api.listClasses()).map(c=>({label:c.name,value:c.id}))}
  catch{message.warning("未能读取班级，可手动添加成员")}
});
watch(classId,async id=>{
  selected.value=[];students.value=[];
  if(id===null)return;
  try{
    const list=await api.listStudents(id);
    if(classId.value===id)students.value=list.map(s=>({label:s.name+" · "+s.id,name:s.name,value:s.id}));
  }catch{message.error("读取学生失败")}
});
function choose(id:string){
  groupId.value=id;index.value=0;tab.value=tabs[0];manual.value="";selected.value=[];
}
function create(){
  const name=newName.value.trim();
  if(!name)return;
  const id=crypto.randomUUID();
  groups.value.unshift({id,name,coach:"",place:"",term:"",goal:"",members:[],lessons:[]});
  choose(id);newName.value="";
}
function addMembers(){
  const g=group.value;
  if(!g)return;
  const cls=classes.value.find(c=>c.value===classId.value)?.label || "";
  const picked=students.value.filter(s=>selected.value.includes(s.value)).map(s=>({id:"s"+s.value,name:s.name,className:cls,role:""}));
  const extra=manual.value.split(/[、，,；;\n]+/).map(s=>s.trim()).filter(Boolean).map(name=>({id:crypto.randomUUID(),name,className:"",role:""}));
  for(const member of [...picked,...extra])if(!g.members.some(m=>m.id===member.id))g.members.push(member);
  selected.value=[];manual.value="";
}
function addLesson(){
  const g=group.value;
  if(!g)return;
  const date=new Intl.DateTimeFormat("sv-SE",{timeZone:"Asia/Shanghai"}).format(new Date());
  g.lessons.push({date,time:"16:00",topic:"",goal:"",activity:props.team?"热身 10 分钟：动态拉伸与专项移动\n专项 25 分钟：分组练习与纠错\n对抗 20 分钟：情境比赛\n放松 5 分钟：恢复与反馈":"准备 5 分钟：热身游戏\n学习 10 分钟：动作示范与模仿\n练习 15 分钟：分层轮换\n展示 5 分钟：小组挑战\n整理 5 分钟：放松与互评",safety:"检查场地器材、身体状态及安全间距",review:"",rows:{}});
  index.value=g.lessons.length-1;tab.value=tabs[2];
}
function row(l:Lesson,id:string){
  return l.rows[id]??={state:"未点名",result:"",note:""};
}
const states=["未点名","出勤","迟到","请假","缺勤","见习"];
function count(id:string,state:string){
  return group.value?.lessons.filter(l=>l.rows[id]?.state===state).length || 0;
}
function remove(action:()=>void){
  dialog.warning({title:"确认移除",content:"对应记录也将被删除，是否继续？",positiveText:"移除",negativeText:"取消",onPositiveClick:action});
}
async function download(){
  const g=group.value;
  if(!g)return;
  const data=[["项目","学期","负责人","地点","项目目标","日期","时间","主题","目标","活动安排","安全","复盘","姓名","班级","分组或位置","考勤","表现","反馈"]];
  for(const l of g.lessons.length?g.lessons:[null]){
    for(const m of g.members.length?g.members:[null]){
      const r=m&&l?l.rows[m.id]:null;
      data.push([g.name,g.term,g.coach,g.place,g.goal,l?.date||"",l?.time||"",l?.topic||"",l?.goal||"",l?.activity||"",l?.safety||"",l?.review||"",m?.name||"",m?.className||"",m?.role||"",r?.state||"未点名",r?.result||"",r?.note||""]);
    }
  }
  const csv=data.map(line=>line.map(v=>'"'+(/^\s*[=+@-]/.test(v)?"'":"")+v.replace(/"/g,'""')+'"').join(",")).join("\r\n");
  try{await api.saveTextFile(csv,title+"记录.csv");message.success("导出成功")}catch(e){message.error(String(e))}
}
</script>
<template>
<main>
<header><h2>{{title}}</h2><n-button v-if="group" @click="download">导出完整记录 CSV</n-button></header>
<p v-if="savingError" role="alert">{{savingError}}</p>
<n-space align="center">
<n-select v-if="groups.length" :value="groupId" :options="groups.map(g=>({label:g.name,value:g.id}))" style="width:230px" @update:value="choose"/>
<n-input v-model:value="newName" :placeholder="team?'例如：校篮球队 U12':'例如：四年级排球提高班'" @keyup.enter="create"/>
<n-button type="primary" :disabled="!newName.trim() || !!savingError" @click="create">新建{{title}}</n-button>
</n-space>
<section v-if="!group" class="intro"><h2>{{team?'从组建队伍到赛前备战':'从选课报名到成果展示'}}</h2><p>{{team?'建立队员档案，安排专项训练，追踪出勤与测试成绩。':'新建课程，从班级选择学生，逐课记录练习和学习表现。'}}</p></section>
<template v-else>
<section class="intro"><div><h2>{{group.name}}</h2>{{group.term}}　{{group.coach}}　{{group.place}}</div><strong>{{group.members.length}} 人</strong><strong>{{group.lessons.length}} 课次</strong></section>
<nav><button v-for="t in tabs" :key="t" :class="{active:t===tab}" @click="tab=t">{{t}}</button></nav>
<n-card size="small">
<div v-if="tab===tabs[0]" class="grid">
<label>项目名称<input v-model="group.name"/></label><label>学期 / 周期<input v-model="group.term" placeholder="2026 年秋季"/></label>
<label>{{team?'主教练':'授课教师'}}<input v-model="group.coach"/></label><label>场地<input v-model="group.place" placeholder="校体育馆 1 号场"/></label>
<label class="wide">{{team?'备赛目标与阶段安排':'课程目标与结课要求'}}<textarea v-model="group.goal" :placeholder="team?'填写目标赛事、阶段任务及达标指标':'填写技能目标、分层要求和成果展示形式'"/></label>
<n-space><n-button type="primary" @click="tab=tabs[1]">管理名单</n-button><n-button text type="error" @click="remove(()=>{groups=groups.filter(g=>g.id!==groupId);choose(groups[0]?.id||'')})">删除项目</n-button></n-space>
</div>
<template v-else-if="tab===tabs[1]">
<div class="grid"><n-select v-model:value="classId" :options="classes" placeholder="从我的班级选择"/><n-select v-model:value="selected" multiple filterable :options="students" placeholder="选择学生，可多选"/></div>
<n-space style="margin:12px 0"><n-input v-model:value="manual" placeholder="手动输入姓名，用顿号分隔"/><n-button @click="selected=students.map(s=>s.value)">全选本班</n-button><n-button type="primary" :disabled="!manual.trim()&&!selected.length" @click="addMembers">加入名单</n-button></n-space>
<table><thead><tr><th>姓名</th><th>班级</th><th>{{team?'位置 / 队内职责':'分组 / 技能基础'}}</th><th>操作</th></tr></thead><tbody>
<tr v-for="m in group.members" :key="m.id"><td>{{m.name}}</td><td><input v-model="m.className"/></td><td><input v-model="m.role"/></td><td><n-button text @click="remove(()=>{if(group){group.members=group.members.filter(v=>v.id!==m.id);for(const l of group.lessons)delete l.rows[m.id]}})">移除</n-button></td></tr></tbody></table>
</template>
<template v-else-if="tab===tabs[2]||tab===tabs[3]">
<n-space><n-select v-if="lesson" v-model:value="index" style="width:300px" :options="group.lessons.map((l,i)=>({value:i,label:(i+1)+' · '+l.date+' '+l.topic}))"/><n-button type="primary" @click="addLesson">新增课次</n-button>
<n-button v-if="lesson" @click="remove(()=>{group?.lessons.splice(index,1);index=0})">删除本次</n-button></n-space>
<template v-if="lesson">
<div v-if="tab===tabs[2]" class="grid">
<label>日期<input type="date" v-model="lesson.date"/></label><label>开始时间<input type="time" v-model="lesson.time"/></label>
<label>主题<input v-model="lesson.topic"/></label><label>{{team?'训练负荷与目标':'本课达标要求'}}<input v-model="lesson.goal"/></label>
<label class="wide">教学与练习安排<textarea rows="5" v-model="lesson.activity"/></label>
<label>安全提醒<textarea v-model="lesson.safety"/></label><label>复盘与下一步<textarea v-model="lesson.review"/></label>
<n-button @click="tab=tabs[3]">开始点名</n-button></div>
<template v-else>
<p v-if="!group.members.length">请先到「{{tabs[1]}}」添加成员。</p>
<n-button v-else style="margin:12px 0" @click="group.members.forEach(m=>{if(lesson && row(lesson,m.id).state==='未点名')row(lesson,m.id).state='出勤'})">未点名者全部记为出勤</n-button>
<table><thead><tr><th>姓名</th><th>考勤</th><th>{{team?'测试成绩 / 单位':'技能表现'}}</th><th>个别反馈</th></tr></thead><tbody><tr v-for="m in group.members" :key="m.id"><td>{{m.name}} {{m.className}}</td><td><select v-model="row(lesson,m.id).state"><option v-for="state in states" :key="state">{{state}}</option></select></td><td><input v-model="row(lesson,m.id).result"/></td><td><input v-model="row(lesson,m.id).note"/></td></tr></tbody></table>
</template></template>
</template>
<template v-else><table><thead><tr><th>姓名</th><th v-for="state in states.slice(1)" :key="state">{{state}}</th><th>最近表现（录入顺序）</th></tr></thead><tbody>
<tr v-for="m in group.members" :key="m.id"><td>{{m.name}}</td><td v-for="state in states.slice(1)" :key="state">{{count(m.id,state)}}</td><td>{{group.lessons.map(l=>l.rows[m.id]?.result).filter(Boolean).slice(-3).join(' → ')||'—'}}</td></tr></tbody></table></template>
</n-card><p>本机自动保存 · 可导出名单、课次安排、考勤和评价。</p>
</template></main>
</template>
<style scoped>
main{max-width:1180px;margin:auto}header,.intro,nav{display:flex;align-items:center;gap:18px;flex-wrap:wrap}header{justify-content:space-between}h2{margin:0 0 12px}.intro{margin:20px 0;padding:24px;border-radius:16px;background:linear-gradient(120deg,#164e43,#327c68);color:white}.intro div{flex:1}.intro strong{font-size:22px;padding:0 18px;border-left:1px solid #ffffff50}nav{gap:5px;margin-bottom:12px}button,input,textarea,select{font:inherit;color:inherit;background:transparent;border:1px solid var(--ty-border);border-radius:8px;padding:9px;box-sizing:border-box}nav button{cursor:pointer;border:none;padding:10px 17px}.active{background:var(--ty-tint);font-weight:700}.grid{display:grid;grid-template-columns:1fr 1fr;gap:16px;margin:16px 0}label{display:grid;gap:6px}.wide{grid-column:1/-1}input,select,textarea{min-width:0;width:100%;background:var(--ty-surface)}table{width:100%;border-collapse:collapse}th,td{text-align:left;padding:10px;border-bottom:1px solid var(--ty-border)}th{background:var(--ty-tint)}p{opacity:.8}[role=alert]{color:#c33}
</style>