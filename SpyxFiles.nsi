Unicode true
!ifndef RELEASEDIR
!define RELEASEDIR "target\release"
!endif
!include "MUI2.nsh"
!include "x64.nsh"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\SpyxFiles"
Name "SpyxFiles"
OutFile "SpyxFiles-1.3.17-Setup.exe"
VIProductVersion "1.3.17.0"
VIAddVersionKey /LANG=1033 "ProductName" "SpyxFiles"
VIAddVersionKey /LANG=1033 "FileDescription" "SpyxFiles Setup"
VIAddVersionKey /LANG=1033 "ProductVersion" "1.3.17"
VIAddVersionKey /LANG=1033 "FileVersion" "1.3.17.0"
VIAddVersionKey /LANG=1033 "LegalCopyright" "MIT License. See LICENSE.txt for original credits."
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\SpyxFiles"
SetCompressor zlib
!define MUI_ICON "assets\SpyxFiles.ico"
!define MUI_UNICON "assets\SpyxFiles.ico"
!include "nsDialogs.nsh"
!include "LogicLib.nsh"
Var DockBox
Var Dock
Var RouteBox
Var Route
Var ShortcutBox
Var Shortcut
!define MUI_ABORTWARNING
Page custom Options SaveOptions
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\SpyxFiles.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open SpyxFiles"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\current\LICENSE.txt"
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED
!define MUI_FINISHPAGE_SHOWREADME_TEXT "View license"
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Remove SpyxFiles, Game Mode, shortcuts, settings and cache? Close any active transfers before continuing. Files you manage with SpyxFiles stay in place."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function Options
  !insertmacro MUI_HEADER_TEXT "Install SpyxFiles" "Choose how you want to open folders."
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateLabel} 0 2u 100% 20u "SpyxFiles will be installed for your Windows account."
  Pop $0
  ${NSD_CreateCheckbox} 0 30u 100% 14u "Create a desktop shortcut"
  Pop $ShortcutBox
  ${NSD_SetState} $ShortcutBox $Shortcut
  ${NSD_CreateCheckbox} 0 55u 100% 14u "Use SpyxFiles for folders and Win+E only while open"
  Pop $RouteBox
  ${NSD_SetState} $RouteBox $Route
  ${If} ${FileExists} "$INSTDIR\data\settings.toml"
    ShowWindow $RouteBox ${SW_HIDE}
    ${NSD_CreateLabel} 0 55u 100% 30u "Your existing folder preferences will be kept. Change them in Settings > Advanced > Integration."
    Pop $0
  ${Else}
    ${NSD_CreateLabel} 12u 71u 96% 22u "Close the last file window to use Windows Explorer again. System locations still open in Explorer."
    Pop $0
    ${NSD_CreateCheckbox} 0 97u 100% 14u "Enable the Dock and SpyxFiles Start menu for the Windows key"
    Pop $DockBox
    ${NSD_SetState} $DockBox $Dock
  ${EndIf}
  ${NSD_CreateLabel} 0 118u 100% 24u "SpyxFiles 1.3.17  |  64-bit Windows"
  Pop $0
  nsDialogs::Show
FunctionEnd
Function SaveOptions
  ${If} $DockBox != ""
    ${NSD_GetState} $DockBox $Dock
  ${EndIf}
  ${NSD_GetState} $RouteBox $Route
  ${NSD_GetState} $ShortcutBox $Shortcut
FunctionEnd
Function .onInit
  StrCpy $Dock 0
  StrCpy $Shortcut 1
  StrCpy $Route 1
  ${IfNot} ${RunningX64}
    MessageBox MB_OK "SpyxFiles requires 64-bit Windows."
    Abort
  ${EndIf}
