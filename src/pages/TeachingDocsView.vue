<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import {
  NAlert,
  NButton,
  NCard,
  NDivider,
  NEmpty,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NSelect,
  NSpace,
  NTag,
  NPopconfirm,
  NSpin,
  useMessage,
} from "naive-ui";
import { api } from "../api";
import { useFileDrop, type DropPayload } from "../composables/useFileDrop";
import type { TeachingDoc, TeachingDocFile } from "../types";

const props = defineProps<{ kind: "plan" | "summary"; title: string }>();
const message = useMessage();

const docs = ref<TeachingDoc[]>([]);
const loading = ref(true);
const saving = ref(false);
const yearFilter = ref<number | null>(null);
const keyword = ref("");

// ---- 选中与附件 ----
const selectedId = ref<number | null>(null);
const files = ref<TeachingDocFile[]>([]);
const filesLoading = ref(false);
const dragging = ref(false);
const uploading = ref(false);

const selectedDoc = computed(() => docs.value.find((d) => d.id === selectedId.value) ?? null);

const years = computed<number[]>(() => {
  const set = new Set<number>();
  for (const d of docs.value) set.add(d.year);
  return [...set].sort((a, b) => b - a);
});

const filtered = computed(() => {
  let list = docs.value;
  if (yearFilter.value && yearFilter.value !== -1) {
    list = list.filter((d) => d.year === yearFilter.value);
  }
  const k = keyword.value.trim();
  if (k) {
    list = list.filter(
      (d) => d.title.includes(k) || d.content.includes(k) || String(d.year).includes(k)
    );
  }
  return list;
});

// 按 年-月 分组,月倒序
const groups = computed(() => {
  const map = new Map<string, TeachingDoc[]>();
  for (const d of filtered.value) {
    const key = `${d.year}年${d.month ? d.month + "月" : ""}`;
    if (!map.has(key)) map.set(key, []);
    map.get(key)!.push(d);
  }
  const keys = [...map.keys()].sort((a, b) => {
    const [ya, ma] = a.replace("年", "-").replace("月", "").split("-");
    const [yb, mb] = b.replace("年", "-").replace("月", "").split("-");
    return Number(yb) - Number(ya) || Number(mb || 0) - Number(ma || 0);
  });
  return keys.map((k) => ({ key: k, items: map.get(k)! }));
});

const showModal = ref(false);
const editingId = ref(0);
const form = ref({ year: new Date().getFullYear(), month: new Date().getMonth() + 1, title: "", content: "" });

async function load() {
  loading.value = true;
  try {
    docs.value = await api.listTeachingDocs(props.kind, null, null);
    if (selectedId.value == null && docs.value.length) {
      selectedId.value = docs.value[0].id;
    } else if (selectedId.value != null && !docs.value.some((d) => d.id === selectedId.value)) {
      selectedId.value = docs.value.length ? docs.value[0].id : null;
    }
    if (selectedId.value != null) await loadFiles(selectedId.value);
  } finally {
    loading.value = false;
  }
}

async function loadFiles(docId: number) {
  filesLoading.value = true;
  try {
    files.value = await api.listDocFiles(props.kind, docId);
  } catch (e) {
    files.value = [];
    console.error(e);
  } finally {
    filesLoading.value = false;
  }
}

function selectDoc(id: number) {
  selectedId.value = id;
  loadFiles(id);
}

function openAdd() {
  editingId.value = 0;
  form.value = { year: new Date().getFullYear(), month: new Date().getMonth() + 1, title: "", content: "" };
  showModal.value = true;
}

function openEdit(d: TeachingDoc) {
  editingId.value = d.id;
  form.value = { year: d.year, month: d.month, title: d.title, content: d.content };
  showModal.value = true;
}

async function save() {
  if (!form.value.title.trim()) return;
  saving.value = true;
  try {
    const saved = await api.saveTeachingDoc(props.kind, editingId.value, form.value);
    showModal.value = false;
    await load();
    if (selectedId.value == null) selectedId.value = saved.id;
    if (selectedId.value != null) await loadFiles(selectedId.value);
  } finally {
    saving.value = false;
  }
}

async function remove(id: number) {
  await api.deleteTeachingDoc(props.kind, id);
  if (selectedId.value === id) {
    selectedId.value = null;
    files.value = [];
  }
  await load();
}

