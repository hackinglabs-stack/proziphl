Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"

Name "ProZipHL"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\ProZipHL"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1040 "ProductName" "ProZipHL"
VIAddVersionKey /LANG=1040 "FileDescription" "Installazione di ProZipHL"
VIAddVersionKey /LANG=1040 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1040 "ProductVersion" "${VERSION}"

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\ProZipHL.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Italian"

!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ProZipHL"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "ProZipHL richiede Windows a 64 bit."
    Abort
  ${EndIf}

  SetRegView 64
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ${If} $0 != ""
    StrCpy $INSTDIR $0
  ${EndIf}
FunctionEnd

Section "ProZipHL"
  SetShellVarContext current
  SetRegView 64
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}/ProZipHL.exe"
  !include "${DLL_INSTALL}"
  SetOutPath "$INSTDIR\Licenze"
  File /r "${PAYLOAD}/Licenze/*"
  SetOutPath "$INSTDIR"
  CreateShortcut "$SMPROGRAMS\ProZipHL.lnk" "$INSTDIR\ProZipHL.exe"
  WriteUninstaller "$INSTDIR\Rimuovi-ProZipHL.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "ProZipHL"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\ProZipHL.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Rimuovi-ProZipHL.exe"'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetRegView 64
  SetShellVarContext current
  Delete "$SMPROGRAMS\ProZipHL.lnk"
  Delete "$INSTDIR\ProZipHL.exe"
  !include "${DLL_REMOVE}"
  Delete "$INSTDIR\Rimuovi-ProZipHL.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
