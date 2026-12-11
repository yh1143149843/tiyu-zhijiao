# 体育智教 0.6.1

面向中小学体育教师的 Windows 离线工作台。支持导入周课表、管理班级名单、录入体测成绩、查询标准和浏览原创备课资源。

## 下载与手机入口

- [Windows x64 安装包](https://github.com/yh1143149843/tiyu-zhijiao/releases/latest) · [Android APK](https://github.com/yh1143149843/tiyu-zhijiao/releases/tag/v0.6.0)
- [手机端 · 安卓 / iPhone](https://yh1143149843.github.io/tiyu-zhijiao/) · 首次联网打开，显示「离线可用」后即可断网使用。

手机端可添加到主屏幕。工作台支持查课表、管理班级名单、录入原始成绩、按年级查询国家体育标准，以及查阅教学设计、翻阅课件和学习任务单。教学计划和教学总结可以离线新建、编辑、搜索和按年月归档。数据保留在当前手机，可用手机端 JSON 手动备份或迁移到另一台设备。Android 也可从 Release 下载 APK，iPhone 可用以上网页入口。

## 联网同步

两端支持自行配置 Supabase 项目。首次设置时，在由你管理的项目 SQL Editor 运行 [基础同步 SQL](sync/supabase.sql) 和 [教学文档同步 SQL](supabase/migrations/20261202163228_teaching_snapshots.sql)，然后在 Authentication 创建账号。已配置基础同步的项目只需应用一次教学文档同步 SQL。两端填同一项目的 HTTPS 地址和公开密钥，用同一个账号登录。Windows 请打开「联网同步」，手机请打开「设置 → 联网同步」。

先在电脑上传快照，再在手机检查并下载。手机录入后上传，电脑再检查并下载。同步覆盖课表、班级、在班名单及跳绳、50 米跑、坐位体前屈、立定跳远、肺活量、仰卧起坐的原始成绩。同步项目需单独启用。上传会替换云端快照，Windows 下载按已有编号合并记录，手机下载会替换本机同类数据。快照冲突会要求重新读取。不同教师请使用不同账号。

两端升级到 0.3.0 后，用「上传教学文档」和「下载教学文档」同步计划与总结。标题、年月、正文和删除记录按每篇的最近保存时间合并，电脑上的附件保留在电脑端。请保持两端设备的系统时间准确。

不要将数据库密码、service_role 或 sb_secret 密钥填入客户端。安装包和源码均不预置真实数据。

## 安装与试用

1. 在 Windows 10/11 x64 上运行 Release 提供的 `TiyuZhijiao-0.6.1-windows-x64-setup.exe`，完成后从开始菜单打开「体育智教」。
2. 打开「我的课表 → 导入课表」，选择安装目录的 `demo/weekly-schedule.csv`。
3. 在「我的班级」创建「演示二年级一班」。手动添加学号 D001、D002 的演示学生，选择相应性别。在「成绩记录」选择对应班级和跳绳项目，参考 `demo/scores.csv` 录入成绩。

安装包未签名。安装前可用 PowerShell 的 `Get-FileHash -Algorithm SHA256` 对照 Release 附件校验。电脑需要 Microsoft Edge WebView2 Runtime。Windows 11 通常已预装，缺失时从 [微软官方下载页](https://developer.microsoft.com/microsoft-edge/webview2/) 安装 Evergreen Runtime。

## 离线功能与可选组件

课表、班级、体测、标准表和备课资料可离线使用。联网查询仍需要网络。Windows 轻量安装包适合优先下载使用工作台。需要直接离线对话时，选择含 AI 的 Windows 安装包（如果当前版本没有单独的含 AI 包，可先使用上一版的含 AI 包，再原位置升级；升级不会移除原有模型）。Windows 含 AI 安装包随附 Qwen2.5-1.5B-Instruct（Apache-2.0）和 llama.cpp（MIT）。安装后，打开「AI 助手」并选择「本机模型」，即可离线对话或查询本机工作台。首次提问需要加载模型。联网查询和云端服务商需要网络。安卓与手机网页暂未内置模型。PDF 转 Word、Excel、PPT 或 PNG 需要 Python 和 `tools/install_document_tools.ps1` 安装的本机组件。Office 转 PDF 用 LibreOffice 或已安装的 Office/WPS。

### 教学工具

- **AI 生图**：连接本机 ComfyUI（默认地址 `http://127.0.0.1:8188`），使用适合静态图片的 SD 1.5／SDXL 完整检查点。已经在本机运行 ComfyUI 时可直接刷新连接。安装包不附带 ComfyUI 或生图模型；随附的可选对话模型也不能代替生图模型。
- **PPT Master 课件制作**：从 Markdown 预览并导出可编辑的 PPTX，支持可选的页面淡入。导出无需另装 Python；这与依赖外部组件的 PDF／Office 格式转换是两个独立功能。

- **图书查询**：在「AI 助手 → 图书查询」按书名、作者或 ISBN 查 Open Library 书目，不需要模型或密钥。查询需要联网，目录不提供全文；中文书名没有命中时建议使用 ISBN。

## 升级与备份

退出体育智教后，运行新版安装包并安装到同一位置。数据位于 `%APPDATA%\com.tiyu.zhijiao`，与程序安装目录分开。卸载程序会保留数据。

升级前，关闭程序后复制整个数据目录到你控制的位置，包含数据库和附件。设置里的 JSON 导出只覆盖班级、学生、项目和部分成绩字段，完整备份用整个数据目录。

## 从源码构建

在 Windows x64 安装 Node.js、Rust、Microsoft C++ Build Tools 与 Windows SDK，然后运行 `npm ci` 和 `npm run build`。从项目根目录运行 `npx tauri build --bundles nsis` 可构建 Tauri 安装包。首发包使用当前用户安装目录并保留原 Tauri 应用标识。

## 许可

项目原创源码采用 MIT。依赖、Microsoft Edge WebView2 Loader 和可选 AI 组件适用各自的许可。演示数据均为虚构。公开仓库仅用于共享代码和演示资料，个人课表、数据库与凭据应保存在本地。
