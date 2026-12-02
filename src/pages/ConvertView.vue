<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import {
  NAlert,
  NButton,
  NCard,
  NInput,
  NInputNumber,
  NModal,
  NSelect,
  NSpace,
  NTag,
  useMessage,
} from "naive-ui";
import { invoke } from "@tauri-apps/api/core";
import { api } from "../api";
import { PDFDocument } from "pdf-lib";
import { useFileDrop, type DropPayload } from "../composables/useFileDrop";

const message = useMessage();

// ---------- 工具 ----------
function baseName(p: string): string {
  const n = p.split(/[\\/]/).pop() ?? p;
  return n.replace(/\.[^.]+$/, "");
}
function extOf(p: string): string {
  return (p.split(".").pop() ?? "").toLowerCase();
}
function base64ToU8(b64: string): Uint8Array {
  const bin = atob(b64);
  const arr = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
  return arr;
}
async function readBytes(path: string): Promise<Uint8Array> {
  return base64ToU8(await api.readFileBase64(path));
}
async function loadImageFromPath(path: string): Promise<HTMLImageElement> {
  const b64 = await api.readFileBase64(path);
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error("图片读取失败"));
    img.src = `data:image/*;base64,${b64}`;
  });
}
function canvasToBytes(canvas: HTMLCanvasElement, mime: string, quality?: number): Promise<Uint8Array> {
  return new Promise((resolve, reject) => {
    canvas.toBlob(
      (blob) => {
        if (!blob) return reject(new Error("编码失败"));
        blob.arrayBuffer().then((ab) => resolve(new Uint8Array(ab)));
      },
      mime,
      quality
    );
  });
}
const IMG_EXTS = ["jpg", "jpeg", "png", "webp", "gif", "bmp"];

// ---------- 拖入 / 选择 ----------
const dragOver = ref(false);
const files = ref<string[]>([]);
const showDlg = ref(false);
const busy = ref(false);

function classify() {
  const images = files.value.filter((p) => IMG_EXTS.includes(extOf(p)));
  const pdfs = files.value.filter((p) => extOf(p) === "pdf");
  const docs = files.value.filter((p) => ["docx", "doc", "odt", "txt"].includes(extOf(p)));
  const sheets = files.value.filter((p) => ["xlsx", "xls", "ods"].includes(extOf(p)));
  const slides = files.value.filter((p) => ["pptx", "ppt", "odp"].includes(extOf(p)));
  const others = files.value.filter(
    (p) => !IMG_EXTS.includes(extOf(p)) && !pdfs.includes(p) && !docs.includes(p) && !sheets.includes(p) && !slides.includes(p)
  );
  return { images, pdfs, docs, sheets, slides, others };
}
const resultFolder = ref("");
async function convertDocuments(paths: string[], kind: string) {
  busy.value = true;
  resultFolder.value = "";
  try {
    const folder = await invoke<string | null>("convert_documents", { sources: paths, kind });
    if (folder) { resultFolder.value = folder; message.success("转换完成"); }
  } catch (e) { message.error(String(e), { duration: 8000 }); }
  finally { busy.value = false; }
}

const groups = computed(() => classify());

function openDlg(paths: string[]) {
  if (!paths?.length) return;
  files.value = [...new Set(paths)];
  showDlg.value = true;
}

async function pickFiles() {
  const paths = await api.pickAnyFiles(true, "选择需要转换的文件(可多选)");
  if (paths?.length) openDlg(paths);
}

// ---------- 拖放监听 ----------
onMounted(() => {
  unDrop = useFileDrop((ev: DropPayload) => {
    if (ev.type === "enter" || ev.type === "over") dragOver.value = true;
    else if (ev.type === "leave") dragOver.value = false;
    else if (ev.type === "drop") {
      dragOver.value = false;
      openDlg(ev.paths ?? []);
    }
  });
});
let unDrop: (() => void) | undefined;
onUnmounted(() => unDrop?.());

// ---------- 图片:格式转换 ----------
const imgTargetFmt = ref("png");
async function doImgConvert() {
  const list = groups.value.images;
  if (!list.length) return message.warning("没有图片文件");
  busy.value = true;
  try {
    const mimeMap: Record<string, string> = {
      jpg: "image/jpeg",
      png: "image/png",
      webp: "image/webp",
      bmp: "image/bmp",
    };
    const mime = mimeMap[imgTargetFmt.value] ?? "image/png";
    for (const p of list) {
      const img = await loadImageFromPath(p);
      const canvas = document.createElement("canvas");
      canvas.width = img.naturalWidth;
      canvas.height = img.naturalHeight;
      canvas.getContext("2d")!.drawImage(img, 0, 0);
      const bytes = await canvasToBytes(canvas, mime);
      await api.saveBinaryFile(Array.from(bytes), `${baseName(p)}.${imgTargetFmt.value}`);
    }
    message.success(`已转换 ${list.length} 张并逐张保存`);
    showDlg.value = false;
  } catch (e) {
    message.error(String(e));
  } finally {
    busy.value = false;
  }
}

