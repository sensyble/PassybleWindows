; Passyble: hooks for Tauri's NSIS installer (bundle.windows.nsis.installerHooks in tauri.conf.json).
;
; The product is "Passyble" (earlier "SenPass", before that "Pass"), but the executable, the data
; folders, the autostart value, the native messaging host and the URL scheme keep their "Pass"
; names so existing installs, vaults and browser pairing keep working.
;
; On top of Tauri's template these hooks:
; * install: use %LOCALAPPDATA%\Programs\Passyble, and replace installs made under the earlier
;   product names (silently, keeping vaults and settings; autostart and shortcuts carry over).
; * install: when Passyble is open, ask first, with a "Close Passyble" button (PassAskClose). Silent
;   and passive runs (the updater) never ask.
; * install / uninstall: end Pass.exe, pass-native-host.exe, passyble-mcp.exe and bin\passyble.exe
;   of this install (see PassCloseExe for why the template's own check can't).
; * install: put <install>\bin (the command-line tool, nothing else) on the user's PATH; uninstall
;   (not an update): take it off. Pass.exe does the PATH edit (--cli-path add / remove,
;   Windows/platform/src/user_path.rs): NSIS strings are cut at NSIS_MAX_STRLEN, and writing such
;   a string back has emptied or shortened many users' PATH. Here PATH is never read or written.
; * install: register the otpauth:// URL protocol per user when no other app handles it.
; * uninstall (not an update): unregister the Windows passkey provider and the native messaging
;   hosts, and remove the "Pass" autostart and otpauth entries that point at this install. With
;   "Delete the application data" ticked, remove settings, logs and Hello data, never vault files.
;
; This file is included before the template defines PRODUCTNAME / MAINBINARYNAME and declares its
; variables: functions here use literal names; the NSIS_HOOK_* macros expand later, where those exist.

; The program PassCloseExe is closing, by name, for its log lines and message box.
Var PassCloseName

; Texts of the message boxes, in every installer language. UTF-8 (this file stays ASCII: makensis
; reads a file without a byte order mark in the system code page).
!include /CHARSET=UTF8 "${__FILEDIR__}\nsis-lang\Passyble.nsh"

!define PASS_HOST_EXE "pass-native-host.exe"
!define PASS_MCP_EXE "passyble-mcp.exe"
; The command-line tool, in a folder of its own that goes on PATH (tauri.bundle.conf.json resources).
!define PASS_CLI_DIR "bin"
!define PASS_CLI_EXE "passyble.exe"
; Pass.exe's argument for the PATH step (cli_tool.rs).
!define PASS_CLI_PATH_ARG "--cli-path"
!define PASS_NM_CHROME "Software\Google\Chrome\NativeMessagingHosts\com.sensyble.pass"
!define PASS_NM_EDGE "Software\Microsoft\Edge\NativeMessagingHosts\com.sensyble.pass"
!define PASS_NM_BRAVE "Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\com.sensyble.pass"
!define PASS_NM_CHROMIUM "Software\Chromium\NativeMessagingHosts\com.sensyble.pass"
!define PASS_NM_FIREFOX "Software\Mozilla\NativeMessagingHosts\com.sensyble.pass"
; "Start with Windows" (autostart.rs).
!define PASS_RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define PASS_RUN_VALUE "Pass"
; Where installs under an earlier product name keep their uninstall entry and folder.
!define PASS_UNINSTKEY_ROOT "Software\Microsoft\Windows\CurrentVersion\Uninstall"
!define PASS_MANUKEY "Software\Sensyble"

; 1 when an earlier install had a shortcut that its uninstaller removed.
Var PassOldStartMenu
Var PassOldDesktop
; Scratch: the old install had that shortcut before its uninstaller ran.
Var PassHadStartMenu
Var PassHadDesktop

