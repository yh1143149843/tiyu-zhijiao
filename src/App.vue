<script setup lang="ts">
import TitleStrip from "./components/TitleStrip.vue";
import { computed, h, onMounted, ref } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  NConfigProvider,
  NMessageProvider,
  NDialogProvider,
  NLayout,
  NLayoutSider,
  NMenu,
  darkTheme,
  zhCN,
  dateZhCN,
  type MenuOption,
  type GlobalThemeOverrides,
} from "naive-ui";
import WorkbenchReminders from "./components/WorkbenchReminders.vue";
import UpdateButton from "./components/UpdateButton.vue";
import CaptureShortcuts from "./components/CaptureShortcuts.vue";
import { navigation, orderedNavigation, savedNavigationOrder, teacherUtilities } from "./utils/navigation";
import { accentColor, appearance, isDark } from "./stores/appearance";
import { cloudSession } from "./stores/cloudSession";
import { api } from "./api";

const router = useRouter();
const route = useRoute();
const collapsed = ref(false);

const themeOverrides = computed<GlobalThemeOverrides>(() => ({
  common: {
    fontSize: appearance.fontSize + "px",
    fontSizeMedium: appearance.fontSize + "px",
    textColor1: appearance.fontColor === "accent" ? accentColor.value : appearance.fontColor === "high" ? (isDark.value ? "#ffffff" : "#111111") : (isDark.value ? "#e5eee8" : "#22312d"),
    textColor2: appearance.fontColor === "accent" ? accentColor.value : appearance.fontColor === "high" ? (isDark.value ? "#ffffff" : "#111111") : (isDark.value ? "#e5eee8" : "#22312d"),
    primaryColor: accentColor.value,
    primaryColorHover: accentColor.value,
    primaryColorPressed: accentColor.value,
    primaryColorSuppl: accentColor.value,
    borderRadius: appearance.style === "compact" ? "5px" : "10px",
  },
  Card: { paddingSmall: appearance.style === "compact" ? "8px 10px" : "12px 14px" },
}));

const expandedGroups = ref(navigation.map(group => group.key));
const menuOptions = computed<MenuOption[]>(() => [
  { label: () => h("span", { class: "sidebar-home" }, "工作台"), key: "/" },
  ...orderedNavigation(savedNavigationOrder.value).map(group => ({
    label: () => h("span", { class: "sidebar-category" }, group.label), key: group.key, children: group.entries,
  })),
  { label: () => h("span", { class: "sidebar-category" }, "AI 助手"), key: "/ai-assistant" },
]);

onMounted(async () => {
  try { savedNavigationOrder.value = await api.getMenuOrder(); }
  catch (error) { console.error(error); }
});

const activeKey = computed(() => {
  const p = route.path;
  if (teacherUtilities.some(tool => tool.key === p)) return p;
  if (p.startsWith("/classes") || p.startsWith("/student")) return "/classes";
  if (p.startsWith("/scores")) return "/scores";
  if (p.startsWith("/large-unit")) return "/large-unit";
  if (p.startsWith("/teaching-plans")) return "/teaching-plans";
  if (p.startsWith("/teaching-summaries")) return "/teaching-summaries";
  if (p.startsWith("/electives")) return "/electives";
  if (p.startsWith("/teams")) return "/teams";
  if (p.startsWith("/analytics")) return "/analytics";
  if (p.startsWith("/ai-assistant")) return "/ai-assistant";
  if (p === "/national-standards" || p === "/materials" || p === "/cloud-sync") return p;
  if (p.startsWith("/tournament")) return "/tournament";
  if (p.startsWith("/ppt-master")) return "/ppt-master";
  if (p.startsWith("/image-gen")) return "/image-gen";
  if (p === "/avatar" || p === "/vidu") return "/avatar";
  if (p.startsWith("/sports-drawing")) return "/sports-drawing";
  if (p.startsWith("/convert")) return "/convert";
  if (p.startsWith("/settings")) return "/settings";
  return "/";
});

