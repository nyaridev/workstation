; The Windows installer: installs Workstation for this user only, offers "Start Workstation with Windows" on its first
; page, and takes the place of the Tauri versions (1.0.1 and older). It only hands the start choice to the app, which
; saves it as its preference and owns the start entry (crates/workstation/src/system/start.rs).
;
; Build it with `build.bat`, or:  makensis /DVERSION=1.1.0 /DPROGRAM=<workstation.exe> /DOUTPUT=<setup.exe> installer.nsi
; For a try beside an installed copy, also: /DNAME="Workstation Test" /DID=<id> /DENTRY=<id>
; /DMENU=<folder>, the last for its shortcut. `scripts/test-installer.py` does that at every build.
;
; /S installs without a window. /UPDATE is how the app updates itself: it waits for the running copy to quit, and opens
; the new one at the end.

Unicode true
SetCompressor /SOLID lzma
ManifestDPIAware true
RequestExecutionLevel user

!include MUI2.nsh
!include LogicLib.nsh
!include nsDialogs.nsh
!include FileFunc.nsh
!include Win\COM.nsh
!include Win\Propkey.nsh

!define /ifndef NAME "Workstation"
!define /ifndef ID "com.nyaridev.workstation"
; Where its shortcut goes.
!define /ifndef MENU "$SMPROGRAMS"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\${ID}"
; The app's data folder and the file where the choice waits (crates/workstation-core/src/start.rs takes it once).
!define DATA "$APPDATA\${ID}"
!define CHOICE "start-with-system"
; Where Windows keeps what starts with it; the entry has the name the app gives it.
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define RUN_APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
; The Tauri versions' uninstall entry.
!define /ifndef ENTRY "${NAME}"
!define TAURI "Software\Microsoft\Windows\CurrentVersion\Uninstall\${NAME}"

Name "${NAME}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
InstallDirRegKey HKCU "${UNINSTALL}" "InstallLocation"
BrandingText "${NAME} ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${NAME}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "FileDescription" "${NAME} setup"
VIAddVersionKey "LegalCopyright" "© 2026 nyaridev"

Var Updating
Var StartBox
; Empty until the page shows: updates and silent installs skip it, and hand nothing over.
Var Start

!define MUI_ICON "icon.ico"
!define MUI_UNICON "icon.ico"
!define MUI_WELCOMEPAGE_TEXT "This installs ${NAME} ${VERSION} for you, without asking for an administrator.$\r$\n$\r$\nOver an older version, your settings and your list of workstations stay as they are."
!define MUI_PAGE_CUSTOMFUNCTION_SHOW WelcomeShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE WelcomeLeave
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${NAME}.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; Waits until the program can be replaced: while it runs, Windows keeps its file from being opened for writing. An
; update gives it time to quit; a person is asked to.
!macro WaitForQuit
  StrCpy $1 0
  ${While} ${FileExists} "$INSTDIR\${NAME}.exe"
    ClearErrors
    FileOpen $0 "$INSTDIR\${NAME}.exe" a
    ${IfNot} ${Errors}
      FileClose $0
      ${Break}
    ${EndIf}
    ${If} $1 < 80
    ${AndIf} ${Silent}
      IntOp $1 $1 + 1
      Sleep 250
    ${ElseIf} ${Silent}
      SetErrorLevel 2
      Quit
    ${Else}
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${NAME} is running. Quit it from its tray icon's menu, then click Retry." IDRETRY +2
      Quit
    ${EndIf}
  ${EndWhile}
!macroend

; A shortcut with the app's id. Windows gives the running app the id of the Start shortcut to it, and icons pinned under
; a Tauri version have this one: without it here, those and the taskbar button would be two.
!macro Shortcut file
  CreateShortcut "${file}" "$INSTDIR\${NAME}.exe"
  !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
  ${If} $0 P<> 0
    ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
    ${If} $1 P<> 0
      ${IPersistFile::Load} $1 '("${file}", ${STGM_READWRITE})'
      ${IUnknown::QueryInterface} $0 '("${IID_IPropertyStore}",.r2)'
      ${If} $2 P<> 0
        System::Call 'Oleaut32::SysAllocString(w "${ID}") p.r3'
        System::Call '*${SYSSTRUCT_PROPERTYKEY}(${PKEY_AppUserModel_ID})p.r4'
        System::Call '*${SYSSTRUCT_PROPVARIANT}(${VT_BSTR},,p $3)p.r5'
        ${IPropertyStore::SetValue} $2 '($4,$5)'
        System::Call 'Oleaut32::SysFreeString(p r3)'
        System::Free $4
        System::Free $5
        ${IPropertyStore::Commit} $2 ""
        ${IUnknown::Release} $2 ""
        ${IPersistFile::Save} $1 '("${file}",1)'
      ${EndIf}
      ${IUnknown::Release} $1 ""
    ${EndIf}
    ${IUnknown::Release} $0 ""
  ${EndIf}
