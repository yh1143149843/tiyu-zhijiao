<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  NConfigProvider,
  NMessageProvider,
  NDialogProvider,
  NLayout,
  NLayoutSider,
  NMenu,
  zhCN,
  dateZhCN,
  type MenuOption,
  type GlobalThemeOverrides,
} from "naive-ui";
import { api } from "./api";

const router = useRouter();
const route = useRoute();
const collapsed = ref(false);

const themeOverrides: GlobalThemeOverrides = {
  common: {
    primaryColor: "#35705A",
    primaryColorHover: "#3E8266",
    primaryColorPressed: "#2C5F4C",
    primaryColorSuppl: "#3E8266",
  },
};

/** 全部板块(key -> 菜单文字)。工作台固定在最前,其余顺序可在设置中调整 */
const menuLabels: Record<string, string> = {
  "/classes": "我的班级",
  "/scores": "成绩记录",
  "/teaching-plans": "教学计划",
  "/teaching-summaries": "教学总结",
  "/teacher-profile": "教师档案",
  "/schedule": "我的课表",
  "/electives": "扬长课",
  "/teams": "训练队",
  "/analytics": "数据中心",
  "/ai-assistant": "AI 助手",
  "/national-standards": "国家体育标准",
  "/cloud-sync": "联网同步",
  "/materials": "备课资料",
  "/convert": "文档转换",
  "/settings": "设置",
};

const menuOrder = ref<string[]>([]);

/** 菜单选项:过滤掉未知/无效 key,保证每一项都有文字 */
const menuOptions = computed<MenuOption[]>(() => {
  const keys = [
    ...menuOrder.value,
    ...Object.keys(menuLabels).filter((k) => !menuOrder.value.includes(k)),
  ].filter((k) => k && menuLabels[k]);
  const seen = new Set<string>();
  const items: MenuOption[] = [{ label: "工作台", key: "/" }];
  for (const k of keys) {
    if (seen.has(k)) continue;
    seen.add(k);
    items.push({ label: menuLabels[k], key: k });
  }
  return items;
});

onMounted(async () => {
  try {
    menuOrder.value = await api.getMenuOrder();
  } catch {
    menuOrder.value = [];
  }
});

const activeKey = computed(() => {
  const p = route.path;
  if (p.startsWith("/classes") || p.startsWith("/student")) return "/classes";
  if (p.startsWith("/scores")) return "/scores";
  if (p.startsWith("/teaching-plans")) return "/teaching-plans";
  if (p.startsWith("/teaching-summaries")) return "/teaching-summaries";
  if (p.startsWith("/teacher-profile")) return "/teacher-profile";
  if (p.startsWith("/schedule")) return "/schedule";
  if (p.startsWith("/electives")) return "/electives";
  if (p.startsWith("/teams")) return "/teams";
  if (p.startsWith("/analytics")) return "/analytics";
  if (p.startsWith("/ai-assistant")) return "/ai-assistant";
  if (p === "/national-standards" || p === "/materials" || p === "/cloud-sync") return p;
  if (p.startsWith("/convert")) return "/convert";
  if (p.startsWith("/settings")) return "/settings";
  return "/";
});

function onMenuSelect(key: string) {
  router.push(key);
}
</script>

<template>
  <n-config-provider :locale="zhCN" :date-locale="dateZhCN" :theme-overrides="themeOverrides">
    <n-message-provider>
      <n-dialog-provider>
        <n-layout has-sider style="height: 100vh">
          <n-layout-sider
            bordered
            collapse-mode="width"
            :collapsed-width="64"
            :width="200"
            :collapsed="collapsed"
            show-trigger
            @collapse="collapsed = true"
            @expand="collapsed = false"
          >
            <div class="logo">{{ collapsed ? "体" : "体育智教" }}</div>
            <n-menu
              :collapsed="collapsed"
              :collapsed-width="64"
              :collapsed-icon-size="20"
              :options="menuOptions"
              :value="activeKey"
              :root-indent="12"
              :indent="12"
              :item-props="() => ({ style: { margin: '0', padding: '0 4px' } })"
              @update:value="onMenuSelect"
            />
          </n-layout-sider>
          <n-layout content-style="padding: 24px; overflow: auto">
            <!-- key=route.path:路由切换强制重建组件,防止"教学计划/总结"等共用组件残留上一页数据 -->
            <router-view :key="route.path" />
          </n-layout>
        </n-layout>
      </n-dialog-provider>
    </n-message-provider>
  </n-config-provider>
</template>

<style>
html,
body,
#app {
  margin: 0;
  padding: 0;
  height: 100%;
}

.logo {
  height: 56px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  font-size: 18px;
  color: #35705a;
  letter-spacing: 1px;
  white-space: nowrap;
  overflow: hidden;
}
</style>