// ---------- 图片:压缩 ----------
const compressQuality = ref(70);
async function doCompress() {
  const list = groups.value.images;
  if (!list.length) return message.warning("没有图片文件");
  busy.value = true;
  try {
    for (const p of list) {
      const img = await loadImageFromPath(p);
      const canvas = document.createElement("canvas");
      canvas.width = img.naturalWidth;
      canvas.height = img.naturalHeight;
      canvas.getContext("2d")!.drawImage(img, 0, 0);
      const bytes = await canvasToBytes(canvas, "image/jpeg", compressQuality.value / 100);
      await api.saveBinaryFile(Array.from(bytes), `${baseName(p)}_压缩.jpg`);
    }
    message.success(`已压缩 ${list.length} 张并逐张保存`);
    showDlg.value = false;
  } catch (e) {
    message.error(String(e));
  } finally {
    busy.value = false;
  }
}

// ---------- 图片:合成 PDF ----------
async function doImgToPdf() {
  const list = groups.value.images;
  if (!list.length) return message.warning("没有图片文件");
  busy.value = true;
  try {
    const doc = await PDFDocument.create();
    for (const p of list) {
      const bytes = await readBytes(p);
      const img = extOf(p) === "png" ? await doc.embedPng(bytes) : await doc.embedJpg(bytes);
      const page = doc.addPage([img.width, img.height]);
      page.drawImage(img, { x: 0, y: 0, width: img.width, height: img.height });
    }
    const out = await doc.save();
    await api.saveBinaryFile(Array.from(out), "图片合成.pdf");
    message.success(`已合成 PDF(${list.length} 页)`);
    showDlg.value = false;
  } catch (e) {
    message.error(String(e));
  } finally {
    busy.value = false;
  }
}

// ---------- PDF:合并 ----------
async function doPdfMerge() {
  const list = groups.value.pdfs;
  if (list.length < 2) return message.warning("合并需要至少 2 个 PDF");
  busy.value = true;
  try {
    const out = await PDFDocument.create();
    for (const p of list) {
      const src = await PDFDocument.load(await readBytes(p));
      const pages = await out.copyPages(src, src.getPageIndices());
      pages.forEach((pg) => out.addPage(pg));
    }
    const result = await out.save();
    await api.saveBinaryFile(Array.from(result), "合并.pdf");
    message.success(`已合并 ${list.length} 个 PDF`);
    showDlg.value = false;
  } catch (e) {
    message.error(String(e));
  } finally {
    busy.value = false;
  }
}

// ---------- PDF:提取页 ----------
const splitRange = ref("1-3");
async function doPdfSplit() {
  const list = groups.value.pdfs;
  if (!list.length) return message.warning("没有 PDF 文件");
  const range = splitRange.value.trim();
  if (!range) return message.warning("请输入页码范围,如 1-3 或 2,5-7");
  busy.value = true;
  try {
    const src = await PDFDocument.load(await readBytes(list[0]));
    const wanted = new Set<number>();
    for (const part of range.split(",")) {
      const t = part.trim();
      if (!t) continue;
      if (t.includes("-")) {
        const [a, b] = t.split("-").map((x) => parseInt(x.trim(), 10));
        for (let i = Math.min(a, b); i <= Math.max(a, b); i++) wanted.add(i);
      } else {
        wanted.add(parseInt(t, 10));
      }
    }
    const indices = [...wanted]
      .filter((n) => n >= 1 && n <= src.getPageCount())
      .map((n) => n - 1);
    if (!indices.length) {
      message.error("页码范围不在有效范围内");
      return;
    }
    const out = await PDFDocument.create();
    const pages = await out.copyPages(src, indices);
    pages.forEach((pg) => out.addPage(pg));
    const result = await out.save();
    await api.saveBinaryFile(Array.from(result), `${baseName(list[0])}_提取页.pdf`);
    message.success(`已提取 ${indices.length} 页`);
    showDlg.value = false;
  } catch (e) {
    message.error(String(e));
  } finally {
    busy.value = false;
  }
}