// ---- 附件:选择 / 拖拽 / 打开 / 下载 / 删除 ----
/** 从路径提取文件名(去扩展名) */
function baseName(p: string): string {
  const n = p.split(/[\\/]/).pop() ?? p;
  return n.replace(/\.[^.]+$/, "");
}

async function pickFiles() {
  const paths = await api.pickAnyFiles(true, `选择附件(上传到当前${props.title})`);
  if (!paths?.length) return;
  await uploadPaths(paths);
}

async function uploadPaths(paths: string[]) {
  uploading.value = true;
  try {
    // 没有记录时:自动用第一个文件名创建一条记录,再上传附件
    if (selectedId.value == null) {
      if (docs.value.length) {
        selectedId.value = docs.value[0].id;
      } else {
        const created = await api.saveTeachingDoc(props.kind, 0, {
          year: new Date().getFullYear(),
          month: new Date().getMonth() + 1,
          title: baseName(paths[0]),
          content: "",
        });
        docs.value.unshift(created);
        selectedId.value = created.id;
      }
    }
    for (const p of paths) {
      await api.uploadDocFile(props.kind, selectedId.value, p);
    }
    await loadFiles(selectedId.value);
    message.success(`已上传 ${paths.length} 个附件`);
  } catch (e) {
    message.error(String(e));
  } finally {
    uploading.value = false;
  }
}

async function openFile(f: TeachingDocFile) {
  try {
    const p = await api.docFilePath(f.stored_name);
    await api.openLocalFile(p);
  } catch (e) {
    message.error(String(e));
  }
}

async function downloadFile(f: TeachingDocFile) {
  try {
    const p = await api.downloadDocFile(f.stored_name, f.file_name);
    if (p) message.success(`已保存到:${p}`);
  } catch (e) {
    message.error(String(e));
  }
}

async function removeFile(f: TeachingDocFile) {
  await api.deleteDocFile(f.id);
  await loadFiles(selectedId.value!);
}

function onDrop(ev: DropPayload) {
  if (ev.type === "enter" || ev.type === "over") {
    dragging.value = true;
  } else if (ev.type === "leave") {
    dragging.value = false;
  } else if (ev.type === "drop") {
    dragging.value = false;
    const paths = ev.paths ?? [];
    if (!paths.length) return;
    uploadPaths(paths);
  }
}

const stopDrop = useFileDrop(onDrop);

onMounted(() => {
  load();
});

// 教学计划/总结共用本组件:kind 变化时清空并重新加载,防止残留上一类数据
watch(
  () => props.kind,
  () => {
    docs.value = [];
    files.value = [];
    selectedId.value = null;
    load();
  }
);

onUnmounted(() => {
  stopDrop();
});
</script>

