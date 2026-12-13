!macro NSIS_HOOK_PREINSTALL
	ReadRegStr $0 SHCTX "${UNINSTKEY}" "MainBinaryName"
	${If} $0 == "UrodLauncher.exe"
		WriteRegStr SHCTX "${UNINSTKEY}" "MainBinaryName" "${MAINBINARYNAME}.exe"
	${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
	nsExec::ExecToLog '"$INSTDIR\urodlauncher.exe" --register-path'
	Pop $0
	${If} $0 != 0
		Abort "UrodLauncher CLI PATH registration failed (exit code $0)."
	${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
	nsExec::ExecToLog '"$INSTDIR\urodlauncher.exe" --unregister-path'
!macroend
