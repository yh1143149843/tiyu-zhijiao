# 体育智教 0.1.0

面向中小学体育教师的 Windows 离线工作台。支持导入周课表、管理班级名单、录入体测成绩、查询标准和浏览原创备课资源。

## 下载与手机入口

- [Windows x64 安装包](https://github.com/yh1143149843/tiyu-zhijiao/releases/tag/v0.1.0)
- [手机端 · 安卓 / iPhone](https://yh1143149843.github.io/tiyu-zhijiao/) · 首次联网打开，显示「离线可用」后即可断网使用。

手机端可添加到主屏幕，支持查课表、管理班级名单和离线录入原始成绩。数据保留在当前手机，可用手机端 JSON 手动备份或迁移到另一台设备。Windows 与手机端各自存储，暂无跨端同步。

## 安装与试用

1. 在 Windows 10/11 x64 上运行 Release 提供的 `TiyuZhijiao-0.1.0-windows-x64-setup.exe`，完成后从开始菜单打开「体育智教」。
2. 打开「我的课表 → 导入课表」，选择安装目录的 `demo/weekly-schedule.csv`。
3. 在「我的班级」创建「演示二年级一班」。手动添加学号 D001、D002 的演示学生，选择相应性别。在「成绩记录」选择对应班级和跳绳项目，参考 `demo/scores.csv` 录入成绩。

安装包未签名。安装前可用 PowerShell 的 `Get-FileHash -Algorithm SHA256` 对照 Release 附件校验。电脑需要 Microsoft Edge WebView2 Runtime。Windows 11 通常已预装，缺失时从 [微软官方下载页](https://developer.microsoft.com/microsoft-edge/webview2/) 安装 Evergreen Runtime。

## 离线功能与可选组件

课表、班级、体测、标准表和备课资料可离线使用。联网查询仍需要网络。AI 本机对话需要先运行安装目录的 `tools/install_local_ai.ps1` 下载本机模型及运行程序，首次下载完成后可离线运行。PDF 转 Word、Excel、PPT 或 PNG 需要 Python 和 `tools/install_document_tools.ps1` 安装的本机组件。Office 转 PDF 用 LibreOffice 或已安装的 Office/WPS。

## 升级与备份

退出体育智教后，运行新版安装包并安装到同一位置。数据位于 `%APPDATA%\com.tiyu.zhijiao`，与程序安装目录分开。卸载程序会保留数据。

升级前，关闭程序后复制整个数据目录到你控制的位置，包含数据库和附件。设置里的 JSON 导出只覆盖班级、学生、项目和部分成绩字段，完整备份用整个数据目录。

## 从源码构建

在 Windows x64 安装 Node.js、Rust、Microsoft C++ Build Tools 与 Windows SDK，然后运行 `npm ci` 和 `npm run build`。从项目根目录运行 `npx tauri build --bundles nsis` 可构建 Tauri 安装包。首发包使用当前用户安装目录并保留原 Tauri 应用标识。

## 许可

项目原创源码采用 MIT。依赖、Microsoft Edge WebView2 Loader 和可选 AI 组件适用各自的许可。演示数据均为虚构。公开仓库仅用于共享代码和演示资料，个人课表、数据库与凭据应保存在本地。
