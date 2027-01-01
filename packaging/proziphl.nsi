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
!define CLASSES "Software\Classes"
!define PROGID "ProZipHL.Archive"
!define APP_KEY "Software\Classes\Applications\ProZipHL.exe"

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
LangString SectionOpenWith ${LANG_ITALIAN} "Proponi ProZipHL in $\"Apri con$\" per gli archivi"
LangString SectionOpenWith ${LANG_ENGLISH} "Offer ProZipHL in $\"Open with$\" for archives"
LangString SectionShell ${LANG_ITALIAN} "Menu contestuale di Esplora file e $\"Invia a$\""
LangString SectionShell ${LANG_ENGLISH} "File Explorer context menu and $\"Send to$\""
LangString ArchiveType ${LANG_ITALIAN} "Archivio compresso"
LangString ArchiveType ${LANG_ENGLISH} "Compressed archive"
LangString VerbOpen ${LANG_ITALIAN} "Apri con ProZipHL"
LangString VerbOpen ${LANG_ENGLISH} "Open with ProZipHL"
LangString VerbExtractHere ${LANG_ITALIAN} "Estrai qui in una nuova cartella (ProZipHL)"
LangString VerbExtractHere ${LANG_ENGLISH} "Extract here into a new folder (ProZipHL)"
LangString VerbExtractTo ${LANG_ITALIAN} "Estrai in... (ProZipHL)"
LangString VerbExtractTo ${LANG_ENGLISH} "Extract to... (ProZipHL)"
LangString SendToName ${LANG_ITALIAN} "Nuovo archivio con ProZipHL"
LangString SendToName ${LANG_ENGLISH} "New archive with ProZipHL"
LangString SendToZipName ${LANG_ITALIAN} "Comprimi in ZIP (ProZipHL)"
LangString SendToZipName ${LANG_ENGLISH} "Compress to ZIP (ProZipHL)"

; Shell integration. Nothing here changes the default program of any file
; type: Windows 10/11 leave that choice to the user. "Open with" lists every
; extension ProZipHL opens (src/interface.rs EXTENSIONS; a test keeps the two
; lists equal); the context menu is added only for plain archive formats, not
; for documents and packages that happen to be ZIP files (EPUB, JAR, APK...).
!macro OPEN_WITH_EXTENSIONS MACRO
  !insertmacro ${MACRO} zip
  !insertmacro ${MACRO} 7z
  !insertmacro ${MACRO} rar
  !insertmacro ${MACRO} tar
  !insertmacro ${MACRO} gz
  !insertmacro ${MACRO} tgz
  !insertmacro ${MACRO} bz2
  !insertmacro ${MACRO} tbz
  !insertmacro ${MACRO} tbz2
  !insertmacro ${MACRO} xz
  !insertmacro ${MACRO} txz
  !insertmacro ${MACRO} lzma
  !insertmacro ${MACRO} zst
  !insertmacro ${MACRO} lz4
  !insertmacro ${MACRO} iso
  !insertmacro ${MACRO} lzh
  !insertmacro ${MACRO} lha
  !insertmacro ${MACRO} arj
  !insertmacro ${MACRO} cab
  !insertmacro ${MACRO} cpio
  !insertmacro ${MACRO} deb
  !insertmacro ${MACRO} rpm
  !insertmacro ${MACRO} xar
  !insertmacro ${MACRO} jar
  !insertmacro ${MACRO} xpi
  !insertmacro ${MACRO} war
  !insertmacro ${MACRO} apk
  !insertmacro ${MACRO} epub
  !insertmacro ${MACRO} cbz
  !insertmacro ${MACRO} cbr
!macroend

!macro CONTEXT_MENU_EXTENSIONS MACRO
  !insertmacro ${MACRO} zip
  !insertmacro ${MACRO} 7z
  !insertmacro ${MACRO} rar
  !insertmacro ${MACRO} tar
  !insertmacro ${MACRO} gz
  !insertmacro ${MACRO} tgz
  !insertmacro ${MACRO} bz2
  !insertmacro ${MACRO} tbz
  !insertmacro ${MACRO} tbz2
  !insertmacro ${MACRO} xz
  !insertmacro ${MACRO} txz
  !insertmacro ${MACRO} lzma
  !insertmacro ${MACRO} zst
  !insertmacro ${MACRO} lz4
  !insertmacro ${MACRO} lzh
  !insertmacro ${MACRO} lha
  !insertmacro ${MACRO} arj
  !insertmacro ${MACRO} cab
  !insertmacro ${MACRO} cpio
!macroend

!macro ADD_OPEN_WITH EXT
  WriteRegStr HKCU "${CLASSES}\.${EXT}\OpenWithProgids" "${PROGID}" ""
  WriteRegStr HKCU "${APP_KEY}\SupportedTypes" ".${EXT}" ""
!macroend

; Removes only ProZipHL's own value: other programs' entries and the user's
; default program for the extension are left untouched.
!macro REMOVE_OPEN_WITH EXT
  DeleteRegValue HKCU "${CLASSES}\.${EXT}\OpenWithProgids" "${PROGID}"
  DeleteRegKey /ifnosubkeys /ifnovalues HKCU "${CLASSES}\.${EXT}\OpenWithProgids"
!macroend