!macroend

Function .onInit
  ClearErrors
  ${GetParameters} $0
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    StrCpy $Updating "1"
  ${EndIf}
FunctionEnd

; The first page: the box under its text. Checked on a new PC; over an older version it shows what's set now.
Function WelcomeShow
  ${If} $Start == ""
    StrCpy $Start ${BST_CHECKED}
    ReadRegStr $0 HKCU "${TAURI}" "UninstallString"
    ReadRegStr $1 HKCU "${UNINSTALL}" "InstallLocation"
    ReadRegStr $2 HKCU "${RUN}" "${ENTRY}"
    ${If} "$0$1" != ""
    ${AndIf} $2 == ""
      StrCpy $Start ${BST_UNCHECKED}
    ${EndIf}
  ${EndIf}
  ${NSD_CreateCheckbox} 120u 178u 195u 12u "Start ${NAME} with Windows"
  Pop $StartBox
  SetCtlColors $StartBox "" "FFFFFF"
  ${NSD_SetState} $StartBox $Start
FunctionEnd

Function WelcomeLeave
  ${NSD_GetState} $StartBox $Start
FunctionEnd

Section
  !insertmacro WaitForQuit
  SetOutPath "$INSTDIR"
  File "/oname=${NAME}.exe" "${PROGRAM}"
  WriteUninstaller "$INSTDIR\uninstall.exe"
  ; Only in the Start menu.
  !insertmacro Shortcut "${MENU}\${NAME}.lnk"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\${NAME}.exe"
  WriteRegStr HKCU "${UNINSTALL}" "Publisher" "nyaridev"
  WriteRegStr HKCU "${UNINSTALL}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
  SectionGetSize 0 $0
  WriteRegDWORD HKCU "${UNINSTALL}" "EstimatedSize" $0

  ; The Tauri version goes once the new one is in place. Its uninstaller closes it, keeps the settings, and leaves only
  ; itself behind, since it runs from its own folder (`_?=`) so this waits for it.
  ReadRegStr $R7 HKCU "${TAURI}" "MainBinaryName"
  ${If} $R7 == "workstation.exe"
    ReadRegStr $R8 HKCU "${TAURI}" "InstallLocation"
    ; Its values are written inside quotes.
    StrCpy $R9 $R8 1
    ${If} $R9 == '"'
      StrCpy $R8 $R8 -1 1
    ${EndIf}
    ${If} $R8 != ""
    ${AndIf} $R8 != $INSTDIR
    ${AndIf} ${FileExists} "$R8\uninstall.exe"
      ExecWait '"$R8\uninstall.exe" /S _?=$R8' $R9
      ${If} $R9 == 0
        Delete "$R8\uninstall.exe"
        RMDir "$R8"
      ${EndIf}
    ${EndIf}
  ${EndIf}

  ${If} $Start != ""
    CreateDirectory "${DATA}"
    FileOpen $R9 "${DATA}\${CHOICE}" w
    ${If} $Start == ${BST_CHECKED}
      FileWrite $R9 "1"
    ${Else}
      FileWrite $R9 "0"
    ${EndIf}
    FileClose $R9
  ${EndIf}

  ${If} $Updating == "1"
    Exec '"$INSTDIR\${NAME}.exe"'
  ${EndIf}
SectionEnd

; Leaves the settings and the workstation list; the workstations themselves are only folders it lists.
Section Uninstall
  !insertmacro WaitForQuit
  Delete "$INSTDIR\${NAME}.exe"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "${MENU}\${NAME}.lnk"
  DeleteRegKey HKCU "${UNINSTALL}"
  DeleteRegValue HKCU "${RUN}" "${ENTRY}"
  DeleteRegValue HKCU "${RUN_APPROVED}" "${ENTRY}"
SectionEnd
