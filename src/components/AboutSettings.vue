<script setup lang="ts">
import { NButton, NCard, NSpace, NTag, useMessage } from "naive-ui";
import { api } from "../api";
import { version } from "../../src-tauri/tauri.conf.json";
import icon from "../../src-tauri/icons/128x128.png";

const message = useMessage();
const project = "https://github.com/yh1143149843/tiyu-zhijiao";
const features = [
  { title: "日常教学", description: "在工作台查看周课表、日历和待办，管理教学计划与总结。" },
  { title: "班级与体测", description: "维护学生名单、录入成绩、查看进步趋势，查阅和下载各年级国家体育标准。" },
  { title: "体育备课", description: "制作大单元教案和课件，使用自己的教案模板，查阅国家智慧教育平台体育专区。" },
  { title: "教师工具", description: "绘制运动场地和战术，编排体育赛事，使用文档转换、PPT 和 AI 工具。" },
];

async function openProject(path = "") {
  try { await api.openAiSource(project + path); }
  catch (error) { message.error(String(error)); }
}
</script>

<template>
  <section class="about" aria-label="关于体育智教">
    <header class="about-header">
      <img :src="icon" alt="" width="72" height="72" />
      <div>
        <div class="product"><h2>体育智教</h2><n-tag size="small" type="success" :bordered="false">Windows 版 · v{{ version }}</n-tag></div>
        <p>面向中小学体育教师的数字工作台</p>
        <p class="credit">创始人／CEO <strong>杨好</strong></p>
      </div>
    </header>

    <section aria-labelledby="about-features">
      <h3 id="about-features">主要功能</h3>
      <div class="features">
        <n-card v-for="feature in features" :key="feature.title" :title="feature.title" size="small">
          {{ feature.description }}
        </n-card>
      </div>
    </section>

    <n-card title="数据与联网" size="small">
      课表、名单和成绩默认保存在本机，可在「备份与恢复」中导出。官方在线资源、云端 AI 和联网同步需要联网，联网同步还需配置并登录。离线 AI 和部分文档转换需要相应的本机组件。
    </n-card>

    <n-card title="开源与反馈" size="small">
      <n-space vertical>
        <div>项目原创源码采用 MIT 许可证。第三方组件和外部教学资源适用各自的许可。</div>
        <n-space>
          <n-button size="small" @click="openProject()">GitHub 项目</n-button>
          <n-button size="small" @click="openProject('/releases')">公开版本与下载</n-button>
          <n-button size="small" @click="openProject('/issues')">问题与建议</n-button>
        </n-space>
      </n-space>
    </n-card>
  </section>
</template>

<style scoped>
.about { display:grid; gap:14px; max-width:1000px; }
.about-header { display:flex; flex-wrap:wrap; align-items:center; gap:18px; padding:20px; background:var(--ty-tint); border:1px solid var(--ty-border); border-radius:12px; }
.about-header img { object-fit:contain; }
.product { display:flex; flex-wrap:wrap; align-items:center; gap:10px; }
.product h2, h3 { margin:0; }
.about-header p { margin:4px 0 0; }
.credit strong { margin-left:6px; }
h3 { margin-bottom:8px; }
.features { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:10px; }
@media(max-width:620px) { .features { grid-template-columns:1fr; } }
</style>
