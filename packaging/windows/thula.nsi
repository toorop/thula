; The installer for Windows, for one user: no administrator needed.
;   makensis -DVERSION=0.1.0 -DFILES=folder -DOUT=Thula-Setup.exe packaging/windows/thula.nsi
; FILES holds Thula.exe, its .dll files and Licences.txt.

Target amd64-unicode
SetCompressor /SOLID lzma
SetCompressorDictSize 64
RequestExecutionLevel user
ManifestDPIAware true

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

!define ENTRY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Thula"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define APPROVED "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"

Name "Thula"
OutFile "${OUT}"
; Not $LOCALAPPDATA\Thula: Windows ignores capitals, and the models are there.
InstallDir "$LOCALAPPDATA\Programs\Thula"
InstallDirRegKey HKCU "${ENTRY}" "InstallLocation"
BrandingText "Thula ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Thula"
VIAddVersionKey "FileDescription" "Thula Setup"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Thula"

!define MUI_ICON "..\..\crates\thula-window\icons\app.ico"
!define MUI_UNICON "..\..\crates\thula-window\icons\app.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\Thula.exe"
; Its box for a "read me" is the simplest way to have a second one.
!define MUI_FINISHPAGE_SHOWREADME ""
!define MUI_FINISHPAGE_SHOWREADME_TEXT "$(DESKTOP)"
!define MUI_FINISHPAGE_SHOWREADME_FUNCTION Desktop
!define MUI_FINISHPAGE_SHOWREADME_NOTCHECKED

!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Windows chooses: the first one if it speaks neither.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"

LangString DESKTOP ${LANG_ENGLISH} "Put a shortcut on the desktop"
LangString DESKTOP ${LANG_FRENCH} "Mettre un raccourci sur le bureau"
LangString OPEN ${LANG_ENGLISH} "Thula is still running. Wait for the end of the dictation, or quit Thula, then try again."
LangString OPEN ${LANG_FRENCH} "Thula tourne encore. Attends la fin de la dictée, ou quitte Thula, puis réessaie."
LangString DATA ${LANG_ENGLISH} "Also delete your settings, your vocabulary, the recordings that failed and the downloaded models?"
LangString DATA ${LANG_FRENCH} "Supprimer aussi tes réglages, ton vocabulaire, les enregistrements qui ont échoué et les modèles téléchargés ?"

; Thula itself runs this with /S /UPDATE: see crates/thula/src/windows/update.rs. It comes back
; at the end, with the new version, or with the old one if something failed.
Var Update
Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    StrCpy $Update 1
  ${EndIf}
FunctionEnd
Function Return
  ${If} $Update == 1
    Exec '"$INSTDIR\Thula.exe"'
  ${EndIf}
FunctionEnd
Function .onInstSuccess
  Call Return
FunctionEnd
Function .onInstFailed
  Call Return
FunctionEnd

; Windows does not replace nor delete a program that runs.
!macro STOP un
Function ${un}Stop
  ; Without a window to ask in, it waits longer: a model may take a while to leave.
  StrCpy $2 10
  ${If} ${Silent}
    StrCpy $2 60
  ${EndIf}
  ${DoWhile} ${FileExists} "$INSTDIR\Thula.exe"
    ExecWait '"$INSTDIR\Thula.exe" quit'
    FindWindow $0 "Window Class" "thula"
    ${If} $0 <> 0
      SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=2000
    ${EndIf}
    ${For} $1 1 $2
      ClearErrors
      FileOpen $0 "$INSTDIR\Thula.exe" a
      ${IfNot} ${Errors}
        FileClose $0
        Return
      ${EndIf}
      Sleep 500
    ${Next}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(OPEN)" /SD IDCANCEL IDRETRY +2
    Abort
  ${Loop}
FunctionEnd
!macroend
!insertmacro STOP ""
!insertmacro STOP "un."

Section
  Call Stop
  SetOutPath "$INSTDIR"
  ; An older version may have had others.
  Delete "$INSTDIR\ggml*.dll"
  File "${FILES}\Thula.exe"
  File "${FILES}\*.dll"
  File "${FILES}\Licences.txt"
  ; A copy started from another folder would stay in place of this one.
  ExecWait '"$INSTDIR\Thula.exe" quit'

  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortCut "$SMPROGRAMS\Thula.lnk" "$INSTDIR\Thula.exe"
  WriteRegStr HKCU "${ENTRY}" "DisplayName" "Thula"
  WriteRegStr HKCU "${ENTRY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${ENTRY}" "Publisher" "Thula"
  WriteRegStr HKCU "${ENTRY}" "DisplayIcon" "$INSTDIR\Thula.exe"
  WriteRegStr HKCU "${ENTRY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${ENTRY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${ENTRY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${ENTRY}" "NoModify" 1
  WriteRegDWORD HKCU "${ENTRY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${ENTRY}" "EstimatedSize" $0

  ; What windows/autostart.rs would write, word for word: an antivirus stops a new program
  ; that does it by itself. Thula removes it when it starts, if the settings say so.
  WriteRegStr HKCU "${RUN}" "Thula" '"$INSTDIR\Thula.exe" daemon'
SectionEnd

Function Desktop
  CreateShortCut "$DESKTOP\Thula.lnk" "$INSTDIR\Thula.exe"
FunctionEnd

Section "Uninstall"
  Call un.Stop
  Delete "$INSTDIR\Thula.exe"
  Delete "$INSTDIR\ggml*.dll"
  Delete "$INSTDIR\libtranscribe.dll"
  Delete "$INSTDIR\libc++.dll"
  Delete "$INSTDIR\libunwind.dll"
  Delete "$INSTDIR\Licences.txt"
  Delete "$INSTDIR\Uninstall.exe"
  ; Only if nothing else is in it.
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Thula.lnk"
  Delete "$DESKTOP\Thula.lnk"
  DeleteRegValue HKCU "${RUN}" "Thula"
  DeleteRegValue HKCU "${APPROVED}" "Thula"
  DeleteRegKey HKCU "Software\Classes\AppUserModelId\Thula"
  DeleteRegKey HKCU "${ENTRY}"

  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(DATA)" /SD IDNO IDNO keep
    RMDir /r "$APPDATA\thula"
    RMDir /r "$LOCALAPPDATA\thula"
  keep:
SectionEnd
