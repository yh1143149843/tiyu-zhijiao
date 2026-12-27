# 体育智教 0.6.4

## Windows 安装

先下载 [主程序](https://github.com/yh1143149843/tiyu-zhijiao/releases/download/v0.6.4/TiyuZhijiao-0.6.4-windows-x64-setup.exe)，保存工作、关闭旧版后覆盖安装。建议先在设置中备份。主程序不包含大型模型。已有离线对话模型继续保留。日常更新仅下载主程序安装包，扩展单独维护。

在「教师工具 → 扩展中心」点击下载并安装，也可以从 v0.6.4 手动安装后重新检测。

- avatar-1 包含 MPFB 和 Rhubarb，需 WebGL 2。高阶 LatentSync 环境另配。
- image-1 包含 stable-diffusion.cpp Windows Vulkan x64 引擎。使用前请阅读 [模型许可](https://huggingface.co/Comfy-Org/stable-diffusion-1.5)，安装时另下载约 2 GB，失败可重试。若无法访问 Hugging Face，可将已取得的 v1-5-pruned-emaonly-fp16.safetensors 放到 %LOCALAPPDATA%\TiyuZhijiao\sd\sd15.safetensors 后重新运行安装包，程序会校验。亦可接入已有 ComfyUI。
- 扩展构建使用 scripts/extension.nsi，指定 OUTPUT、ENGINE，数字人另指定 AVATAR。生图引擎来自 leejet/stable-diffusion.cpp 的 sd-master-22b3fe8-bin-win-vulkan-x64.zip，数字人使用 Rhubarb 1.14.0。重新发布扩展时需同步更新 extensions.rs 中的版本地址与 SHA256。



面向中小学体育教师的 Windows 离线工作台。支持导入周课表、管理班级名单、录入体测成绩、查询标准和浏览原创备课资源。

## 下载与手机入口

- [Windows x64 安装包](https://github.com/yh1143149843/tiyu-zhijiao/releases/latest)
- [手机端 · 安卓 / iPhone](https://yh1143149843.github.io/tiyu-zhijiao/) · 首次联网打开，显示「离线可用」后即可断网使用。

手机端可添加到主屏幕。工作台支持查课表、管理班级名单、录入原始成绩、按年级查询国家体育标准，以及查阅教学设计、翻阅课件和学习任务单。教学计划和教学总结可以离线新建、编辑、搜索和按年月归档。数据保留在当前手机，可用手机端 JSON 手动备份或迁移到另一台设备。Android 也可从 Release 下载 APK，iPhone 可用以上网页入口。

## 联网同步

两端支持自行配置 Supabase 项目。首次设置时，在由你管理的项目 SQL Editor 运行 [基础同步 SQL](sync/supabase.sql) 和 [教学文档同步 SQL](supabase/migrations/20261202163228_teaching_snapshots.sql)，然后在 Authentication 创建账号。已配置基础同步的项目只需应用一次教学文档同步 SQL。两端填同一项目的 HTTPS 地址和公开密钥，用同一个账号登录。Windows 请打开「联网同步」，手机请打开「设置 → 联网同步」。

先在电脑上传快照，再在手机检查并下载。手机录入后上传，电脑再检查并下载。同步覆盖课表、班级、在班名单及跳绳、50 米跑、坐位体前屈、立定跳远、肺活量、仰卧起坐的原始成绩。同步项目需单独启用。上传会替换云端快照，Windows 下载按已有编号合并记录，手机下载会替换本机同类数据。快照冲突会要求重新读取。不同教师请使用不同账号。

两端升级到 0.3.0 后，用「上传教学文档」和「下载教学文档」同步计划与总结。标题、年月、正文和删除记录按每篇的最近保存时间合并，电脑上的附件保留在电脑端。请保持两端设备的系统时间准确。

不要将数据库密码、service_role 或 sb_secret 密钥填入客户端。安装包和源码均不预置真实数据。

## 安装与试用

1. 在 Windows 10/11 x64 上运行 Release 提供的 `TiyuZhijiao-0.6.0-windows-x64-setup.exe`，完成后从开始菜单打开「体育智教」。
2. 打开「我的课表 → 导入课表」，选择安装目录的 `demo/weekly-schedule.csv`。
3. 在「我的班级」创建「演示二年级一班」。手动添加学号 D001、D002 的演示学生，选择相应性别。在「成绩记录」选择对应班级和跳绳项目，参考 `demo/scores.csv` 录入成绩。

安装包未签名。安装前可用 PowerShell 的 `Get-FileHash -Algorithm SHA256` 对照 Release 附件校验。电脑需要 Microsoft Edge WebView2 Runtime。Windows 11 通常已预装，缺失时从 [微软官方下载页](https://developer.microsoft.com/microsoft-edge/webview2/) 安装 Evergreen Runtime。

## 离线功能与可选组件

课表、班级、体测、标准表和备课资料可离线使用。联网查询仍需要网络。离线对话可用 tools/install_local_ai.ps1 配置。PDF 转 Word、Excel、PPT 或 PNG 需要 Python 和 `tools/install_document_tools.ps1` 安装的本机组件。Office 转 PDF 用 LibreOffice 或已安装的 Office/WPS。

## 升级与备份

退出体育智教后，运行新版安装包并安装到同一位置。数据位于 `%APPDATA%\com.tiyu.zhijiao`，与程序安装目录分开。卸载程序会保留数据。

升级前，关闭程序后复制整个数据目录到你控制的位置，包含数据库和附件。设置里的 JSON 导出只覆盖班级、学生、项目和部分成绩字段，完整备份用整个数据目录。

## 从源码构建

在 Windows x64 安装 Node.js、Rust、Microsoft C++ Build Tools 与 Windows SDK，然后运行 `npm ci` 和 `npm run build`。从项目根目录运行 `npx tauri build --bundles nsis` 可构建 Tauri 安装包。首发包使用当前用户安装目录并保留原 Tauri 应用标识。

## 许可

项目原创源码采用 MIT。依赖、Microsoft Edge WebView2 Loader 和可选 AI 组件适用各自的许可。演示数据均为虚构。公开仓库仅用于共享代码和演示资料，个人课表、数据库与凭据应保存在本地。

### 课件、图书与本机生图

- PPTX 普通导出和淡入切换可在 Windows 版离线完成，导出的文字和形状可编辑。
- 图书查询联网使用古腾堡官方目录，包含精选书目和简繁体匹配。阅读和下载由官方网页提供。
旧版说明：- AI 生图需要本机 ComfyUI 和兼容模型。NVIDIA x64 Windows 可使用源码中的 `scripts/install_local_image_ai.ps1`（安装包中位于 `tools`），下载过程支持续传并核对 SHA256。下载完成后，在「教师工具 → AI 生图」启动引擎。便携版和模型需另行下载。

## Windows 0.6.2 教师工具

- 快速截图支持嵌入和分离 ShareX 主窗口。请使用相同的普通用户权限运行两款程序。截图快捷键仅在体育智教前台使用 Ctrl+Shift+R、L、F。
- 音视频格式转换可提取视频音轨，设置起止秒数、音量并预览最多 20 秒。需要含音轨的源文件。
- ShareX 和 FFmpeg 为独立程序，安装包不含这两款软件。对应页面提供安装按钮，需联网并使用 Windows 应用安装程序（winget）。也可自行安装 ShareX 和 FFmpeg 并将 ffmpeg.exe 加入 PATH。
- 人声喊拍依赖系统中文语音。节拍器可调速度、拍号、音色与细分。
- 图书查询联网访问古登堡和开放图书馆。开放图书馆的部分书目仅提供出版信息。
- 赛事描述示例为“参赛队伍：甲校、乙校、丙校、丁校；双循环；2026-12-15 09:00；每场30分钟；2块场地”。按分号分隔参数。

## Windows 0.6.3 更新与数字人

首次从 0.6.2 或更早版本升级需手动安装。此后请先保存工作，再点击左下角“登录账号”右边的“更新”。应用检查 yh1143149843/tiyu-zhijiao 的最新正式 Release，校验 GitHub 提供的 SHA-256 和文件大小后静默安装并重启。提交源码不会触发升级。发布时将 Cargo、Tauri 和 scripts/windows-setup.nsi 的版本号一并递增，使用 vX.Y.Z 标签，上传 TiyuZhijiao-X.Y.Z-windows-x64-setup.exe（不超过 512 MiB），设为最新正式版。后续安装包须保留 /UPDATEPID 和 /D 参数支持。

旧版说明：数字人使用 public/mpfb.glb 和本地 Rhubarb。构建时从 [Rhubarb 1.14.0](https://github.com/DanielSWolf/rhubarb-lip-sync/releases/tag/v1.14.0) 获取 Windows ZIP，核对 SHA-256 为 62fa416a8d5e382a3828ee4bef358ce520d0b4cabdeaea75a7ac266d098d1fe3。将解压后的 rhubarb.exe、LICENSE.md、完整 res 目录放在 NSIS 的 PAYLOAD 目录下的 rhubarb 子目录中，与主程序及 WebView2Loader.dll 一同打包。3D 角色依赖 WebGL 2，中文使用通用语音分析，可在生成前微调口型提前量。
