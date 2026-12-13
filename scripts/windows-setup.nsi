Unicode true
RequestExecutionLevel user
Name "体育智教 0.6.3"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\TiyuZhijiao"
InstallDirRegKey HKCU "Software\TiyuZhijiao" "InstallDir"
Icon "..\src-tauri\icons\icon.ico"

!include "MUI2.nsh"
!include "FileFunc.nsh"
Var UpdatePID
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "体育智教"
  ${GetParameters} $0
  ${GetOptions} $0 "/UPDATEPID=" $UpdatePID
  ${If} $UpdatePID != ""
    StrCpy $3 $UpdatePID
    System::Call 'kernel32::OpenProcess(i 0x100000, i 0, i r3) p.r1'
    ${If} $1 != 0
      System::Call 'kernel32::WaitForSingleObject(p r1, i 30000) i.r2'
      System::Call 'kernel32::CloseHandle(p r1)'
      ${If} $2 != 0
        Abort
      ${EndIf}
    ${EndIf}
    CopyFiles /SILENT "$INSTDIR\tiyu-zhijiao.exe" "$INSTDIR\tiyu-zhijiao.previous.exe"
    IfErrors install_error
  ${EndIf}
  SetOutPath "$INSTDIR"
  SetOverwrite on
  ClearErrors
  File "${PAYLOAD}\tiyu-zhijiao.exe"
  File "${PAYLOAD}\WebView2Loader.dll"
  File "..\README.md"
  File "..\LICENSE"
  SetOutPath "$INSTDIR\demo"
  File "..\demo\weekly-schedule.csv"
  File "..\demo\scores.csv"
  SetOutPath "$INSTDIR\tools"
  File "install_local_ai.ps1"
  File "install_document_tools.ps1"
  File "install_ppt_master.ps1"
  File "install_local_image_ai.ps1"
  SetOutPath "$INSTDIR\tools\rhubarb"
  File "${PAYLOAD}\rhubarb\rhubarb.exe"
  File "${PAYLOAD}\rhubarb\LICENSE.md"
  SetOutPath "$INSTDIR\tools\rhubarb\res"
  File /r "${PAYLOAD}\rhubarb\res\*.*"
!ifdef AI_PAYLOAD
  SetOutPath "$INSTDIR\ai"
  SetCompress off
  File "${AI_PAYLOAD}\qwen2.5-1.5b.gguf"
  SetCompress auto
  File "${AI_PAYLOAD}\LICENSE-Qwen.txt"
  File "${AI_PAYLOAD}\LICENSE-llama.cpp.txt"
  SetOutPath "$INSTDIR\ai\runtime"
  File "${AI_PAYLOAD}\runtime\*.dll"
  File "${AI_PAYLOAD}\runtime\llama-server.exe"
  File "${AI_PAYLOAD}\runtime\LICENSE-LLVM-OpenMP"
!endif
  IfErrors install_error
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\TiyuZhijiao" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "DisplayName" "体育智教"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "DisplayVersion" "0.6.3"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  CreateShortcut "$SMPROGRAMS\体育智教.lnk" "$INSTDIR\tiyu-zhijiao.exe"
  ${If} $UpdatePID != ""
    Exec '"$INSTDIR\tiyu-zhijiao.exe"'
    IfErrors install_error
    Delete "$INSTDIR\tiyu-zhijiao.previous.exe"
  ${EndIf}
  Goto done
  install_error:
    IfFileExists "$INSTDIR\tiyu-zhijiao.previous.exe" 0 failed
    CopyFiles /SILENT "$INSTDIR\tiyu-zhijiao.previous.exe" "$INSTDIR\tiyu-zhijiao.exe"
    Exec '"$INSTDIR\tiyu-zhijiao.exe"'
    failed:
    SetErrorLevel 1
    Abort
  done:
SectionEnd

Section "Uninstall"
  Delete "$SMPROGRAMS\体育智教.lnk"
  Delete "$INSTDIR\tiyu-zhijiao.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\demo\weekly-schedule.csv"
  Delete "$INSTDIR\demo\scores.csv"
  Delete "$INSTDIR\tools\install_local_ai.ps1"
  Delete "$INSTDIR\tools\install_document_tools.ps1"
  Delete "$INSTDIR\tools\install_ppt_master.ps1"
  Delete "$INSTDIR\ai\runtime\*.dll"
  Delete "$INSTDIR\ai\runtime\llama-server.exe"
  Delete "$INSTDIR\ai\runtime\LICENSE-LLVM-OpenMP"
  RMDir "$INSTDIR\ai\runtime"
  Delete "$INSTDIR\ai\qwen2.5-1.5b.gguf"
  Delete "$INSTDIR\ai\LICENSE-Qwen.txt"
  Delete "$INSTDIR\ai\LICENSE-llama.cpp.txt"
  RMDir "$INSTDIR\ai"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR\demo"
  Delete "$INSTDIR\tools\install_local_image_ai.ps1"
  Delete "$INSTDIR\tools\rhubarb\rhubarb.exe"
  Delete "$INSTDIR\tools\rhubarb\LICENSE.md"
  RMDir /r "$INSTDIR\tools\rhubarb\res"
  RMDir "$INSTDIR\tools\rhubarb"
  RMDir "$INSTDIR\tools"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\TiyuZhijiao"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao"
SectionEnd
