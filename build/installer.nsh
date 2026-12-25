; What the Windows installer does besides electron-builder's own steps: it installs for this user only, offers "Start
; Workstation with Windows" on its first page, and takes the place of the Tauri versions (1.0.1 and older). It only
; hands the start choice to the app, which saves it as its preference and owns the start entry
; (`electron/main/start.ts`).

!include LogicLib.nsh
!include nsDialogs.nsh

; The app's data folder and the file where the choice waits (`electron/core/start.ts` reads and removes it).
!define /ifndef WORKSTATION_DATA "$APPDATA\com.nyaridev.workstation"
!define WORKSTATION_CHOICE "start-with-system"
; Where Windows keeps what starts with it; the entry has the name the app gives it.
!define /ifndef WORKSTATION_ENTRY "Workstation"
!define WORKSTATION_RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define WORKSTATION_RUN_APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"
; The Tauri versions' uninstall entry.
!define /ifndef WORKSTATION_TAURI "Software\Microsoft\Windows\CurrentVersion\Uninstall\Workstation"

; Never asks "for me or for everyone".
!macro customInstallMode
  StrCpy $isForceCurrentInstall "1"
!macroend

; The first page: the box under its text. Checked on a new PC; over an older version it shows what's set now.
!macro customWelcomePage
  Var WorkstationStartBox
  ; Empty until the page shows: updates and silent installs skip it, and hand nothing over.
  Var WorkstationStart

  Function WorkstationWelcomeShow
    ${If} $WorkstationStart == ""
      StrCpy $WorkstationStart ${BST_CHECKED}
      ReadRegStr $0 HKCU "${WORKSTATION_TAURI}" "UninstallString"
      ReadRegStr $1 HKCU "${INSTALL_REGISTRY_KEY}" "InstallLocation"
      ReadRegStr $2 HKCU "${WORKSTATION_RUN}" "${WORKSTATION_ENTRY}"
      ${If} "$0$1" != ""
      ${AndIf} $2 == ""
        StrCpy $WorkstationStart ${BST_UNCHECKED}
      ${EndIf}
    ${EndIf}
    ${NSD_CreateCheckbox} 120u 172u 195u 12u "Start Workstation with Windows"
    Pop $WorkstationStartBox
    SetCtlColors $WorkstationStartBox "" "FFFFFF"
    ${NSD_SetState} $WorkstationStartBox $WorkstationStart
  FunctionEnd

  Function WorkstationWelcomeLeave
    ${NSD_GetState} $WorkstationStartBox $WorkstationStart
  FunctionEnd

  !define MUI_PAGE_CUSTOMFUNCTION_SHOW WorkstationWelcomeShow
  !define MUI_PAGE_CUSTOMFUNCTION_LEAVE WorkstationWelcomeLeave
  !insertmacro MUI_PAGE_WELCOME
!macroend

!macro customInstall
  ; The Tauri version goes once the new one is in place. Its uninstaller closes it, keeps the settings, and leaves only
  ; itself behind, since it runs from its own folder (`_?=`) so this waits for it.
  ReadRegStr $R7 HKCU "${WORKSTATION_TAURI}" "MainBinaryName"
  ${If} $R7 == "workstation.exe"
    ReadRegStr $R8 HKCU "${WORKSTATION_TAURI}" "InstallLocation"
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

  ${If} $WorkstationStart != ""
    CreateDirectory "${WORKSTATION_DATA}"
    FileOpen $R9 "${WORKSTATION_DATA}\${WORKSTATION_CHOICE}" w
    ${If} $WorkstationStart == ${BST_CHECKED}
      FileWrite $R9 "1"
    ${Else}
      FileWrite $R9 "0"
    ${EndIf}
    FileClose $R9
  ${EndIf}
!macroend

; A real uninstall removes the start entry the app made; an update keeps it.
!macro customUnInstall
  ${IfNot} ${isUpdated}
    DeleteRegValue HKCU "${WORKSTATION_RUN}" "${WORKSTATION_ENTRY}"
    DeleteRegValue HKCU "${WORKSTATION_RUN_APPROVED}" "${WORKSTATION_ENTRY}"
  ${EndIf}
!macroend
