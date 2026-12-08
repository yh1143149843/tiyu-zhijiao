import { ref } from "vue";

export const navigation = [
  { key: "teaching", label: "教学工作", entries: [
    { key: "/materials", label: "备课资料" },
    { key: "/large-unit", label: "体育大单元教学设计" },
    { key: "/teaching-plans", label: "教学计划" },
    { key: "/teaching-summaries", label: "教学总结" },
    { key: "/electives", label: "扬长课" },
    { key: "/teams", label: "训练队" },
  ] },
  { key: "records", label: "班级与体测", entries: [
    { key: "/classes", label: "我的班级" },
    { key: "/scores", label: "成绩记录" },
    { key: "/national-standards", label: "国家体育标准" },
    { key: "/analytics", label: "数据中心" },
  ] },
  { key: "tools", label: "教师工具", entries: [
    { key: "/ppt-master", label: "PPT Master" },
    { key: "/image-gen", label: "AI 生图" },
    { key: "/sports-drawing", label: "体育绘图" },
    { key: "/tournament", label: "赛事编排" },
    { key: "/convert", label: "文档转换" },
    { key: "/cloud-sync", label: "联网同步" },
  ] },
];

export const savedNavigationOrder = ref<string[]>([]);

export function orderedNavigation(order: string[]) {
  const rank = new Map(order.map((key, index) => [key.startsWith("/") ? key : "/" + key, index]));
  return navigation.map(group => ({
    ...group,
    entries: [...group.entries].sort((a, b) =>
      (rank.get(a.key) ?? Infinity) - (rank.get(b.key) ?? Infinity)
    ),
  }));
}