<template>
  <div>
    <div style="display: flex; align-items: center; justify-content: space-between; margin-bottom: 16px">
      <div>
        <h2 style="margin: 0">{{ title }}</h2>
        <p style="color: #5f6670; margin: 4px 0 0; font-size: 13px">
          按年月归档 · 支持拖入文档/图片作为附件保存(可打开、可下载)
        </p>
      </div>
      <n-button type="primary" @click="openAdd">+ 新增{{ title }}</n-button>
    </div>

    <n-space style="margin-bottom: 16px">
      <n-select
        v-model:value="yearFilter"
        :options="[{ label: '全部年份', value: -1 }, ...years.map((y) => ({ label: `${y}年`, value: y }))]"
        placeholder="筛选年份"
        style="width: 160px"
      />
      <n-input v-model:value="keyword" placeholder="搜索标题 / 内容 / 年份" clearable style="width: 240px" />
      <n-tag v-if="filtered.length" size="small" :bordered="false">{{ filtered.length }} 条</n-tag>
    </n-space>

    <n-spin :show="loading">
      <n-empty v-if="!loading && groups.length === 0" description="暂无记录,点击右上角新增" style="padding: 60px 0" />
      <div style="display: flex; gap: 16px; align-items: flex-start">
        <!-- 左侧:文档列表 -->
        <div style="flex: 1; min-width: 0">
          <div v-for="g in groups" :key="g.key" style="margin-bottom: 20px">
            <div style="font-weight: 600; color: #35705a; margin-bottom: 10px; font-size: 15px">{{ g.key }}</div>
            <n-space vertical :size="10">
              <n-card
                v-for="d in g.items"
                :key="d.id"
                size="small"
                :bordered="selectedId === d.id"
                :style="selectedId === d.id ? 'outline: 2px solid #35705a; cursor: pointer' : 'cursor: pointer'"
                @click="selectDoc(d.id)"
              >
                <div style="display: flex; justify-content: space-between; align-items: flex-start">
                  <div style="flex: 1; min-width: 0">
                    <div style="font-weight: 600">{{ d.title }}</div>
                    <div style="white-space: pre-wrap; color: #5f6670; font-size: 13px; margin-top: 6px; max-height: 72px; overflow: hidden">
                      {{ d.content }}
                    </div>
                    <div style="color: #a0a4a0; font-size: 12px; margin-top: 8px">创建于 {{ d.created_at }}</div>
                  </div>
                  <n-space style="margin-left: 16px" @click.stop>
                    <n-button size="tiny" @click="openEdit(d)">编辑</n-button>
                    <n-popconfirm @positive-click="remove(d.id)">
                      <template #trigger>
                        <n-button size="tiny" type="error" quaternary>删除</n-button>
                      </template>
                      确定删除这条记录吗?(附件一并删除)
                    </n-popconfirm>
                  </n-space>
                </div>
              </n-card>
            </n-space>
          </div>
        </div>

        <!-- 右侧:附件区 -->
        <div style="width: 340px; flex-shrink: 0">
          <n-card size="small" title="附件">
            <template v-if="selectedDoc">
              <n-alert type="info" :show-icon="false" style="margin-bottom: 10px; font-size: 12px">
                当前:「{{ selectedDoc.title }}」。把文件拖到窗口任意位置即可上传到此记录。
              </n-alert>
              <n-button size="small" secondary :loading="uploading" @click="pickFiles" style="width: 100%">
                选择文件上传(任意格式)
              </n-button>
              <n-divider style="margin: 12px 0" />
              <n-spin :show="filesLoading">
                <n-empty v-if="!filesLoading && files.length === 0" description="暂无附件" style="padding: 16px 0" />
                <div v-for="f in files" :key="f.id" style="display: flex; align-items: center; justify-content: space-between; padding: 6px 0; border-bottom: 1px dashed #eee">
                  <span style="font-size: 13px; flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap" :title="f.file_name">
                    {{ f.file_name }}
                  </span>
                  <n-space :size="4">
                    <n-button size="tiny" secondary @click="openFile(f)">打开</n-button>
                    <n-button size="tiny" @click="downloadFile(f)">下载</n-button>
                    <n-popconfirm @positive-click="removeFile(f)">
                      <template #trigger>
                        <n-button size="tiny" type="error" quaternary>删</n-button>
                      </template>
                      删除这个附件?
                    </n-popconfirm>
                  </n-space>
                </div>
              </n-spin>
            </template>
            <n-empty v-else description="先选择或新建一条记录" style="padding: 16px 0" />
          </n-card>
        </div>
      </div>
    </n-spin>

    <n-modal v-model:show="showModal" preset="card" :title="editingId ? `编辑${title}` : `新增${title}`" style="width: 640px">
      <n-form label-placement="top">
        <div style="display: flex; gap: 12px">
          <n-form-item label="年份" style="flex: 1">
            <n-input-number v-model:value="form.year" :min="2000" :max="2100" style="width: 100%" />
          </n-form-item>
          <n-form-item label="月份" style="flex: 1">
            <n-input-number v-model:value="form.month" :min="0" :max="12" style="width: 100%" />
          </n-form-item>
        </div>
        <n-form-item label="标题">
          <n-input v-model:value="form.title" placeholder="如:2026年秋季学期教学计划" />
        </n-form-item>
        <n-form-item label="内容">
          <n-input v-model:value="form.content" type="textarea" :rows="8" placeholder="详细内容,支持换行" />
        </n-form-item>
      </n-form>
      <template #footer>
        <n-space justify="end">
          <n-button @click="showModal = false">取消</n-button>
          <n-button type="primary" :loading="saving" :disabled="!form.title.trim()" @click="save">保存</n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 拖拽提示层 -->
    <div v-if="dragging" style="position: fixed; inset: 0; z-index: 9999; background: rgba(53, 112, 90, 0.12); display: flex; align-items: center; justify-content: center; pointer-events: none; border: 3px dashed #35705a;">
      <div style="background: #fff; padding: 24px 40px; border-radius: 8px; font-size: 16px; font-weight: 600; color: #35705a; box-shadow: 0 4px 20px rgba(0,0,0,0.15)">
        松开鼠标,上传到「{{ selectedDoc?.title ?? "选中记录" }}」
      </div>
    </div>
  </div>
</template>
