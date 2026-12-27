Unicode true
RequestExecutionLevel user
OutFile "${OUTPUT}"
Icon "..\src-tauri\icons\icon.ico"
!include "MUI2.nsh"
!ifdef AVATAR
Name "体育智教 · 离线数字人"
!else
Name "体育智教 · AI 生图（另需下载约 2 GB 模型）"
!endif
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
Section
!ifdef AVATAR
  SetOutPath "$LOCALAPPDATA\TiyuZhijiao\avatar"
  File "..\extensions\mpfb.glb"
  File "..\public\avatar-license.txt"
  SetOutPath "$LOCALAPPDATA\TiyuZhijiao\avatar\rhubarb"
  File "${ENGINE}\rhubarb.exe"
  File "${ENGINE}\LICENSE.md"
  SetOutPath "$LOCALAPPDATA\TiyuZhijiao\avatar\rhubarb\res"
  File /r "${ENGINE}\res\*.*"
!else
  SetOutPath "$LOCALAPPDATA\TiyuZhijiao\sd\engine"
  File "${ENGINE}\sd-cli.exe"
  File "${ENGINE}\*.dll"
  File "${ENGINE}\*.txt"
  SetOutPath "$LOCALAPPDATA\TiyuZhijiao\sd"
  File "download_sd.ps1"
  DetailPrint "正在下载并验证 SD 1.5 模型，约 2 GB，请耐心等待…"
  ExecWait '"$WINDIR\Sysnative\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$OUTDIR\download_sd.ps1"' $0
  StrCmp $0 "0" done
  SetErrorLevel 1
  Abort "模型下载或校验失败，请检查网络后重新安装以续传"
  done:
!endif
SectionEnd
