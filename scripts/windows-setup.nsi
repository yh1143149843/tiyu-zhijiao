Unicode true
RequestExecutionLevel user
Name "体育智教 0.1.0"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\TiyuZhijiao"
InstallDirRegKey HKCU "Software\TiyuZhijiao" "InstallDir"
Icon "..\src-tauri\icons\icon.ico"

!include "MUI2.nsh"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "体育智教"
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
  IfErrors install_error
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\TiyuZhijiao" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "DisplayName" "体育智教"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "DisplayVersion" "0.1.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  CreateShortcut "$SMPROGRAMS\体育智教.lnk" "$INSTDIR\tiyu-zhijiao.exe"
  Goto done
  install_error:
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
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR\demo"
  RMDir "$INSTDIR\tools"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "Software\TiyuZhijiao"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\TiyuZhijiao"
SectionEnd