!macro ADD_CONTEXT_MENU EXT
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.Open" "MUIVerb" "$(VerbOpen)"
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.Open" "Icon" "$INSTDIR\ProZipHL.exe,0"
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.Open\command" "" '"$INSTDIR\ProZipHL.exe" "%1"'
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractHere" "MUIVerb" "$(VerbExtractHere)"
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractHere" "Icon" "$INSTDIR\ProZipHL.exe,0"
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractHere\command" "" '"$INSTDIR\ProZipHL.exe" --extract-here "%1"'
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractTo" "MUIVerb" "$(VerbExtractTo)"
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractTo" "Icon" "$INSTDIR\ProZipHL.exe,0"
  WriteRegStr HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractTo\command" "" '"$INSTDIR\ProZipHL.exe" --extract-to "%1"'
!macroend

!macro REMOVE_CONTEXT_MENU EXT
  DeleteRegKey HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.Open"
  DeleteRegKey HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractHere"
  DeleteRegKey HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell\ProZipHL.ExtractTo"
  DeleteRegKey /ifnosubkeys /ifnovalues HKCU "${CLASSES}\SystemFileAssociations\.${EXT}\shell"
  DeleteRegKey /ifnosubkeys /ifnovalues HKCU "${CLASSES}\SystemFileAssociations\.${EXT}"
!macroend

; Used by the uninstaller and at the start of every installation, so that an
; update in which the user unticks an option really removes it.
!macro REMOVE_SHELL_INTEGRATION
  !insertmacro OPEN_WITH_EXTENSIONS REMOVE_OPEN_WITH
  !insertmacro CONTEXT_MENU_EXTENSIONS REMOVE_CONTEXT_MENU
  DeleteRegKey HKCU "${CLASSES}\${PROGID}"
  DeleteRegKey HKCU "${APP_KEY}"
  ; Both languages: an update may switch the installer language.
  Delete "$SENDTO\Nuovo archivio con ProZipHL.lnk"
  Delete "$SENDTO\New archive with ProZipHL.lnk"
  Delete "$SENDTO\Comprimi in ZIP (ProZipHL).lnk"
  Delete "$SENDTO\Compress to ZIP (ProZipHL).lnk"
!macroend

; Tells File Explorer that file associations changed (SHCNE_ASSOCCHANGED).
!macro NOTIFY_SHELL
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
!macroend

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
  !insertmacro REMOVE_SHELL_INTEGRATION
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

; Optional and ticked by default: it only adds ProZipHL to the "Open with"
; list; the default program of each extension stays the user's choice.
Section "$(SectionOpenWith)" SecOpenWith
  SetRegView 64
  WriteRegStr HKCU "${CLASSES}\${PROGID}" "" "$(ArchiveType)"
  WriteRegStr HKCU "${CLASSES}\${PROGID}\DefaultIcon" "" "$INSTDIR\ProZipHL.exe,0"
  WriteRegStr HKCU "${CLASSES}\${PROGID}\shell\open\command" "" '"$INSTDIR\ProZipHL.exe" "%1"'
  WriteRegStr HKCU "${APP_KEY}" "FriendlyAppName" "ProZipHL"
  WriteRegStr HKCU "${APP_KEY}\DefaultIcon" "" "$INSTDIR\ProZipHL.exe,0"
  WriteRegStr HKCU "${APP_KEY}\shell\open\command" "" '"$INSTDIR\ProZipHL.exe" "%1"'
  !insertmacro OPEN_WITH_EXTENSIONS ADD_OPEN_WITH
SectionEnd

; Optional and ticked by default. On Windows 11 these entries appear under
; "Show more options" (the classic menu).
Section "$(SectionShell)" SecShell
  SetShellVarContext current
  SetRegView 64
  !insertmacro CONTEXT_MENU_EXTENSIONS ADD_CONTEXT_MENU
  ; "Send to" passes every selected file and folder to one ProZipHL window:
  ; "New archive" opens the new-archive page with them, "Compress to ZIP"
  ; makes a ZIP of them at once, next to them, without replacing any file.
  ; CreateShortcut does not create the folder, which a new profile may lack.
  CreateDirectory "$SENDTO"
  CreateShortcut "$SENDTO\$(SendToName).lnk" "$INSTDIR\ProZipHL.exe" "--compress" "$INSTDIR\ProZipHL.exe" 0
  CreateShortcut "$SENDTO\$(SendToZipName).lnk" "$INSTDIR\ProZipHL.exe" "--compress-zip" "$INSTDIR\ProZipHL.exe" 0
SectionEnd

; Optional and unchecked by default.
Section /o "$(SectionDesktop)" SecDesktop
  SetShellVarContext current
  CreateShortcut "$DESKTOP\ProZipHL.lnk" "$INSTDIR\ProZipHL.exe" "" "$INSTDIR\ProZipHL.exe" 0
SectionEnd

Function .onInstSuccess
  !insertmacro NOTIFY_SHELL
FunctionEnd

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
  !insertmacro REMOVE_SHELL_INTEGRATION
  !insertmacro NOTIFY_SHELL
  Delete "$INSTDIR\ProZipHL.exe"
  !include "${DLL_REMOVE}"
  Delete "$INSTDIR\Rimuovi-ProZipHL.exe"
  ; Removes the folder only if it is empty: files the user put there are kept.
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${LANGUAGE_KEY}"
  DeleteRegKey /ifempty HKCU "Software\Hacking Labs"
SectionEnd