// ---------- Word/文本:提取文字 ----------
async function doExtractText(fmt: "txt" | "md") {
  const list = groups.value.docs;
  if (!list.length) return message.warning("没有 Word/文本文件");
  busy.value = true;
  try {
    const parts: string[] = [];
    for (const p of list) {
      try {
        const t = await api.parseTextFile(p);
        parts.push(`===== ${baseName(p)} =====\n${t}`);
      } catch (e) {
        parts.push(`===== ${baseName(p)} =====\n(读取失败:${String(e)})`);
      }
    }
    const text = parts.join("\n\n");
    const s = await api.saveTextFile(text, `提取文字.${fmt}`);
    message.success(s);
    showDlg.value = false;
  } catch (e) {
    const msg = String(e);
    msg.includes("取消") ? message.info("已取消") : message.error(msg);
  } finally {
    busy.value = false;
  }
}

// ---------- Excel:转 CSV ----------
async function doExcelToCsv() {
  const list = groups.value.sheets;
  if (!list.length) return message.warning("没有 Excel 文件");
  busy.value = true;
  try {
    const s = await api.xlsxToCsv(list[0]);
    message.success(s);
    showDlg.value = false;
  } catch (e) {
    message.error(String(e));
  } finally {
    busy.value = false;
  }
}

// ---------- 引擎检测(说明区) ----------
const engines = ref<{ soffice: boolean; wps: boolean; ffmpeg: boolean } | null>(null);
onMounted(async () => {
  try {
    engines.value = await api.detectEngines();
  } catch {
    engines.value = null;
  }
});
</script>

