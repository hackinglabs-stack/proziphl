; ProZipHL installer for Windows 10/11 x64 (per-user, no administrator rights).
; Built by packaging/build-windows.sh, which defines VERSION, OUTPUT, PAYLOAD,
; DLL_INSTALL, DLL_REMOVE and SOURCE. Paths use backslashes: makensis on Windows
; splits File paths only at "\", and makensis on Linux converts them to "/".
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "WinVer.nsh"

!define PUBLISHER "Hacking Labs APS"
!define WEBSITE "https://github.com/hackinglabs-stack/proziphl"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\ProZipHL"
!define LANGUAGE_KEY "Software\Hacking Labs\ProZipHL"

Name "ProZipHL ${VERSION}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\ProZipHL"
RequestExecutionLevel user
ManifestSupportedOS Win10
ManifestDPIAware true
SetCompressor /SOLID lzma
BrandingText "ProZipHL ${VERSION} - ${PUBLISHER}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=1033 "ProductName" "ProZipHL"
VIAddVersionKey /LANG=1033 "CompanyName" "${PUBLISHER}"
VIAddVersionKey /LANG=1033 "LegalCopyright" "MIT License - ${PUBLISHER}"
VIAddVersionKey /LANG=1033 "FileDescription" "ProZipHL ${VERSION} setup"
VIAddVersionKey /LANG=1033 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=1033 "ProductVersion" "${VERSION}"

!define MUI_ICON "${SOURCE}\packaging\proziphl.ico"
!define MUI_UNICON "${SOURCE}\packaging\proziphl.ico"
!define MUI_ABORTWARNING
!define MUI_LANGDLL_ALLLANGUAGES
!define MUI_LANGDLL_REGISTRY_ROOT HKCU
!define MUI_LANGDLL_REGISTRY_KEY "${LANGUAGE_KEY}"
!define MUI_LANGDLL_REGISTRY_VALUENAME "InstallerLanguage"
!define MUI_COMPONENTSPAGE_NODESC
!define MUI_FINISHPAGE_RUN "$INSTDIR\ProZipHL.exe"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE}\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; The first language is the default for silent installs.
!insertmacro MUI_LANGUAGE "Italian"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_RESERVEFILE_LANGDLL

LangString Needs64Bit ${LANG_ITALIAN} "ProZipHL richiede Windows a 64 bit (x64)."
LangString Needs64Bit ${LANG_ENGLISH} "ProZipHL requires 64-bit Windows (x64)."
LangString NeedsWindows10 ${LANG_ITALIAN} "ProZipHL richiede Windows 10 o Windows 11."
LangString NeedsWindows10 ${LANG_ENGLISH} "ProZipHL requires Windows 10 or Windows 11."
LangString AppRunning ${LANG_ITALIAN} "Chiudere ProZipHL prima di continuare."
LangString AppRunning ${LANG_ENGLISH} "Please close ProZipHL before continuing."
LangString SectionProgram ${LANG_ITALIAN} "ProZipHL (obbligatorio)"
LangString SectionProgram ${LANG_ENGLISH} "ProZipHL (required)"
LangString SectionDesktop ${LANG_ITALIAN} "Collegamento sul desktop"
LangString SectionDesktop ${LANG_ENGLISH} "Desktop shortcut"
LangString UninstallName ${LANG_ITALIAN} "Rimuovi ProZipHL"
LangString UninstallName ${LANG_ENGLISH} "Uninstall ProZipHL"

; Refuses to replace or remove ProZipHL.exe while it is running: an open file
; would otherwise be left half-updated. ProZipHL.exe is opened for writing;
; Windows refuses that while the program runs.
!macro CHECK_NOT_RUNNING
  ${If} ${FileExists} "$INSTDIR\ProZipHL.exe"
    ClearErrors
    FileOpen $0 "$INSTDIR\ProZipHL.exe" a
    ${If} ${Errors}
      MessageBox MB_OK|MB_ICONSTOP "$(AppRunning)" /SD IDOK
      Abort
    ${EndIf}
    FileClose $0
  ${EndIf}
!macroend

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "$(Needs64Bit)" /SD IDOK
    Abort
  ${EndIf}
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "$(NeedsWindows10)" /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  !insertmacro MUI_LANGDLL_DISPLAY

  ; An update goes into the folder of the existing installation unless /D= is given.
  ${If} $INSTDIR == "$LOCALAPPDATA\Programs\ProZipHL"
    ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${EndIf}
  ${EndIf}
FunctionEnd

Section "$(SectionProgram)" SecProgram
  SectionIn RO
  SetShellVarContext current
  SetRegView 64
  !insertmacro CHECK_NOT_RUNNING
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\ProZipHL.exe"
  !include "${DLL_INSTALL}"
  SetOutPath "$INSTDIR\Licenze"
  File /r "${PAYLOAD}\Licenze\*"
  SetOutPath "$INSTDIR"
  CreateShortcut "$SMPROGRAMS\ProZipHL.lnk" "$INSTDIR\ProZipHL.exe" "" "$INSTDIR\ProZipHL.exe" 0
  WriteUninstaller "$INSTDIR\Rimuovi-ProZipHL.exe"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "ProZipHL"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\ProZipHL.exe,0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${WEBSITE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "HelpLink" "${WEBSITE}/issues"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Rimuovi-ProZipHL.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Rimuovi-ProZipHL.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  SectionGetSize ${SecProgram} $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
SectionEnd

; Optional and unchecked by default.
Section /o "$(SectionDesktop)" SecDesktop
  SetShellVarContext current
  CreateShortcut "$DESKTOP\ProZipHL.lnk" "$INSTDIR\ProZipHL.exe" "" "$INSTDIR\ProZipHL.exe" 0
SectionEnd

Function un.onInit
  SetRegView 64
  !insertmacro MUI_UNGETLANGUAGE
FunctionEnd

Section "Uninstall"
  SetRegView 64
  SetShellVarContext current
  !insertmacro CHECK_NOT_RUNNING
  Delete "$SMPROGRAMS\ProZipHL.lnk"
  Delete "$DESKTOP\ProZipHL.lnk"
  Delete "$INSTDIR\ProZipHL.exe"
  !include "${DLL_REMOVE}"
  Delete "$INSTDIR\Rimuovi-ProZipHL.exe"
  ; Removes the folder only if it is empty: files the user put there are kept.
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${LANGUAGE_KEY}"
  DeleteRegKey /ifempty HKCU "Software\Hacking Labs"
SectionEnd
