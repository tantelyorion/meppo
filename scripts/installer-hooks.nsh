; Hooks NSIS de Tauri 2 (bundle.windows.nsis.installerHooks)
!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Initialisation de PostgreSQL..."
  nsExec::ExecToLog 'powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$INSTDIR\resources\postinstall.ps1" -InstallDir "$INSTDIR"'
  Pop $0
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "PostgreSQL n'a pas pu être initialisé automatiquement (code $0). Ouvrez MEPPO puis la page Services pour le configurer."
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec 'sc stop MEPPO-PostgreSQL'
  nsExec::Exec 'sc delete MEPPO-PostgreSQL'
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ; Les projets (%USERPROFILE%\MEPPO\Projects) ne sont jamais supprimés.
  ${IfNot} ${Silent}
    ReadEnvStr $R0 PROGRAMDATA
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Supprimer aussi les données PostgreSQL, sauvegardes et journaux ($R0\MEPPO) ?$\r$\n$\r$\nCette action est définitive." IDNO keep_data
    MessageBox MB_YESNO|MB_ICONSTOP|MB_DEFBUTTON2 "Confirmation : toutes les bases de données MEPPO seront perdues. Continuer ?" IDNO keep_data
    RMDir /r "$R0\MEPPO"
    keep_data:
  ${EndIf}
!macroend