<template>
  <div style="max-width: 1000px">
    <!-- 主拖放区 -->
    <div
      :style="{
        border: dragOver ? '2px dashed #18a058' : '2px dashed #c9cdd4',
        background: dragOver ? '#f6fff9' : '#fafafa',
        borderRadius: '12px',
        padding: '48px 20px',
        textAlign: 'center',
        transition: 'all .2s',
        cursor: 'pointer',
        marginBottom: '14px',
      }"
      @click="pickFiles"
    >
      <div style="font-size: 20px">📄</div>
      <div style="font-weight: 600; color: #333; margin-top: 6px">
        {{ dragOver ? "松开鼠标,即可添加文件" : "将文件直接拖到这里,或点击选择文件" }}
      </div>
      <div style="color: #5f6670; font-size: 12px; margin-top: 8px">
        支持 PDF、Word、Excel、PPT、常见图片和文本 · 可拖入多个文件
      </div>
      <div style="margin-top: 12px">
        <n-button type="primary" size="small">选择文件…</n-button>
      </div>
    </div>

    <n-alert type="info" :show-icon="true" style="margin-bottom: 14px">
      放入文件后,会自动识别文件类型并弹出可转换的格式,<b>由你手动确认</b>后再开始转换;转换结果逐份弹出保存位置。
    </n-alert>

    <!-- 转换确认弹窗 -->
    <n-modal
      v-model:show="showDlg"
      preset="card"
      title="转换确认"
      style="width: 640px; max-width: 92vw"
      :mask-closable="false"
    >
      <div style="margin-bottom: 12px">
        <span style="font-weight: 600">已添加 {{ files.length }} 个文件:</span>
        <n-space wrap style="margin-top: 6px">
          <n-tag v-for="f in files" :key="f" size="small" bordered>{{ baseName(f) }}.{{ extOf(f) }}</n-tag>
        </n-space>
      </div>

      <!-- 图片组 -->
      <n-card v-if="groups.images.length" title="图片(可格式转换 / 压缩 / 合成 PDF)" size="small" style="margin-bottom: 10px">
        <n-space wrap>
          <n-select
            v-model:value="imgTargetFmt"
            style="width: 130px"
            :options="[
              { label: '转 JPG', value: 'jpg' },
              { label: '转 PNG', value: 'png' },
              { label: '转 WebP', value: 'webp' },
              { label: '转 BMP', value: 'bmp' },
            ]"
          />
          <n-button type="primary" :loading="busy" @click="doImgConvert">转换格式</n-button>
          <n-input-number v-model:value="compressQuality" :min="10" :max="95" style="width: 110px" />
          <n-button :loading="busy" @click="doCompress">压缩为 JPG(质量%)</n-button>
          <n-button :loading="busy" @click="doImgToPdf">合成 PDF({{ groups.images.length }} 页)</n-button>
        </n-space>
      </n-card>

      <!-- PDF 组 -->
      <n-card v-if="groups.pdfs.length" title="PDF" size="small" style="margin-bottom: 10px">
        <n-space wrap>
          <n-button :loading="busy" @click="convertDocuments(groups.pdfs, 'docx')">转 Word</n-button>
          <n-button :loading="busy" @click="convertDocuments(groups.pdfs, 'xlsx')">转 Excel</n-button>
          <n-button :loading="busy" @click="convertDocuments(groups.pdfs, 'pptx')">转 PPT</n-button>
          <n-button :loading="busy" @click="convertDocuments(groups.pdfs, 'png')">转 PNG 图片</n-button>
          <template v-if="groups.pdfs.length >= 2">
            <n-button type="primary" :loading="busy" @click="doPdfMerge">合并 {{ groups.pdfs.length }} 个 PDF</n-button>
          </template>
          <n-input v-model:value="splitRange" placeholder="提取页,如 1-3 或 2,5-7" style="width: 150px" />
          <n-button :loading="busy" @click="doPdfSplit">提取指定页</n-button>
        </n-space>
        <small>Word 提取可编辑文字，扫描页保留图片。Excel 按页提取可识别表格。PPT 每页生成一张保留原版式的幻灯片。</small>
      </n-card>

      <!-- 文档组 -->
      <n-card v-if="groups.docs.length" title="Word / 文本(提取纯文字)" size="small" style="margin-bottom: 10px">
        <n-space wrap>
          <n-button :loading="busy" @click="convertDocuments(groups.docs.filter(p => extOf(p) !== 'txt'), 'pdf')">转 PDF</n-button>
          <n-button type="primary" :loading="busy" @click="doExtractText('txt')">提取并保存为 TXT</n-button>
          <n-button :loading="busy" @click="doExtractText('md')">提取并保存为 Markdown</n-button>
        </n-space>
      </n-card>

      <!-- 表格组 -->
      <n-card v-if="groups.sheets.length" title="Excel(转 CSV 存档/导入)" size="small" style="margin-bottom: 10px">
        <n-space wrap>
          <n-button :loading="busy" @click="convertDocuments(groups.sheets, 'pdf')">转 PDF</n-button>
          <n-button type="primary" :loading="busy" @click="doExcelToCsv">转 CSV(取第一个工作表)</n-button>
        </n-space>
      </n-card>

      <!-- 其他 -->
      <n-card v-if="groups.slides.length" title="PPT" size="small" style="margin-bottom:10px">
        <n-button :loading="busy" @click="convertDocuments(groups.slides, 'pdf')">转 PDF</n-button>
      </n-card>
      <n-alert v-if="resultFolder" type="success" style="margin-bottom:10px">
        {{ resultFolder }}
        <n-button text @click="api.openLocalFile(resultFolder).catch(e => message.error(String(e)))">打开输出文件夹</n-button>
      </n-alert>
      <n-alert v-if="groups.others.length" type="warning" style="margin-bottom: 10px">
        暂不支持:{{ groups.others.map((f) => baseName(f) + "." + extOf(f)).join("、") }}。
      </n-alert>

      <n-button quaternary @click="showDlg = false">取消</n-button>
    </n-modal>

    <!-- 引擎说明 -->
    <n-card title="说明:哪些格式需要外部工具" size="small">
      <n-space wrap>
        <template v-if="engines">
          <n-tag v-if="engines.soffice" type="success" bordered>LibreOffice 已安装</n-tag>
          <n-tag v-else type="warning" bordered>LibreOffice 未安装</n-tag>
          <n-tag v-if="engines.wps" type="success" bordered>WPS 已安装</n-tag>
          <n-tag v-else type="warning" bordered>WPS 未安装</n-tag>
          <n-tag v-if="engines.ffmpeg" type="success" bordered>ffmpeg 已安装(音视频)</n-tag>
          <n-tag v-else type="warning" bordered>ffmpeg 未安装</n-tag>
        </template>
        <n-tag v-else bordered>检测中…</n-tag>
      </n-space>
      <div style="color: #5f6670; font-size: 12px; margin-top: 10px; line-height: 1.7">
        · 图片互转、压缩、合成 PDF、PDF 合并/提取页、Word 提取文字、Excel 转 CSV —— 无需任何外部工具,直接可用。<br />
        · Word、Excel、PPT 转 PDF 使用本机 LibreOffice、Microsoft Office 或 WPS。PDF 转 Word、Excel、PPT 和 PNG 使用本机 PDF 工具。<br />
        · 音视频格式互转 —— 需 ffmpeg(免费)。OCR 图片文字识别需联网工具。<br />
        · 以上工具未安装时对应功能不显示/不可用,应用<b>不会自动下载安装</b>。
      </div>
    </n-card>
  </div>
</template>