; Closing the running programs of an install, before its files are replaced or removed.
;
; Release builds of Pass.exe, pass-native-host.exe and passyble-mcp.exe harden their process DACL
; (Core/agent/src/harden.rs), so Restart Manager (used by the template's CheckIfAppIsRunning)
; can't shut them down and the template aborted with "Failed to kill ...".
;
; PassCloseExe ends the processes whose image is exactly <dir>\<exe> (same user; a program of the
; same name elsewhere is left alone) with TerminateProcess, which the hardened DACL allows. Pass.exe
; has no quit request (closing its windows only hides it in the tray; vault changes are saved when
; made), but in an update it quits by itself, so it gets up to 5 s first. A file still in use is
; renamed to <exe>.<n>.old (Windows allows renaming a running program's file) so the new one can
; be written; the .old files are deleted at the next install or uninstall. Only if that fails does
; an interactive setup ask to close the program (Retry / Cancel); silent and passive runs carry on.
;
; Parameters (set by PASS_CLOSE_EXE): PassCloseDir, PassCloseFile, PassCloseName, PassCloseGrace
; (1: wait for the program to quit by itself first), PassCloseMayAsk (1: interactive run).
; Result: PassCloseResult, "ok" or "cancel".
Var PassCloseDir
Var PassCloseFile
Var PassCloseGrace
Var PassCloseMayAsk
Var PassCloseResult
; Internal: the long path compared with each process' image, end (1) or only count (0) matches, count.
Var PassClosePath
Var PassCloseEnd
Var PassCloseFound

!define PASS_INVALID_HANDLE -1
!define PASS_TH32CS_SNAPPROCESS 2
; SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE: what harden.rs leaves.
!define PASS_PROCESS_ACCESS 0x00101001
!define PASS_MOVEFILE_DELAY_UNTIL_REBOOT 4

!macro PASS_CLOSE_FUNCTIONS un
  ; Counts the processes whose image is $PassClosePath and, with PassCloseEnd 1, ends them.
  Function ${un}PassFindProcesses
    Push $0
    Push $1
    Push $2
    Push $3
    Push $4
    Push $5
    Push $6
    Push $7
    StrCpy $PassCloseFound 0
    System::Call 'kernel32::CreateToolhelp32Snapshot(i ${PASS_TH32CS_SNAPPROCESS}, i 0) p .r0'
    ${If} $0 P<> ${PASS_INVALID_HANDLE}
      ; PROCESSENTRY32W; &l4 stores the structure's size in dwSize.
      System::Call '*(&l4, i, i, p, i, i, i, i, i, &w260) p .r1'
      System::Call 'kernel32::Process32FirstW(p r0, p r1) i .r2'
      ${DoWhile} $2 <> 0
        System::Call '*$1(i, i, i .r3, p, i, i, i, i, i, &w260 .r4)'
        ${If} $4 == $PassCloseFile
          System::Call 'kernel32::OpenProcess(i ${PASS_PROCESS_ACCESS}, i 0, i r3) p .r5'
          ${If} $5 P<> 0
            System::Call 'kernel32::QueryFullProcessImageNameW(p r5, i 0, w .r6, *i ${NSIS_MAX_STRLEN}) i .r7'
            ${If} $7 <> 0
              System::Call 'kernel32::GetLongPathNameW(w r6, w .r4, i ${NSIS_MAX_STRLEN}) i .r7'
              ${IfThen} $7 <> 0 ${|} StrCpy $6 $4 ${|}
              ${If} $6 == $PassClosePath
                IntOp $PassCloseFound $PassCloseFound + 1
                ${If} $PassCloseEnd = 1
                  System::Call 'kernel32::TerminateProcess(p r5, i 1) i .r7'
                  System::Call 'kernel32::WaitForSingleObject(p r5, i 3000) i .r7'
                ${EndIf}
              ${EndIf}
            ${EndIf}
            System::Call 'kernel32::CloseHandle(p r5)'
          ${EndIf}
        ${EndIf}
        System::Call 'kernel32::Process32NextW(p r0, p r1) i .r2'
      ${Loop}
      System::Free $1
      System::Call 'kernel32::CloseHandle(p r0)'
    ${EndIf}
    Pop $7
    Pop $6
    Pop $5
    Pop $4
    Pop $3
    Pop $2
    Pop $1
    Pop $0
  FunctionEnd

  Function ${un}PassCloseExe
    Push $0
    Push $1
    Push $2
    StrCpy $PassCloseResult "ok"
    StrCpy $0 "$PassCloseDir\$PassCloseFile"
    ${IfNot} ${FileExists} $0
      Goto pass_close_done
    ${EndIf}
    ; Images are compared in long form.
    System::Call 'kernel32::GetLongPathNameW(w r0, w .r1, i ${NSIS_MAX_STRLEN}) i .r2'
    ${IfThen} $2 <> 0 ${|} StrCpy $0 $1 ${|}
    StrCpy $PassClosePath $0

    ${If} $PassCloseGrace = 1
      StrCpy $PassCloseEnd 0
      StrCpy $1 0
      ${Do}
        Call ${un}PassFindProcesses
        ${If} $PassCloseFound = 0
        ${OrIf} $1 >= 10
          ${ExitDo}
        ${EndIf}
        Sleep 500
        IntOp $1 $1 + 1
      ${Loop}
    ${EndIf}

    pass_close_retry:
    StrCpy $PassCloseEnd 1
    StrCpy $1 0
    ${Do}
      Call ${un}PassFindProcesses
      ${If} $PassCloseFound > 0
        DetailPrint "Closed $PassCloseName ($0, $PassCloseFound running)"
      ${EndIf}
      ClearErrors
      FileOpen $2 $0 a
      ${IfNot} ${Errors}
        FileClose $2
        Goto pass_close_done
      ${EndIf}
      IntOp $1 $1 + 1
      ${If} $1 >= 6
        ${ExitDo}
      ${EndIf}
      Sleep 500
    ${Loop}

    ; Still in use: move it aside, so the new file can be written (or the folder emptied).
    System::Call 'kernel32::GetTickCount() i .r2'
    StrCpy $1 "$0.$2.old"
    ClearErrors
    Rename $0 $1
    ${IfNot} ${Errors}
      DetailPrint "$PassCloseName is still in use: moved $0 aside as $1"
      ; Deleted at the next restart if the setup may schedule that (admin), else by PASS_DELETE_MOVED_ASIDE.
      System::Call 'kernel32::MoveFileExW(w r1, p 0, i ${PASS_MOVEFILE_DELAY_UNTIL_REBOOT}) i .r2'
      Goto pass_close_done
    ${EndIf}

    ${If} $PassCloseMayAsk = 1
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(passStillRunning)" /SD IDCANCEL IDRETRY pass_close_retry
      StrCpy $PassCloseResult "cancel"
    ${Else}
      DetailPrint "$PassCloseName could not be closed ($0)"
    ${EndIf}

    pass_close_done:
    Pop $2
    Pop $1
    Pop $0
  FunctionEnd
!macroend
!insertmacro PASS_CLOSE_FUNCTIONS ""
!insertmacro PASS_CLOSE_FUNCTIONS "un."

; "Passyble is open": Close Passyble or Cancel, when Pass.exe of $INSTDIR runs. Close ends it, also one that hangs.
; Asked at most once: the browser extension may start Passyble again before the files are copied.
; Result: PassCloseResult, "ok" or "cancel".
Var PassCloseAgreed
!define PASS_CLOSE_BUTTON 101
!define PASS_TDCBF_CANCEL 8
!define PASS_TD_WARNING_ICON 0xFFFF
Function PassAskClose
  Push $0
  Push $1
  Push $2
  Push $3
  Push $4
  Push $5
  Push $6
  Push $7
  StrCpy $PassCloseResult "ok"
  ${If} $PassCloseAgreed == 1
    Goto pass_ask_done
  ${EndIf}
  StrCpy $PassCloseFile "Pass.exe"
  StrCpy $PassClosePath "$INSTDIR\$PassCloseFile"
  System::Call 'kernel32::GetLongPathNameW(w "$PassClosePath", w .r1, i ${NSIS_MAX_STRLEN}) i .r2'
  ${If} $2 = 0
    Goto pass_ask_done
  ${EndIf}
  StrCpy $PassClosePath $1
  StrCpy $PassCloseEnd 0
  Call PassFindProcesses
  ${If} $PassCloseFound = 0
    Goto pass_ask_done
  ${EndIf}

  ; TASKDIALOGCONFIG (32-bit, 96 bytes). A message box can't name its buttons.
  StrCpy $0 "$(passOpenTitle)"
  StrCpy $1 "$(passOpenText)"
  StrCpy $2 "$(passOpenClose)"
  System::Call '*(&w256 r0) p .r3'
  System::Call '*(&w512 r1) p .r4'
  System::Call '*(&w128 r2) p .r5'
  System::Call '*(&w32 "Passyble") p .r2'
  System::Call '*(i ${PASS_CLOSE_BUTTON}, p r5) p .r6'
  StrCpy $1 0
  System::Call 'user32::IsWindowVisible(p $HWNDPARENT) i .r0'
  ${IfThen} $0 <> 0 ${|} StrCpy $1 $HWNDPARENT ${|}
  System::Call '*(i 96, p r1, p 0, i 0, i ${PASS_TDCBF_CANCEL}, p r2, p ${PASS_TD_WARNING_ICON}, p r3, p r4, i 1, p r6, i ${PASS_CLOSE_BUTTON}, i 0, p 0, i 0, p 0, p 0, p 0, p 0, p 0, p 0, p 0, p 0, i 0) p .r7'
  StrCpy $1 0
  StrCpy $0 "error"
  System::Call 'comctl32::TaskDialogIndirect(p r7, *i .r1, p 0, p 0) i .r0'
  System::Free $7
  System::Free $6
  System::Free $5
  System::Free $4
  System::Free $3
  System::Free $2
  ${If} $0 != 0
    StrCpy $1 0
    MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "$(passOpenTitle)$\n$\n$(passOpenText)" /SD IDCANCEL IDCANCEL pass_ask_answered
    StrCpy $1 ${PASS_CLOSE_BUTTON}
    pass_ask_answered:
  ${EndIf}

  ${If} $1 = ${PASS_CLOSE_BUTTON}
    StrCpy $PassCloseAgreed 1
    StrCpy $PassCloseDir "$INSTDIR"
    StrCpy $PassCloseName "Passyble"
    StrCpy $PassCloseGrace 0
    StrCpy $PassCloseMayAsk 1
    Call PassCloseExe
  ${Else}
    StrCpy $PassCloseResult "cancel"
  ${EndIf}

  pass_ask_done:
  Pop $7
  Pop $6
  Pop $5
  Pop $4
  Pop $3
  Pop $2
  Pop $1
  Pop $0
FunctionEnd

; Closes <dir>\<exe> (PassCloseExe). Aborts the setup only when the user cancelled.
!macro PASS_CLOSE_EXE dir exe name grace
  StrCpy $PassCloseDir "${dir}"
  StrCpy $PassCloseFile "${exe}"
  StrCpy $PassCloseName "${name}"
  StrCpy $PassCloseGrace ${grace}
  StrCpy $PassCloseMayAsk 1
  ${If} ${Silent}
  ${OrIf} $PassiveMode = 1
    StrCpy $PassCloseMayAsk 0
  ${EndIf}
  !ifdef __UNINSTALL__
    Call un.PassCloseExe
  !else
    Call PassCloseExe
  !endif
  ${If} $PassCloseResult == "cancel"
    Abort
  ${EndIf}
!macroend

; Closes everything of this install that may be running.
!macro PASS_CLOSE_RUNNING
  !insertmacro PASS_CLOSE_EXE "$INSTDIR" "${MAINBINARYNAME}.exe" "${PRODUCTNAME}" $UpdateMode
  !insertmacro PASS_CLOSE_EXE "$INSTDIR" "${PASS_HOST_EXE}" "$(passBrowserConnection)" 0
  !insertmacro PASS_CLOSE_EXE "$INSTDIR" "${PASS_MCP_EXE}" "$(passAiConnector)" 0
  !insertmacro PASS_CLOSE_EXE "$INSTDIR\${PASS_CLI_DIR}" "${PASS_CLI_EXE}" "$(passCommandLineTool)" 0
!macroend

; Puts <install>\bin on the user's PATH, or takes it off (Pass.exe --cli-path add / remove). Never
; fails the setup: without it, the Developer page shows how to add the folder by hand.
!macro PASS_CLI_PATH action
  ${If} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" ${PASS_CLI_PATH_ARG} ${action}' $R7
    DetailPrint "Command-line tool PATH ${action}: exit code $R7"
  ${EndIf}
!macroend

; Deletes the files PassCloseExe moved aside in <dir> earlier (those still in use stay).
!macro PASS_DELETE_MOVED_ASIDE dir
  Delete "${dir}\*.exe.*.old"
!macroend

; Deletes HKCU\<key> if its default value is <manifest>.
!macro PASS_UNREGISTER_HOST key manifest
  ReadRegStr $R7 HKCU "${key}" ""
  ${If} $R7 == "${manifest}"
    DeleteRegKey HKCU "${key}"
  ${EndIf}
!macroend

; Install folder: %LOCALAPPDATA%\Programs\Passyble, not Tauri's default %LOCALAPPDATA%\<product>
; and not %LOCALAPPDATA%\Pass (the data folder). The directory page shows it via .onGUIInit;
; silent installs (no GUI) are redirected in the install section. An earlier install location
; (registry) or a folder picked on the directory page is kept.
!define PASS_PROGRAM_DIR "$LOCALAPPDATA\Programs\Passyble"
!define MUI_CUSTOMFUNCTION_GUIINIT PassGuiInit
Function PassGuiInit
  ${If} $INSTDIR == "$LOCALAPPDATA\Passyble"
  ${OrIf} $INSTDIR == "$LOCALAPPDATA\Pass"
    StrCpy $INSTDIR "${PASS_PROGRAM_DIR}"
  ${EndIf}
  ; Before the first page: a reinstall runs the installed version's uninstaller, which closes Passyble unasked.
  ; Not in a passive run (/P, the updater); a silent one has no window and never gets here.
  Push $0
  ClearErrors
  ${GetOptions} $CMDLINE "/P" $0
  ${If} ${Errors}
    Call PassAskClose
    ${If} $PassCloseResult == "cancel"
      Quit
    ${EndIf}
  ${EndIf}
  ClearErrors
  Pop $0
FunctionEnd

; otpauth:// links open Passyble, unless another app already handles them. The same values as
; otpauth_handler.rs, whose test keeps them in step.
!macro PASS_REGISTER_OTPAUTH
  ReadRegStr $R7 HKCR "otpauth\shell\open\command" ""
  ${If} $R7 == ""
    WriteRegStr HKCU "Software\Classes\otpauth" "" "URL:otpauth"
    WriteRegStr HKCU "Software\Classes\otpauth" "URL Protocol" ""
    WriteRegStr HKCU "Software\Classes\otpauth\DefaultIcon" "" '"$INSTDIR\${MAINBINARYNAME}.exe",0'
    WriteRegStr HKCU "Software\Classes\otpauth\shell\open\command" "" '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
  ${EndIf}
!macroend

; Removes installs made under the earlier product names ("SenPass", then "Pass") with their own
; uninstallers, silently. Vaults, settings and Hello data stay. The old uninstaller also deletes
; the "Pass" autostart value, so it is written again for the new Pass.exe when it was set. An old
; install in this very folder is overwritten instead: only its entries are dropped.
!macro PASS_REMOVE_PRE_RENAME_INSTALLS
  StrCpy $PassOldStartMenu 0
  StrCpy $PassOldDesktop 0
  StrCpy $R6 0
  pass_old_install_next:
    ${If} $R6 = 0
      StrCpy $R5 "SenPass"
    ${ElseIf} $R6 = 1
      StrCpy $R5 "Pass"
    ${Else}
      Goto pass_old_install_done
    ${EndIf}
    IntOp $R6 $R6 + 1

    ReadRegStr $9 HKCU "${PASS_UNINSTKEY_ROOT}\$R5" "Publisher"
    ReadRegStr $R9 HKCU "${PASS_MANUKEY}\$R5" ""
    ${If} $9 != "Sensyble"
    ${OrIf} $R9 == ""
      Goto pass_old_install_next
    ${EndIf}

    ${If} $R9 == $INSTDIR
      ; Same folder: this install replaces the files; drop the old entries.
      DetailPrint "Replacing the previous version ($R5) in $R9"
      ${If} ${FileExists} "$SMPROGRAMS\$R5.lnk"
        Delete "$SMPROGRAMS\$R5.lnk"
        StrCpy $PassOldStartMenu 1
      ${EndIf}
      ${If} ${FileExists} "$DESKTOP\$R5.lnk"
        Delete "$DESKTOP\$R5.lnk"
        StrCpy $PassOldDesktop 1
      ${EndIf}
      DeleteRegKey HKCU "${PASS_UNINSTKEY_ROOT}\$R5"
      DeleteRegKey HKCU "${PASS_MANUKEY}\$R5"
      DeleteRegValue HKCU "${PASS_RUN_KEY}" "$R5"
      Goto pass_old_install_next
    ${EndIf}

    ${IfNot} ${FileExists} "$R9\uninstall.exe"
      Goto pass_old_install_next
    ${EndIf}

    DetailPrint "Removing the previous version ($R5) from $R9"
    ReadRegStr $R8 HKCU "${PASS_RUN_KEY}" "${PASS_RUN_VALUE}"
    ; Shortcuts the old uninstaller removes come back as "Passyble".
    StrCpy $PassHadStartMenu 0
    StrCpy $PassHadDesktop 0
    ${If} ${FileExists} "$SMPROGRAMS\$R5.lnk"
      StrCpy $PassHadStartMenu 1
    ${EndIf}
    ${If} ${FileExists} "$DESKTOP\$R5.lnk"
      StrCpy $PassHadDesktop 1
    ${EndIf}
    !insertmacro PASS_CLOSE_EXE "$R9" "${MAINBINARYNAME}.exe" "$R5" 0
    !insertmacro PASS_CLOSE_EXE "$R9" "${PASS_HOST_EXE}" "$(passOldBrowserConnection)" 0
    ; _?= runs the uninstaller in place and waits for it (it can't delete itself then).
    ExecWait '"$R9\uninstall.exe" /S _?=$R9' $9
    DetailPrint "Previous version uninstaller exit code: $9"
    Delete "$R9\uninstall.exe"
    RMDir "$R9"
    DeleteRegKey HKCU "${PASS_MANUKEY}\$R5"
    ${If} $PassHadStartMenu = 1
    ${AndIfNot} ${FileExists} "$SMPROGRAMS\$R5.lnk"
      StrCpy $PassOldStartMenu 1
    ${EndIf}
    ${If} $PassHadDesktop = 1
    ${AndIfNot} ${FileExists} "$DESKTOP\$R5.lnk"
      StrCpy $PassOldDesktop 1
    ${EndIf}
    ${If} $R8 != ""
      WriteRegStr HKCU "${PASS_RUN_KEY}" "${PASS_RUN_VALUE}" '"$INSTDIR\${MAINBINARYNAME}.exe" --background'
    ${EndIf}
    Goto pass_old_install_next
  pass_old_install_done:
  DeleteRegKey /ifempty HKCU "${PASS_MANUKEY}"
!macroend

!macro NSIS_HOOK_PREINSTALL
  ${If} $INSTDIR == "$LOCALAPPDATA\${PRODUCTNAME}"
  ${OrIf} $INSTDIR == "$LOCALAPPDATA\Pass"
    StrCpy $INSTDIR "${PASS_PROGRAM_DIR}"
    SetOutPath $INSTDIR
    ; The template's SetOutPath created the default folder; drop it if empty.
    RMDir "$LOCALAPPDATA\${PRODUCTNAME}"
  ${EndIf}
  ; Opened since the first page, or another folder was picked.
  ${IfNot} ${Silent}
  ${AndIf} $PassiveMode <> 1
    Call PassAskClose
    ${If} $PassCloseResult == "cancel"
      Abort
    ${EndIf}
  ${EndIf}
  !insertmacro PASS_REMOVE_PRE_RENAME_INSTALLS
  !insertmacro PASS_CLOSE_RUNNING
  !insertmacro PASS_DELETE_MOVED_ASIDE "$INSTDIR"
  !insertmacro PASS_DELETE_MOVED_ASIDE "$INSTDIR\${PASS_CLI_DIR}"
!macroend

; In update mode the template creates no shortcuts, so bring back the ones the old install had.
!macro NSIS_HOOK_POSTINSTALL
  !insertmacro PASS_REGISTER_OTPAUTH
  ; Also in update mode: an install from before the tool gets the folder on its first update.
  !insertmacro PASS_CLI_PATH "add"
  ${If} $PassOldStartMenu = 1
  ${AndIfNot} ${FileExists} "$SMPROGRAMS\${PRODUCTNAME}.lnk"
    CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  ${EndIf}
  ${If} $PassOldDesktop = 1
  ${AndIfNot} ${FileExists} "$DESKTOP\${PRODUCTNAME}.lnk"
    CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
    !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro PASS_CLOSE_RUNNING
  ; Remove the Windows passkey provider registration (a no-op if never turned on). Updates keep it.
  ${If} $UpdateMode <> 1
  ${AndIf} ${FileExists} "$INSTDIR\${MAINBINARYNAME}.exe"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --passkey-setup remove' $R7
    DetailPrint "Passkey provider cleanup exit code: $R7"
  ${EndIf}
  ; Updates keep the folder on PATH.
  ${If} $UpdateMode <> 1
    !insertmacro PASS_CLI_PATH "remove"
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    !insertmacro PASS_UNREGISTER_HOST "${PASS_NM_CHROME}" "$INSTDIR\com.sensyble.pass.json"
    !insertmacro PASS_UNREGISTER_HOST "${PASS_NM_EDGE}" "$INSTDIR\com.sensyble.pass.json"
    !insertmacro PASS_UNREGISTER_HOST "${PASS_NM_BRAVE}" "$INSTDIR\com.sensyble.pass.json"
    !insertmacro PASS_UNREGISTER_HOST "${PASS_NM_CHROMIUM}" "$INSTDIR\com.sensyble.pass.json"
    !insertmacro PASS_UNREGISTER_HOST "${PASS_NM_FIREFOX}" "$INSTDIR\com.sensyble.pass.firefox.json"
    Delete "$INSTDIR\com.sensyble.pass.json"
    Delete "$INSTDIR\com.sensyble.pass.firefox.json"
    Delete "$INSTDIR\.pass-write-test"
    !insertmacro PASS_DELETE_MOVED_ASIDE "$INSTDIR\${PASS_CLI_DIR}"
    RMDir "$INSTDIR\${PASS_CLI_DIR}"
    !insertmacro PASS_DELETE_MOVED_ASIDE "$INSTDIR"
    RMDir "$INSTDIR"

    ReadRegStr $R7 HKCU "${PASS_RUN_KEY}" "${PASS_RUN_VALUE}"
    ${If} $R7 == '"$INSTDIR\${MAINBINARYNAME}.exe" --background'
      DeleteRegValue HKCU "${PASS_RUN_KEY}" "${PASS_RUN_VALUE}"
    ${EndIf}

    ReadRegStr $R7 HKCU "Software\Classes\otpauth\shell\open\command" ""
    ${If} $R7 == '"$INSTDIR\${MAINBINARYNAME}.exe" "%1"'
      DeleteRegKey HKCU "Software\Classes\otpauth"
    ${EndIf}

    ${If} $DeleteAppDataCheckboxState = 1
      SetShellVarContext current
      ; Settings only: the default vault pass.vault lives here too and stays.
      Delete "$APPDATA\Pass\settings.json"
      Delete "$APPDATA\Pass\settings.json.tmp"
      Delete "$APPDATA\Pass\settings.json.pre-vaults"
      RMDir "$APPDATA\Pass"
      ; Logs, Hello unlock blobs, fallback host manifests. The vaults\ folder stays.
      RMDir /r "$LOCALAPPDATA\Pass\logs"
      RMDir /r "$LOCALAPPDATA\Pass\hello"
      RMDir /r "$LOCALAPPDATA\Pass\native-messaging"
      Delete "$LOCALAPPDATA\Pass\.show-on-start"
      RMDir "$LOCALAPPDATA\Pass"
    ${EndIf}
  ${EndIf}
!macroend