FunctionEnd
Section
  IfFileExists "$INSTDIR\.spyx-install" mine
  IfFileExists "$INSTDIR\data\*.*" 0 mine
    Abort "This folder already contains data. Choose a clean installation location."
  mine:
  IfFileExists "$INSTDIR\current\rustyfiles.exe" 0 current
    MessageBox MB_OK "Please uninstall your previous SpyxFiles beta through Installed Apps before installing 1.3.17. Back up any settings you want to keep first." /SD IDOK
    SetErrorLevel 5
    Abort
  current:
  IfFileExists "$INSTDIR\.spyx-install" 0 install
  ExecWait '"$INSTDIR\current\spyxfiles.exe" --spyx-close'
  Sleep 2500
  install:
  SetOutPath "$INSTDIR\current"
  File /oname=spyxfiles.exe "${RELEASEDIR}\rustyfiles.exe"
  File "${RELEASEDIR}\directlook.exe"
  File /oname=spyxfiles-shellguard.exe "${RELEASEDIR}\rustyfiles-shellguard.exe"
  File /oname=spyxfiles-elevated.exe "${RELEASEDIR}\rustyfiles-elevated.exe"
  File /oname=spyxfiles_dialog.dll "${RELEASEDIR}\rustyfiles_dialog.dll"
  File "${RELEASEDIR}\SpyxGameMode.exe"
  File /oname=LICENSE.txt "LICENSE"
  SetOutPath "$INSTDIR"
  File /oname=SpyxFiles.exe "${RELEASEDIR}\rustyfiles-launcher.exe"
  FileOpen $0 "$INSTDIR\.portable" w
  FileClose $0
  FileOpen $0 "$INSTDIR\.spyx-install" w
  FileWrite $0 "SpyxFiles"
  FileClose $0
  CreateDirectory "$INSTDIR\data"
  IfFileExists "$INSTDIR\data\settings.toml" keep
  FileOpen $0 "$INSTDIR\data\settings.toml" w
  ${If} $Route == 1
    FileWrite $0 "catch_explorer_windows = true$\r$\n"
  ${Else}
    FileWrite $0 "catch_explorer_windows = false$\r$\n"
  ${EndIf}
  ${If} $Dock == 1
    FileWrite $0 "dock_enabled = true$\r$\ndock_one_switch = true$\r$\ndock_own_start = true$\r$\nshell_win_key = true$\r$\n"
  ${EndIf}
  FileClose $0
  keep:
  ${If} $Shortcut == 1
    CreateShortcut "$DESKTOP\SpyxFiles.lnk" "$INSTDIR\SpyxFiles.exe"
  ${EndIf}
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\SpyxFiles.lnk" "$INSTDIR\SpyxFiles.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "SpyxFiles"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "1.3.17"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\SpyxFiles.exe"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  IfSilent 0 +2
    Exec '"$INSTDIR\SpyxFiles.exe"'
SectionEnd
Section "Uninstall"
  SetOutPath "$TEMP"
  ReadRegStr $0 HKCU "${KEY}" "InstallLocation"
  StrCmp $0 $INSTDIR 0 invalid
  IfFileExists "$INSTDIR\.spyx-install" clean invalid
  invalid:
    SetErrorLevel 2
    Abort "Cannot verify this SpyxFiles installation."
  clean:
    ExecWait '"$INSTDIR\current\spyxfiles.exe" --spyx-uninstall' $0
    StrCmp $0 0 removegame integrationerror
  removegame:
    IfFileExists "$INSTDIR\current\SpyxGameMode.exe" 0 prepare
    ClearErrors
    ExecWait '"$INSTDIR\current\SpyxGameMode.exe" --uninstall' $0
    IfErrors integrationerror
    StrCmp $0 0 prepare
  integrationerror:
    MessageBox MB_OK "Windows could not remove the integration. Allow helper removal and retry uninstall." /SD IDOK
    SetErrorLevel 3
    Abort
  prepare:
    StrCpy $1 80
  waitclose:
    Sleep 250
    ClearErrors
    Delete "$INSTDIR\current\spyxfiles.exe"
    IfErrors 0 done
    IntOp $1 $1 - 1
    IntCmp $1 0 prompt prompt waitclose
  prompt:
    MessageBox MB_RETRYCANCEL "Close SpyxFiles and finish any transfers, then click Retry." /SD IDCANCEL IDRETRY prepare
    SetErrorLevel 4
    Abort
  done:
  Delete /REBOOTOK "$INSTDIR\current\SpyxGameMode.exe"
  Delete "$DESKTOP\SpyxFiles.lnk"
  Delete "$INSTDIR\.portable"
  Delete "$INSTDIR\.spyx-install"
  RMDir /r /REBOOTOK "$INSTDIR\data"
  RMDir /r /REBOOTOK "$LOCALAPPDATA\SpyxFiles\dialog"
  Delete "$LOCALAPPDATA\SpyxFiles\dialog.log"
  Delete "$LOCALAPPDATA\SpyxFiles\dialog-windows-apps.txt"
  RMDir /r "$LOCALAPPDATA\SpyxFiles\bench"
  RMDir "$LOCALAPPDATA\SpyxFiles"

  Delete "$INSTDIR\current\spyxfiles_dialog.dll"
  Delete "$INSTDIR\current\spyxfiles-shellguard.exe"
  Delete "$INSTDIR\current\spyxfiles-elevated.exe"
  Delete /REBOOTOK "$INSTDIR\current\directlook.exe"
  Delete "$INSTDIR\current\LICENSE.txt"
  Delete "$INSTDIR\current\LICENSE"
  RMDir /REBOOTOK "$INSTDIR\current"
  Delete "$INSTDIR\SpyxFiles.exe"
  Delete "$SMPROGRAMS\SpyxFiles.lnk"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /REBOOTOK "$INSTDIR"
SectionEnd
