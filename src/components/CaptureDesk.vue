<script setup lang="ts">
import {ref,computed} from "vue";
import {invoke} from "@tauri-apps/api/core";
import {NButton,NInput,NSpace,useDialog,useMessage} from "naive-ui";
defineEmits(["install"]);
const groups = [
  {
    "label": "截图",
    "items": [
      {
        "key": "RectangleRegion",
        "label": "自定义区域"
      },
      {
        "key": "ScrollingCapture",
        "label": "滚动长截图"
      },
      {
        "key": "PrintScreen",
        "label": "全屏截图"
      },
      {
        "key": "ActiveWindow",
        "label": "当前窗口"
      },
      {
        "key": "ActiveMonitor",
        "label": "当前显示器"
      },
      {
        "key": "CustomWindow",
        "label": "指定窗口"
      },
      {
        "key": "RectangleTransparent",
        "label": "透明区域"
      },
      {
        "key": "CustomRegion",
        "label": "固定区域"
      },
      {
        "key": "LastRegion",
        "label": "上次区域"
      },
      {
        "key": "AutoCapture",
        "label": "定时截图"
      },
      {
        "key": "StopAutoCapture",
        "label": "停止定时截图"
      }
    ]
  },
  {
    "label": "录屏",
    "items": [
      {
        "key": "ScreenRecorder",
        "label": "录制视频"
      },
      {
        "key": "ScreenRecorderGIF",
        "label": "录制GIF"
      },
      {
        "key": "ScreenRecorderActiveWindow",
        "label": "窗口录像"
      },
      {
        "key": "ScreenRecorderGIFActiveWindow",
        "label": "窗口GIF"
      },
      {
        "key": "ScreenRecorderCustomRegion",
        "label": "固定区域录像"
      },
      {
        "key": "ScreenRecorderGIFCustomRegion",
        "label": "固定区域GIF"
      },
      {
        "key": "PauseScreenRecording",
        "label": "暂停或继续"
      },
      {
        "key": "StopScreenRecording",
        "label": "完成录制"
      }
    ]
  },
  {
    "label": "图像处理",
    "items": [
      {
        "key": "ImageEditor",
        "label": "图像编辑器"
      },
      {
        "key": "PhotoEditor",
        "label": "照片编辑器"
      },
      {
        "key": "PixelEditor",
        "label": "像素编辑器"
      },
      {
        "key": "ImageBeautifier",
        "label": "图片美化"
      },
      {
        "key": "ImageEffects",
        "label": "图像效果"
      },
      {
        "key": "ImageViewer",
        "label": "查看图片"
      },
      {
        "key": "BackgroundRemover",
        "label": "移除背景"
      },
      {
        "key": "ImageComparer",
        "label": "图片对比"
      },
      {
        "key": "IconConverter",
        "label": "图标转换"
      },
      {
        "key": "ImageCombiner",
        "label": "拼接图片"
      },
      {
        "key": "ImageSplitter",
        "label": "分割图片"
      },
      {
        "key": "ImageResizer",
        "label": "调整尺寸"
      },
      {
        "key": "ImageConverter",
        "label": "转换格式"
      },
      {
        "key": "ImageWatermark",
        "label": "添加水印"
      },
      {
        "key": "ImageThumbnailer",
        "label": "图片缩略图"
      },
      {
        "key": "VideoConverter",
        "label": "视频转换"
      },
      {
        "key": "VideoTrimmer",
        "label": "视频剪辑"
      },
      {
        "key": "VideoThumbnailer",
        "label": "视频缩略图"
      },
      {
        "key": "AnimatedGifTrimmer",
        "label": "GIF剪辑"
      }
    ]
  },
  {
    "label": "识别与工具",
    "items": [
      {
        "key": "OCR",
        "label": "文字识别"
      },
      {
        "key": "QRCode",
        "label": "二维码"
      },
      {
        "key": "QRCodeDecodeFromScreen",
        "label": "屏幕扫码"
      },
      {
        "key": "QRCodeScanRegion",
        "label": "区域扫码"
      },
      {
        "key": "ColorPicker",
        "label": "调色板"
      },
      {
        "key": "ScreenColorPicker",
        "label": "屏幕取色"
      },
      {
        "key": "Ruler",
        "label": "屏幕标尺"
      },
      {
        "key": "ClassicRuler",
        "label": "经典标尺"
      },
      {
        "key": "MouseHighlighter",
        "label": "鼠标高亮"
      },
      {
        "key": "PinToScreenFromScreen",
        "label": "截图贴屏"
      },
      {
        "key": "PinToScreenFromClipboard",
        "label": "剪贴板贴屏"
      },
      {
        "key": "PinToScreenFromFile",
        "label": "文件贴屏"
      },
      {
        "key": "PinToScreenCloseAll",
        "label": "关闭全部贴图"
      },
      {
        "key": "ClipboardViewer",
        "label": "剪贴板查看"
      },
      {
        "key": "HashCheck",
        "label": "哈希校验"
      },
      {
        "key": "Metadata",
        "label": "元数据"
      },
      {
        "key": "IndexFolder",
        "label": "文件夹索引"
      },
      {
        "key": "MonitorTest",
        "label": "显示器测试"
      },
      {
        "key": "InspectWindow",
        "label": "窗口信息"
      },
      {
        "key": "NetworkMonitor",
        "label": "网络监视器"
      },
      {
        "key": "BorderlessWindow",
        "label": "无边框窗口"
      },
      {
        "key": "ActiveWindowTopMost",
        "label": "窗口置顶"
      }
    ]
  },
  {
    "label": "上传",
    "items": [
      {
        "key": "FileUpload",
        "label": "选择文件并上传"
      },
      {
        "key": "FolderUpload",
        "label": "上传文件夹"
      },
      {
        "key": "ClipboardUploadWithContentViewer",
        "label": "预览剪贴板并上传"
      },
      {
        "key": "UploadText",
        "label": "上传文本"
      },
      {
        "key": "UploadURL",
        "label": "上传网址"
      },
      {
        "key": "DragDropUpload",
        "label": "拖放上传"
      },
      {
        "key": "ShortenURL",
        "label": "缩短网址"
      },
      {
        "key": "StopUploads",
        "label": "停止上传"
      }
    ]
  },
  {
    "label": "历史与设置",
    "items": [
      {
        "key": "OpenScreenshotsFolder",
        "label": "截图文件夹"
      },
      {
        "key": "OpenHistory",
        "label": "历史"
      },
      {
        "key": "OpenImageHistory",
        "label": "图像历史记录"
      },
      {
        "key": "ToggleActionsToolbar",
        "label": "操作工具栏"
      },
      {
        "key": "ToggleTrayMenu",
        "label": "托盘菜单"
      },
      {
        "key": "OpenMainWindow",
        "label": "ShareX高级设置"
      }
    ]
  }
];
const dialog=useDialog();
const message=useMessage();
const query=ref("");
const workflow=ref("");
const recent=ref<string[]>(JSON.parse(localStorage.getItem("capture.recent") || "[]"));
const all=groups.flatMap(group=>group.items);
const last=computed(()=>recent.value.map(key=>all.find(item=>item.key===key)).filter(item=>!!item));
function execute(key:string){
  const action=async()=>{
    try {
      await invoke("sharex_capture",{mode:key,workflow:key==="workflow"?workflow.value.trim():null});
      if(key!=="workflow"){
        recent.value=[key,...recent.value.filter(id=>id!==key)].slice(0,5);
        localStorage.setItem("capture.recent",JSON.stringify(recent.value));
      }
    } catch(error){message.error(String(error))}
  };
  if(key==="workflow" || groups[4].items.some(i=>i.key===key && key!=="StopUploads")){
    dialog.warning({title:"确认执行",content:"此操作可能向 ShareX 已配置的目标发送内容。",positiveText:"继续",negativeText:"取消",onPositiveClick:action});
  } else void action();
}
</script>
<template>
<n-space align="center"><n-input v-model:value="query" clearable placeholder="搜索截图、录屏、OCR 等工具" style="width:280px"/><n-button @click="$emit('install')">安装 ShareX</n-button></n-space>
<p>区域截图 Ctrl+Shift+R　长截图 Ctrl+Shift+L　全屏 Ctrl+Shift+F</p>
<section v-if="last.length && !query"><h3>最近使用</h3><n-space><n-button v-for="item in last" :key="item.key" secondary type="primary" @click="execute(item.key)">{{item.label}}</n-button></n-space></section>
<section v-for="group in groups" :key="group.label" v-show="group.items.some(i=>(i.label+i.key+group.label).toLowerCase().includes(query.toLowerCase()))">
<h3>{{group.label}}</h3>
<div class="actions"><n-button v-for="item in group.items.filter(i=>(i.label+i.key+group.label).toLowerCase().includes(query.toLowerCase()))" :key="item.key" @click="execute(item.key)">{{item.label}}</n-button></div>
</section>
<section><h3>工作流</h3><n-space><n-input v-model:value="workflow" placeholder="已配置的工作流名称"/><n-button :disabled="!workflow.trim()" @click="execute('workflow')">运行工作流</n-button></n-space>
<p>捕获后任务、上传后任务、上传目标及全局热键沿用 ShareX 配置。</p></section>
</template>
<style scoped>
section{border:1px solid var(--ty-border);border-radius:12px;padding:16px;margin:12px 0}
h3{margin:0 0 12px}.actions{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:8px}p{opacity:.78}
</style>