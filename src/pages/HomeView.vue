<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import { NCard, NGrid, NGridItem, NTag } from "naive-ui";
import { api } from "../api";

const router = useRouter();

const cardMap: Record<
  string,
  { to: string; title: string; desc: string; tag: string; type: "success" | "info" | "warning" | "default" }
> = {
  "/classes": { to: "/classes", title: "我的班级", desc: "班级与学生名单管理", tag: "核心", type: "success" },
  "/scores": { to: "/scores", title: "成绩记录", desc: "成绩录入、查询与进步趋势", tag: "核心", type: "success" },
  "/teaching-plans": { to: "/teaching-plans", title: "教学计划", desc: "按年月归档,可搜索,支持附件", tag: "教学", type: "info" },
  "/teaching-summaries": { to: "/teaching-summaries", title: "教学总结", desc: "按年月归档,可搜索,支持附件", tag: "教学", type: "info" },
  "/teacher-profile": { to: "/teacher-profile", title: "教师档案", desc: "基本信息与获奖证书", tag: "教师", type: "info" },
  "/schedule": { to: "/schedule", title: "我的课表", desc: "上传识别与手动编排", tag: "教师", type: "info" },
  "/electives": { to: "/electives", title: "扬长课", desc: "排球等扬长课管理", tag: "规划中", type: "default" },
  "/teams": { to: "/teams", title: "训练队", desc: "篮球 / 排球 / 足球队管理", tag: "规划中", type: "default" },
  "/analytics": { to: "/analytics", title: "数据中心", desc: "班级对比与简单报表", tag: "规划中", type: "default" },
  "/ai-assistant": { to: "/ai-assistant", title: "AI 助手", desc: "免费本机对话 · 联网 · 查询工作台", tag: "智能", type: "warning" },
  "/national-standards": { to: "/national-standards", title: "国家体育标准", desc: "按年级查看体测评分", tag: "标准", type: "success" },
  "/cloud-sync": { to: "/cloud-sync", title: "联网同步", desc: "用账号同步本机课表与成绩", tag: "数据", type: "info" },
  "/materials": { to: "/materials", title: "备课资料", desc: "体育教案模板与资源入口", tag: "教学", type: "info" },
  "/convert": { to: "/convert", title: "文档转换", desc: "图片 / PDF / 文字 / 表格转换", tag: "工具", type: "info" },
  "/settings": { to: "/settings", title: "设置", desc: "项目库、导航排序、备份与恢复", tag: "基础", type: "info" },
};

const order = ref<string[]>([]);

const cards = computed(() => {
  const ordered = [...order.value, ...Object.keys(cardMap).filter((k) => !order.value.includes(k))];
  return ordered.map((k) => cardMap[k]).filter(Boolean);
});

onMounted(async () => {
  try {
    order.value = await api.getMenuOrder();
  } catch {
    order.value = [];
  }
});
</script>

<template>
  <div>
    <h2 style="margin-top: 0">工作台</h2>
    <p style="color: #5f6670; margin-top: -8px">
      中小学体育教师轻量化工作台 · 数据保存在本机,离线可用
    </p>
    <n-grid :cols="3" :x-gap="16" :y-gap="16" responsive="screen" item-responsive>
      <n-grid-item v-for="c in cards" :key="c.to" span="1">
        <n-card class="entry" hoverable @click="router.push(c.to)">
          <div class="entry-title">{{ c.title }}</div>
          <div class="entry-desc">{{ c.desc }}</div>
          <n-tag size="small" :type="c.type" style="margin-top: 10px">{{ c.tag }}</n-tag>
        </n-card>
      </n-grid-item>
    </n-grid>
  </div>
</template>

<style scoped>
.entry {
  cursor: pointer;
  user-select: none;
}

.entry-title {
  font-size: 16px;
  font-weight: 600;
}

.entry-desc {
  color: #5f6670;
  font-size: 13px;
  margin-top: 4px;
}
</style>
