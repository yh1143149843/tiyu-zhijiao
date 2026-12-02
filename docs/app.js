import { connectCloud } from "./cloud.js";
const KEY = "tiyu-zhijiao-mobile-data-v1";
const days = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
const items = { "跳绳": "次", "50米跑": "秒", "坐位体前屈": "厘米", "立定跳远": "厘米", "肺活量": "毫升", "仰卧起坐": "次" };
const empty = () => ({ version: 1, slots: [], classes: [], students: [], scores: [] });
const $ = id => document.getElementById(id);
const slotForm = $("slot-form"), classForm = $("class-form"), studentForm = $("student-form"), scoreForm = $("score-form");
const field = (form, name) => form.elements.namedItem(name);
let state = empty();
let day = ((new Date().getDay() + 6) % 7) + 1;
let classId = "";
let editingSlot = null;
let noticeTimer;
let offlineReady = false;
let installPrompt;

function valid(data) {
  const string = (value, max) => typeof value === "string" && value.trim().length > 0 && value.length <= max;
  const integer = (value, min, max) => Number.isInteger(value) && value >= min && value <= max;
  const unique = (rows, key) => new Set(rows.map(key)).size === rows.length;
  if (!data || data.version !== 1 || !["slots", "classes", "students", "scores"].every(key => Array.isArray(data[key]) && data[key].length <= 20000)) return false;
  if (!data.classes.every(row => row && string(row.id, 80) && string(row.name, 45)) || !unique(data.classes, row => row.id)) return false;
  const classIds = new Set(data.classes.map(row => row.id));
  if (!data.students.every(row => row && string(row.id, 80) && classIds.has(row.classId) && string(row.name, 45) && string(row.number, 30))
      || !unique(data.students, row => row.id) || !unique(data.students, row => JSON.stringify([row.classId, row.number]))) return false;
  const studentIds = new Set(data.students.map(row => row.id));
  return data.slots.every(row => row && integer(row.day, 1, 7) && integer(row.period, 1, 20) && string(row.subject, 50) && typeof row.detail === "string" && row.detail.length <= 90)
    && unique(data.slots, row => row.day + ":" + row.period)
    && data.scores.every(row => row && studentIds.has(row.studentId) && Object.hasOwn(items, row.item) && typeof row.date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(row.date)
      && Number.isFinite(row.value) && row.value >= 0 && integer(row.round, 1, 99))
    && unique(data.scores, row => JSON.stringify([row.studentId, row.item, row.date, row.round]));
}
function notify(message) {
  $("notice").textContent = message;
  clearTimeout(noticeTimer);
  noticeTimer = setTimeout(() => { $("notice").textContent = ""; }, 4500);
}
function save(next, message) {
  if (!valid(next)) { notify("记录内容无效或已达到本机条数上限。"); return false; }
  try { localStorage.setItem(KEY, JSON.stringify(next)); }
  catch { notify("本机保存失败，请检查浏览器存储空间。"); return false; }
  state = next;
  draw();
  notify(message);
  return true;
}
function node(tag, text = "", className = "") {
  const element = document.createElement(tag);
  element.textContent = text;
  if (className) element.className = className;
  return element;
}
function button(text, handler) {
  const element = node("button", text, "soft");
  element.type = "button";
  element.onclick = handler;
  return element;
}
function options(select, rows, selected = "") {
  select.replaceChildren(...rows.map(([value, title]) => new Option(title, value)));
  if (rows.some(([value]) => value === selected)) select.value = selected;
}
function entry(title, detail, left, right) {
  const result = node("article", "", "record");
  if (left) result.append(node("span", left, "marker"));
  const content = node("div", "", "details");
  content.append(node("strong", title));
  if (detail) content.append(node("p", detail));
  result.append(content);
  if (right) result.append(right);
  return result;
}
function list(id, records, placeholder) {
  $(id).replaceChildren(...(records.length ? records : [node("p", placeholder, "empty")]));
}
function openForm(form) {
  form.hidden = false;
  form.scrollIntoView({ block: "nearest" });
}
function editSlot(slot) {
  editingSlot = slot ?? null;
  slotForm.reset();
  field(slotForm, "day").value = slot?.day ?? day;
  field(slotForm, "period").value = slot?.period ?? "";
  field(slotForm, "subject").value = slot?.subject ?? "";
  field(slotForm, "detail").value = slot?.detail ?? "";
  openForm(slotForm);
}
function editStudent(student) {
  studentForm.reset();
  field(studentForm, "id").value = student?.id ?? "";
  field(studentForm, "number").value = student?.number ?? "";
  field(studentForm, "name").value = student?.name ?? "";
  openForm(studentForm);
}
function draw() {
  $("days").replaceChildren(...days.map((label, index) => {
    const d = button(label, () => { day = index + 1; draw(); });
    d.setAttribute("aria-pressed", String(day === index + 1));
    return d;
  }));
  list("slots", state.slots.filter(slot => slot.day === day).sort((a,b) => a.period-b.period)
    .map(slot => entry(slot.subject, slot.detail, "第 " + slot.period + " 节", button("编辑", () => editSlot(slot)))), "当天没有课程。");
  const classes = state.classes.map(row => [row.id,row.name]);
  options($("class-picker"), classes.length ? classes : [["","请先添加班级"]], classId);
  classId = $("class-picker").value;
  $("add-student").disabled = !classId;
  const students = state.students.filter(row => row.classId === classId);
  list("students", students.map(row => entry(row.name, row.number, "", button("编辑", () => editStudent(row)))), "这个班级还没有学生。");
  const scoreClass = field(scoreForm, "classId"), scoreStudent = field(scoreForm, "studentId");
  const oldStudent = scoreStudent.value;
  options(scoreClass, classes.length ? classes : [["","请先添加班级"]], classId);
  options(scoreStudent, students.length ? students.map(row => [row.id, row.number + " · " + row.name]) : [["","请先添加学生"]], oldStudent);
  scoreForm.querySelector("button").disabled = !scoreStudent.value;
  $("unit").textContent = items[field(scoreForm, "item").value];
  const studentMap = new Map(students.map(row => [row.id, row.name]));
  const scores = state.scores.filter(score => studentMap.has(score.studentId)).sort((a,b) => b.date.localeCompare(a.date) || b.round-a.round);
  list("score-records", scores.map(score => entry(studentMap.get(score.studentId) + " · " + score.item,
    score.date + " · 第 " + score.round + " 次", "", node("span", score.value + " " + items[score.item], "score"))), "所选班级暂无成绩。");
}
function replace(rows, value, same) {
  return rows.some(row => same(row, value)) ? rows.map(row => same(row, value) ? value : row) : [...rows, value];
}
const values = form => Object.fromEntries([...new FormData(form)].map(([key,value]) => [key, value.trim()]));
function localDate() {
  const now = new Date();
  return [now.getFullYear(), now.getMonth() + 1, now.getDate()].map(value => String(value).padStart(2, "0")).join("-");
}
options(field(slotForm,"day"), days.map((name,index)=>[String(index+1),name]));
options(field(scoreForm,"item"), Object.keys(items).map(item => [item,item]));
field(scoreForm,"date").value = localDate();
try {
  const raw = localStorage.getItem(KEY);
  if (raw) {
    const stored = JSON.parse(raw);
    if (valid(stored)) state = stored;
    else notify("本机数据格式异常，请从备份恢复。");
  }
} catch { notify("无法读取本机数据。"); }