function onMenuSelect(key: string) {
  router.push(key);
}
</script>

<template>
  <n-config-provider :locale="zhCN" :date-locale="dateZhCN" :theme="isDark ? darkTheme : null" :theme-overrides="themeOverrides">
    <n-message-provider>
      <n-dialog-provider>
          <WorkbenchReminders /><TitleStrip />
        <n-layout has-sider style="height: calc(100vh - 36px)">
          <n-layout-sider
            bordered
            :native-scrollbar="false"
            collapse-mode="width"
            :collapsed-width="64"
            :width="200"
            :collapsed="collapsed"
            show-trigger
            @collapse="collapsed = true"
            @expand="collapsed = false"
          >
            <div class="sidebar">
            <div class="logo">{{ collapsed ? "体" : "体育智教" }}</div>
            <n-menu
              :collapsed="collapsed"
              :collapsed-width="64"
              :collapsed-icon-size="20"
              :options="menuOptions"
              v-model:expanded-keys="expandedGroups"
              :value="activeKey"
              :root-indent="12"
              :indent="12"
              :item-props="() => ({ style: { margin: '0', padding: '0 4px' } })"
              @update:value="onMenuSelect"
            />
            <CaptureShortcuts :collapsed="collapsed" />
            <div v-if="!collapsed" class="account-row"><router-link to="/cloud-sync" class="account-entry">{{ cloudSession ? "同步账号" : "登录账号" }}</router-link><UpdateButton /></div>
            <router-link to="/settings" class="settings-entry" :class="{ active: activeKey === '/settings' }" aria-label="设置" title="设置">
              <span class="settings-orb" aria-hidden="true">⚙</span>
              <span v-if="!collapsed">设置</span>
            </router-link>
            </div>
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

.sidebar { display: flex; flex-direction: column; height: calc(100vh - 36px); overflow: hidden; }
.sidebar .n-menu { min-height: 0; overflow-y: auto; }
.sidebar .n-menu { flex: 1; }
.account-row {display:flex;align-items:center;gap:3px;flex:none}
.account-entry { flex-shrink: 0; padding: 7px 16px; color: #35705a; }
.settings-entry { flex-shrink: 0; margin: 0 8px 8px; padding: 8px; display: flex; align-items: center; gap: 9px; color: #23463b; text-decoration: none; border-radius: 10px; }
.settings-entry:hover, .settings-entry.active { background: #e8f0eb; }
.settings-orb { display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; color: white; background: linear-gradient(135deg, #146750, #5552a1 60%, #a5416a); }
:root { color-scheme:light; --ty-surface:#fff; --ty-text:#22312d; --ty-border:#dce6df; --ty-weekend:#b33b41; --ty-tint:color-mix(in srgb,var(--ty-accent) 10%,var(--ty-surface)); }
:root[data-color-mode=dark] { color-scheme:dark; --ty-surface:#202522; --ty-text:#e5eee8; --ty-border:#3a4840; --ty-weekend:#ff9494; }
:root[data-font-color=high] { --ty-text:#111; }
:root[data-color-mode=dark][data-font-color=high] { --ty-text:#fff; }
:root[data-font-color=accent] { --ty-text:var(--ty-accent); }
#app { font-size:var(--ty-font-size,14px); }
:root[data-visual-style=compact] .workbench-grid { gap:8px; }
:root[data-color-mode=dark] .settings-entry { color:var(--ty-text); }
:root[data-color-mode=dark] .settings-entry:hover, :root[data-color-mode=dark] .settings-entry.active { background:var(--ty-tint); }
.sidebar-category, .sidebar-home { font-size: 1.04em; font-weight: 700; color: var(--ty-text) !important; }
.sidebar-home { font-size: 1.08em; }
.logo {
  flex-shrink: 0;
  height: 56px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  font-size: 20px;
  color: #35705a;
  letter-spacing: 1px;
  white-space: nowrap;
  overflow: hidden;
}
</style>
