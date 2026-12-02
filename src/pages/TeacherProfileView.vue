<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue";
import { convertFileSrc } from "@tauri-apps/api/core";
import {
  NAlert,
  NButton,
  NCard,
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
import type { Award, TeacherProfile } from "../types";

const message = useMessage();

const profile = ref<TeacherProfile>({
  name: "",
  school: "",
  subject: "",
  phone: "",
  email: "",
  note: "",
  birth_date: "",
  ethnicity: "",
  hometown: "",
  education: "",
  degree: "",
  teaching_stage: "",
  job_title: "",
  teaching_since: "",
  research: "",
  certificates: "",
  experience: "",
  specialties: "",
});
const profileSaved = ref(false);
const awards = ref<Award[]>([]);
const loading = ref(true);
const savingProfile = ref(false);

// 新增/编辑获奖
const showModal = ref(false);
const editingId = ref(0);
const form = ref({ award_date: "", title: "", level: "校级", description: "" });
const uploading = ref(false);
/** 本次新增时上传的照片 */
const newPhotos = ref<string[]>([]);
/** 编辑时删除的旧照片 */
const removePhotos = ref<string[]>([]);
/** 照片名 -> webview 可加载 URL */
const photoUrls = ref<Record<string, string>>({});
const dragging = ref(false);

const levelOptions = [
  { label: "国家级", value: "国家级" },
  { label: "省级", value: "省级" },
  { label: "市级", value: "市级" },
  { label: "区/县级", value: "区/县级" },
  { label: "校级", value: "校级" },
  { label: "其他", value: "其他" },
];

async function resolvePhoto(name: string) {
  try {
    const p = await api.photoPath(name);
    photoUrls.value[name] = convertFileSrc(p);
  } catch {
    /* 文件不存在则跳过 */
  }
}

async function load() {
  loading.value = true;
  try {
    profile.value = await api.getTeacherProfile();
    awards.value = await api.listAwards(); // 已按获奖时间先后(升序)排列
    const all = new Set<string>();
    for (const a of awards.value) a.photos.forEach((p) => all.add(p));
    for (const p of all) await resolvePhoto(p);
  } finally {
    loading.value = false;
  }
}

async function saveProfile() {
  savingProfile.value = true;
  try {
    await api.saveTeacherProfile(profile.value);
    profileSaved.value = true;
    setTimeout(() => (profileSaved.value = false), 2000);
  } finally {
    savingProfile.value = false;
  }
}

function openAdd() {
  editingId.value = 0;
  form.value = { award_date: "", title: "", level: "校级", description: "" };
  newPhotos.value = [];
  removePhotos.value = [];
  showModal.value = true;
}

function openEdit(a: Award) {
  editingId.value = a.id;
  form.value = { award_date: a.award_date, title: a.title, level: a.level, description: a.description ?? "" };
  newPhotos.value = [];
  removePhotos.value = [];
  showModal.value = true;
}

async function uploadPhotos(paths: string[]) {
  uploading.value = true;
  try {
    // 未打开弹窗时自动打开"新增获奖"
    if (!showModal.value) {
      openAdd();
    }
    for (const p of paths) {
      const name = await api.uploadPhoto(p);
      newPhotos.value.push(name);
      await resolvePhoto(name);
      // 标题为空时自动用文件名填充,方便直接保存
      if (!form.value.title.trim()) {
        form.value.title = baseName(p);
      }
      // 尝试读取文档文字(txt/docx),自动填入描述并展示
      try {
        const text = await api.parseTextFile(p);
        if (text) {
          form.value.description = text;
        }
      } catch (e) {
        // 图片/PDF 等无法自动读取时,仅给出文件名提示
        if (!form.value.description.trim()) {
          form.value.description = `获奖材料:${baseName(p)}(图片/PDF 已保存,请打开查看并补充获奖经过)`;
        }
        console.warn(String(e));
      }
    }
    message.success(`已添加 ${paths.length} 个文件,内容已读出,可补充后保存`);
  } finally {
    uploading.value = false;
  }
}

function baseName(p: string): string {
  const n = p.split(/[\\/]/).pop() ?? p;
  return n.replace(/\.[^.]+$/, "");
}

async function pickPhotos() {
  const picked = await api.pickAnyFiles(
    true,
    "选择照片/证书文件(支持图片、PDF、Word 等任意格式)"
  );
  if (!picked || picked.length === 0) return;
  await uploadPhotos(picked);
}

async function saveAward() {
  if (!form.value.title.trim()) return;
  const payload = { ...form.value, remove_photos: removePhotos.value };
  await api.saveAward(editingId.value, payload, newPhotos.value);
  showModal.value = false;
  await load();
}

async function removeAward(id: number) {
  await api.deleteAward(id);
  await load();
}

async function openPhoto(name: string) {
  try {
    const p = await api.photoPath(name);
    await api.openLocalFile(p);
  } catch (e) {
    window.alert(String(e));
  }
}

/** 判断是否为可预览图片格式 */
const isImage = (name: string) => /\.(png|jpe?g|gif|bmp|webp|svg|ico)$/i.test(name);
const displayName = (name: string) => name.replace(/^\d+_/, "");

function onDrop(ev: DropPayload) {
  if (ev.type === "enter" || ev.type === "over") {
    dragging.value = true;
  } else if (ev.type === "leave") {
    dragging.value = false;
  } else if (ev.type === "drop") {
    dragging.value = false;
    const paths = ev.paths ?? [];
    if (!paths.length) return;
    uploadPhotos(paths);
  }
}

const stopDrop = useFileDrop(onDrop);

onMounted(() => {
  load();
});

onUnmounted(() => {
  stopDrop();
});
</script>

<template>
  <div>
    <h2 style="margin-top: 0">教师档案</h2>

    <n-spin :show="loading">
      <n-card title="基本信息" size="small" style="margin-bottom: 20px">
        <n-form label-placement="top">
          <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 12px">
            <n-form-item label="姓名"><n-input v-model:value="profile.name" placeholder="如:杨老师" /></n-form-item>
            <n-form-item label="学校"><n-input v-model:value="profile.school" placeholder="任教学校" /></n-form-item>
            <n-form-item label="任教科目"><n-input v-model:value="profile.subject" placeholder="如:体育" /></n-form-item>
            <n-form-item label="联系电话"><n-input v-model:value="profile.phone" placeholder="手机/座机" /></n-form-item>
            <n-form-item label="邮箱"><n-input v-model:value="profile.email" placeholder="选填" /></n-form-item>
          </div>
          <h3>个人资料与任教信息</h3>
          <div class="profile-grid">
            <n-form-item label="出生日期"><n-input v-model:value="profile.birth_date" placeholder="YYYY-MM-DD" /></n-form-item>
            <n-form-item label="民族"><n-input v-model:value="profile.ethnicity" /></n-form-item>
            <n-form-item label="籍贯"><n-input v-model:value="profile.hometown" /></n-form-item>
            <n-form-item label="最高学历"><n-input v-model:value="profile.education" /></n-form-item>
            <n-form-item label="最高学位"><n-input v-model:value="profile.degree" /></n-form-item>
            <n-form-item label="任教学段"><n-input v-model:value="profile.teaching_stage" /></n-form-item>
            <n-form-item label="专业技术职称"><n-input v-model:value="profile.job_title" /></n-form-item>
            <n-form-item label="从教起始年月"><n-input v-model:value="profile.teaching_since" placeholder="YYYY-MM" /></n-form-item>
          </div>
          <h3>教学与专业发展</h3>
          <n-form-item label="教育科研成果"><n-input v-model:value="profile.research" type="textarea" :autosize="{ minRows: 2, maxRows: 6 }" /></n-form-item>
          <n-form-item label="荣誉及证书"><n-input v-model:value="profile.certificates" type="textarea" :autosize="{ minRows: 2, maxRows: 6 }" /></n-form-item>
          <n-form-item label="经历及职务"><n-input v-model:value="profile.experience" type="textarea" :autosize="{ minRows: 2, maxRows: 6 }" /></n-form-item>
          <n-form-item label="教学专长"><n-input v-model:value="profile.specialties" type="textarea" :autosize="{ minRows: 2, maxRows: 6 }" /></n-form-item>
          <n-form-item label="备注">
            <n-input v-model:value="profile.note" type="textarea" :rows="2" placeholder="职称、任教年限等" />
          </n-form-item>
          <n-space>
            <n-button type="primary" :loading="savingProfile" @click="saveProfile">保存基本信息</n-button>
            <n-tag v-if="profileSaved" type="success" size="small" :bordered="false">已保存</n-tag>
          </n-space>
        </n-form>
      </n-card>

      <n-card title="获奖情况(按获奖时间先后排列)" size="small">
        <template #header-extra>
          <n-button size="small" type="primary" @click="openAdd">+ 新增获奖</n-button>
        </template>
        <n-alert type="info" :show-icon="false" style="margin-bottom: 12px; font-size: 12px">
          支持拖拽照片/证书文件到窗口(打开新增/编辑弹窗后)直接保存,任意格式;可在"文字描述"中填写获奖经过。
        </n-alert>
        <n-empty v-if="awards.length === 0" description="还没有获奖记录,点击右上角新增" style="padding: 30px 0" />
        <n-space vertical :size="10">
          <n-card v-for="a in awards" :key="a.id" size="small">
            <div style="display: flex; justify-content: space-between; align-items: flex-start">
              <div style="flex: 1; min-width: 0">
                <div style="font-weight: 600">
                  <n-tag v-if="a.level" size="small" :bordered="false" style="margin-right: 8px">{{ a.level }}</n-tag>
                  {{ a.title }}
                </div>
                <div style="color: #5f6670; font-size: 13px; margin-top: 6px">
                  {{ a.award_date || "时间未填" }}
                </div>
                <div v-if="a.description" style="color: #3a3f45; font-size: 13px; margin-top: 6px; white-space: pre-wrap">
                  {{ a.description }}
                </div>
                <div v-if="a.photos.length" style="display: flex; flex-wrap: wrap; gap: 10px; margin-top: 10px">
                  <div
                    v-for="ph in a.photos"
                    :key="ph"
                    style="display: flex; flex-direction: column; align-items: center; cursor: pointer"
                    :title="'打开:' + displayName(ph)"
                    @click="openPhoto(ph)"
                  >
                    <img
                      v-if="isImage(ph) && photoUrls[ph]"
                      :src="photoUrls[ph]"
                      style="width: 96px; height: 96px; object-fit: cover; border-radius: 6px; border: 1px solid #eee"
                      alt="获奖照片"
                    />
                    <n-tag v-else size="small">{{ displayName(ph) }}</n-tag>
                  </div>
                </div>
              </div>
              <n-space style="margin-left: 12px">
                <n-button size="tiny" @click="openEdit(a)">编辑</n-button>
                <n-popconfirm @positive-click="removeAward(a.id)">
                  <template #trigger>
                    <n-button size="tiny" type="error" quaternary>删除</n-button>
                  </template>
                  删除后照片文件也会一并移除,确定吗?
                </n-popconfirm>
              </n-space>
            </div>
          </n-card>
        </n-space>
      </n-card>
    </n-spin>

    <n-modal v-model:show="showModal" preset="card" :title="editingId ? '编辑获奖记录' : '新增获奖记录'" style="width: 580px">
      <n-form label-placement="top">
        <n-form-item label="获奖时间(年月)">
          <n-input v-model:value="form.award_date" placeholder="如:2025年9月 或 2025-09" />
        </n-form-item>
        <n-form-item label="获奖名称">
          <n-input v-model:value="form.title" placeholder="如:市优秀体育教师" />
        </n-form-item>
        <n-form-item label="获奖级别">
          <n-select v-model:value="form.level" :options="levelOptions" placeholder="选择级别" />
        </n-form-item>
        <n-form-item label="文字描述(获奖经过 / 成果)">
          <n-input
            v-model:value="form.description"
            type="textarea"
            :rows="3"
            placeholder="如:2025年9月获成都市优秀体育教师称号,指导校排球队获区级冠军……"
          />
        </n-form-item>
        <n-form-item label="获奖照片 / 证书文件">
          <n-space vertical :size="10" style="width: 100%">
            <n-button size="small" :loading="uploading" @click="pickPhotos">+ 选择文件(图片 / PDF / Word 等任意格式)</n-button>
            <div style="display: flex; flex-wrap: wrap; gap: 10px">
              <div v-for="ph in newPhotos" :key="ph" style="position: relative; cursor: pointer" @click="openPhoto(ph)">
                <img
                  v-if="isImage(ph) && photoUrls[ph]"
                  :src="photoUrls[ph]"
                  style="width: 80px; height: 80px; object-fit: cover; border-radius: 6px; border: 1px solid #eee"
                />
                <n-tag v-else size="small">{{ displayName(ph) }}</n-tag>
                <n-button
                  size="tiny"
                  circle
                  quaternary
                  type="error"
                  style="position: absolute; top: -8px; right: -8px"
                  @click.stop="newPhotos = newPhotos.filter((x) => x !== ph)"
                >×</n-button>
              </div>
            </div>
          </n-space>
        </n-form-item>
      </n-form>
      <template #footer>
        <n-space justify="end">
          <n-button @click="showModal = false">取消</n-button>
          <n-button type="primary" :disabled="!form.title.trim()" @click="saveAward">保存</n-button>
        </n-space>
      </template>
    </n-modal>

    <!-- 拖拽提示层 -->
    <div
      v-if="dragging"
      style="position: fixed; inset: 0; z-index: 9999; background: rgba(53, 112, 90, 0.12); display: flex; align-items: center; justify-content: center; pointer-events: none; border: 3px dashed #35705a;"
    >
      <div style="background: #fff; padding: 24px 40px; border-radius: 8px; font-size: 16px; font-weight: 600; color: #35705a; box-shadow: 0 4px 20px rgba(0,0,0,0.15)">
        松开鼠标,添加照片/证书文件
      </div>
    </div>
  </div>
</template>

<style scoped>.profile-grid { display:grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 0 14px; }</style>