slotForm.onsubmit = event => {
  event.preventDefault();
  const input = values(slotForm);
  if (!input.subject) return notify("请输入课程名称。");
  const slot = { ...input, day:Number(input.day), period:Number(input.period) };
  const same = (a, b) => a.day === b.day && a.period === b.period;
  const occupied = state.slots.some(row => same(row, slot) && row !== editingSlot);
  if (occupied && !confirm("这一天的这一节已有安排。要替换吗？")) return;
  const slots = replace(state.slots.filter(row => row !== editingSlot), slot, same);
  day = slot.day;
  if (save({ ...state, slots }, "课程已保存")) slotForm.hidden = true;
};
classForm.onsubmit = event => {
  event.preventDefault();
  const { name } = values(classForm);
  if (!name) return notify("请输入班级名称。");
  if (state.classes.some(row => row.name === name)) return notify("已有同名班级。");
  const id = crypto.randomUUID();
  classId = id;
  if (save({ ...state, classes:[...state.classes,{id,name}] }, "班级已保存")) {
    classForm.hidden = true;
    classForm.reset();
  }
};
studentForm.onsubmit = event => {
  event.preventDefault();
  const { id, number, name } = values(studentForm);
  if (!classId || !number || !name) return notify("请填写学号和姓名。");
  if (state.students.some(row => row.classId === classId && row.number === number && row.id !== id)) return notify("本班已经使用这个学号。");
  const student = { id:id || crypto.randomUUID(), classId, number, name };
  if (save({ ...state, students:replace(state.students, student, (a,b)=>a.id===b.id) }, "学生已保存")) studentForm.hidden = true;
};
scoreForm.onsubmit = event => {
  event.preventDefault();
  const { studentId, item, date, value, round } = values(scoreForm);
  if (!studentId || !value || !date) return;
  const score = { studentId,item,date,value:Number(value),round:Number(round) };
  const scores = replace(state.scores, score, (a,b)=>a.studentId===b.studentId && a.item===b.item && a.date===b.date && a.round===b.round);
  if (save({ ...state, scores }, "成绩已保存")) field(scoreForm,"value").value = "";
};
function selectClass(value) {
  classId = value;
  studentForm.hidden = true;
  draw();
}
$("class-picker").onchange = event => selectClass(event.target.value);
field(scoreForm,"classId").onchange = event => selectClass(event.target.value);
field(scoreForm,"item").onchange = draw;
document.querySelectorAll("[data-panel]").forEach(control => {
  control.onclick = () => {
    const id = control.dataset.panel;
    if (id === "slot-form") editSlot();
    else if (id === "student-form") editStudent();
    else openForm($(id));
  };
});
document.querySelectorAll("[data-close]").forEach(control => control.onclick = () => { $(control.dataset.close).hidden = true; });
document.querySelectorAll("[data-view]").forEach(control => {
  control.onclick = () => {
    document.querySelectorAll("[data-view]").forEach(element => {
      $(element.dataset.view).hidden = element !== control;
      if (element === control) element.setAttribute("aria-current", "page");
      else element.removeAttribute("aria-current");
    });
    window.scrollTo(0,0);
  };
});
$("backup").onclick = () => {
  const contents = JSON.stringify(state,null,2);
  if (window.TiyuAndroid) { window.TiyuAndroid.saveBackup(contents); return; }
  const url = URL.createObjectURL(new Blob([contents], {type:"application/json"}));
  const link = node("a");
  link.href = url;
  link.download = "体育智教-手机端备份-" + localDate() + ".json";
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
};
$("restore").onclick = () => $("restore-file").click();
$("restore-file").onchange = async event => {
  const file = event.target.files[0];
  event.target.value = "";
  if (!file) return;
  try {
    if (file.size > 12000000) throw Error();
    const data = JSON.parse(await file.text());
    if (!valid(data)) throw Error();
    if (confirm("导入会替换手机端现有记录。确定导入？")) save(data, "备份已恢复");
  } catch { notify("请选择有效的体育智教手机端备份文件。"); }
};
$("demo").onclick = () => {
  if (state.classes.length || state.slots.length) return notify("已有本机记录，请使用空白设备试用示例。");
  const demo = empty();
  demo.classes = [{id:"demo-class",name:"演示二年级一班"}];
  demo.students = [{id:"demo-student",classId:"demo-class",number:"D001",name:"演示学生甲"}];
  demo.slots = [{day:1,period:2,subject:"体育",detail:"演示二年级一班 · 08:30"}];
  demo.scores = [{studentId:"demo-student",item:"跳绳",date:localDate(),value:85,round:1}];
  day = 1;
  save(demo, "已载入虚构示例");
};
let cloud;
let remote;
let cloudKnown = false;
let cloudBusy = false;
async function cloudAction(action) {
  if (cloudBusy) return;
  cloudBusy = true;
  Array.from($("cloud-form").elements).forEach(item => item.disabled = true);
  $("cloud-actions").querySelectorAll("button").forEach(item => item.disabled = true);
  try { await action(); }
  catch (error) { $("cloud-status").textContent = String(error.message || error); }
  finally {
    cloudBusy = false;
    Array.from($("cloud-form").elements).forEach(item => item.disabled = false);
    $("cloud-actions").querySelectorAll("button").forEach(item => item.disabled = false);
  }
}
async function cloudRead() {
  remote = await cloud.read();
  if (remote && !valid(remote.payload)) throw new Error("云端记录格式不适用当前版本。");
  cloudKnown = true;
  $("cloud-status").textContent = remote ? "云端版本 " + remote.revision + "，" + remote.payload.scores.length + " 条成绩。" : "云端为空，可上传本机数据。";
}
$("cloud-form").onsubmit = event => {
  event.preventDefault();
  const form = $("cloud-form");
  const input = new FormData(form);
  field(form,"password").value = "";
  void cloudAction(async () => {
    cloud = null;
    remote = null;
    cloudKnown = false;
    $("cloud-actions").hidden = true;
    const connection = connectCloud(input.get("project"),input.get("key"));
    await connection.login(input.get("email"),input.get("password"));
    cloud = connection;
    await cloudRead();
    $("cloud-actions").hidden = false;
  });
};
$("cloud-read").onclick = () => void cloudAction(cloudRead);
$("cloud-download").onclick = () => void cloudAction(async () => {
  if (!remote || !cloudKnown) throw new Error("请先检查云端。");
  if (confirm("下载将替换本机同类数据。请先导出本机备份。确定下载？")) save(remote.payload, "云端数据已保存到本机");
});
$("cloud-upload").onclick = () => void cloudAction(async () => {
  if (!cloudKnown) throw new Error("请先检查云端。");
  if (remote && !confirm("上传会用本机数据替换云端快照。确定上传？")) return;
  await cloud.write(remote?.revision ?? 0,state);
  await cloudRead();
  notify("本机数据已上传");
});
function connectivity() {
  $("connectivity").textContent = offlineReady ? (navigator.onLine ? "离线可用" : "离线模式") : "离线尚未就绪";
}
window.addEventListener("online", connectivity);
window.addEventListener("offline", connectivity);
window.addEventListener("beforeinstallprompt", event => {
  event.preventDefault();
  installPrompt = event;
  $("install").hidden = false;
});
$("install").onclick = async () => {
  if (!installPrompt) return;
  await installPrompt.prompt();
  installPrompt = null;
  $("install").hidden = true;
};
draw();
if (window.TiyuAndroid) { offlineReady = true; connectivity(); }
else if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("./sw.js").then(() => navigator.serviceWorker.ready)
    .then(() => { offlineReady = true; connectivity(); }).catch(connectivity);
} else connectivity();
