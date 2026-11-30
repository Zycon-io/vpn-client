; Installer NSIS: registra il servizio zycon-vpnd (LocalSystem, avvio automatico).
; I comandi `install`/`uninstall` sono del servizio.

!macro NSIS_HOOK_PREINSTALL
  ; Aggiornamento: il servizio in esecuzione tiene aperto zycon-vpnd.exe.
  IfFileExists "$INSTDIR\zycon-vpnd.exe" 0 +3
    nsExec::ExecToLog '"$INSTDIR\zycon-vpnd.exe" uninstall'
    Pop $0
!macroend

!macro NSIS_HOOK_POSTINSTALL
  nsExec::ExecToLog '"$INSTDIR\zycon-vpnd.exe" install'
  Pop $0
  StrCmp $0 "0" +2
    MessageBox MB_ICONEXCLAMATION|MB_OK "Il servizio Zycon VPN non si è avviato (codice $0). Vedi %ProgramData%\zycon-vpnd\zycon-vpnd.log" /SD IDOK
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::ExecToLog '"$INSTDIR\zycon-vpnd.exe" uninstall'
  Pop $0
!macroend
