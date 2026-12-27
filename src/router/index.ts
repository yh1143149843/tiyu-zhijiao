import { teacherUtilities } from "../utils/navigation";
import CloudSyncView from "../pages/CloudSyncView.vue";
import NationalStandardsView from "../pages/NationalStandardsView.vue";
import MaterialsView from "../pages/MaterialsView.vue";
import { createRouter, createWebHashHistory } from "vue-router";
import HomeView from "../pages/HomeView.vue";
import ClassListView from "../pages/ClassListView.vue";
import ClassDetailView from "../pages/ClassDetailView.vue";
import StudentDetailView from "../pages/StudentDetailView.vue";
import ScoresView from "../pages/ScoresView.vue";
import SettingsView from "../pages/SettingsView.vue";
import TeachingDocsView from "../pages/TeachingDocsView.vue";
import LargeUnitView from "../pages/LargeUnitView.vue";
import TournamentView from "../pages/TournamentView.vue";
import SportsDrawingView from "../pages/SportsDrawingView.vue";
import AIChatView from "../pages/AIChatView.vue";
import ConvertView from "../pages/ConvertView.vue";
import PlaceholderView from "../pages/PlaceholderView.vue";

// 桌面应用使用 hash 路由,打包后无需服务器配置
const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    { path: "/", component: HomeView },
    { path: "/classes", component: ClassListView },
    { path: "/classes/:id", component: ClassDetailView },
    { path: "/student/:id", component: StudentDetailView },
    { path: "/scores", component: ScoresView },
    { path: "/large-unit", component: LargeUnitView },
    { path: "/teaching-plans", component: TeachingDocsView, props: { kind: "plan", title: "教学计划" } },
    { path: "/teaching-summaries", component: TeachingDocsView, props: { kind: "summary", title: "教学总结" } },
    { path: "/teacher-profile", redirect: { path: "/settings", query: { tab: "profile" } } },
    { path: "/schedule", redirect: "/" },
    { path: "/ai-assistant", component: AIChatView },
    { path: "/national-standards", component: NationalStandardsView },
    { path: "/cloud-sync", component: CloudSyncView },
    { path: "/login", redirect: "/cloud-sync" },
    { path: "/materials", component: MaterialsView },
    { path: "/tournament", component: TournamentView },
    { path: "/ppt-master", component: () => import("../pages/PptMasterView.vue") },
    { path: "/extensions", component: () => import("../pages/ExtensionsView.vue") },
    { path: "/image-gen", component: () => import("../pages/ImageGenView.vue") },
    { path: "/avatar", alias: "/vidu", component: () => import("../pages/LocalAvatarView.vue") },
    { path: "/sports-drawing", component: SportsDrawingView },
    ...teacherUtilities.map(item => ({
      path: item.key,
      component: () => import("../pages/TeacherUtilityView.vue"),
      props: { kind: item.kind, title: item.label },
    })),
    { path: "/convert", component: ConvertView },
    { path: "/electives", component: () => import("../pages/SportsGroup.vue"), props: {team:false} },
    { path: "/teams", component: () => import("../pages/SportsGroup.vue"), props: {team:true} },
    {
      path: "/analytics",
      component: PlaceholderView,
      props: { title: "数据中心", desc: "班级对比与简单报表,规划中,后续版本开放" },
    },
    { path: "/settings", component: SettingsView },
  ],
});

export default router;
