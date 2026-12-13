!macro NSIS_HOOK_PREINSTALL
	ReadRegStr $0 SHCTX "${UNINSTKEY}" "MainBinaryName"
	${If} $0 == "UrodLauncher.exe"
		WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"
	${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
	nsExec::ExecToLog '"$INSTDIR\urodlauncher.exe" --register-path'
!macroend

!macro NSIS_HOOK_PREUNINSTALL
	nsExec::ExecToLog '"$INSTDIR\urodlauncher.exe" --unregister-path'
!macroend
