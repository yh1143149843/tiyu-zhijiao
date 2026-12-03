import { computed, reactive, ref, watch } from "vue";

export const accents = {
  green: { label: "松绿", light: "#2c6b55", dark: "#71c4a7" },
  blue: { label: "湖蓝", light: "#315aa4", dark: "#92b8ff" },
  plum: { label: "梅紫", light: "#774b91", dark: "#cea4e8" },
};
const defaults = { mode: "system", style: "soft", accent: "green" } as const;
let saved: Record<string, unknown> = {};
try { saved = JSON.parse(localStorage.getItem("tiyu.appearance") ?? "{}") ?? {}; } catch { /* use defaults */ }

export const appearance = reactive({
  fontSize: ([13, 14, 16, 18].includes(Number(saved.fontSize)) ? Number(saved.fontSize) : 14),
  fontColor: (["default", "high", "accent"].includes(String(saved.fontColor)) ? saved.fontColor : "default") as "default" | "high" | "accent",
  mode: (["system", "light", "dark"].includes(String(saved.mode)) ? saved.mode : defaults.mode) as "system" | "light" | "dark",
  style: (saved.style === "compact" ? "compact" : defaults.style) as "soft" | "compact",
  accent: (["green", "blue", "plum"].includes(String(saved.accent)) ? saved.accent : defaults.accent) as keyof typeof accents,
});
const system = matchMedia("(prefers-color-scheme: dark)");
const systemDark = ref(system.matches);
system.addEventListener("change", event => { systemDark.value = event.matches; });
export const isDark = computed(() => appearance.mode === "dark" || (appearance.mode === "system" && systemDark.value));
export const accentColor = computed(() => accents[appearance.accent][isDark.value ? "dark" : "light"]);
watch(appearance, () => localStorage.setItem("tiyu.appearance", JSON.stringify(appearance)));
watch([isDark, accentColor, () => appearance.style, () => appearance.fontSize, () => appearance.fontColor], ([dark, accent, style, fontSize, fontColor]) => {
  const root = document.documentElement;
  root.dataset.colorMode = dark ? "dark" : "light";
  root.dataset.visualStyle = style;
  root.dataset.fontColor = fontColor;
  root.style.setProperty("--ty-font-size", fontSize + "px");
  root.style.setProperty("--ty-accent", accent);
}, { immediate: true });
