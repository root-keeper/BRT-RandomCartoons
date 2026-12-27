Unicode True
RequestExecutionLevel user
SetCompressor zlib
Name "BRT™ RandomCartoons"
OutFile "../dist/v0.2.1-preview/BRT-RandomCartoons-v0.2.1-preview-windows-x86_64-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\BRT-RandomCartoons"
ShowInstDetails show
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "../target/x86_64-pc-windows-gnu/release/brt-randomcartoons.exe"
  File "../README.md"
  File "../LICENSE"
  File "../THIRD_PARTY_NOTICES.md"
  File "../CHANGELOG.md"
  SetOutPath "$INSTDIR\docs"
  File "../docs/ARCHITECTURE.md"
  File "../docs/BUILD.md"
  File "../docs/WINDOWS-VALIDATION.md"
  File "../docs/MIGRATION.md"
  File "../docs/DEPENDENCIES.md"
  SetOutPath "$INSTDIR\docs\screenshots"
  File "../docs/screenshots/release-transfer.png"
  File "../docs/screenshots/release-browser.png"
  File "../docs/screenshots/windows-tools.png"
  SetOutPath "$INSTDIR\legal"
  File /r "../target/legal/*"
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\BRT RandomCartoons.lnk" "$INSTDIR\brt-randomcartoons.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BRT-RandomCartoons" "DisplayName" "BRT™ RandomCartoons"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BRT-RandomCartoons" "DisplayVersion" "0.2.1-preview"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BRT-RandomCartoons" "UninstallString" '"$INSTDIR\Uninstall.exe"'
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Delete "$SMPROGRAMS\BRT RandomCartoons.lnk"
  Delete "$INSTDIR\brt-randomcartoons.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\CHANGELOG.md"
  Delete "$INSTDIR\docs\ARCHITECTURE.md"
  Delete "$INSTDIR\docs\BUILD.md"
  Delete "$INSTDIR\docs\WINDOWS-VALIDATION.md"
  Delete "$INSTDIR\docs\MIGRATION.md"
  Delete "$INSTDIR\docs\DEPENDENCIES.md"
  Delete "$INSTDIR\docs\screenshots\release-transfer.png"
  Delete "$INSTDIR\docs\screenshots\release-browser.png"
  Delete "$INSTDIR\docs\screenshots\windows-tools.png"
  RMDir "$INSTDIR\docs\screenshots"
  RMDir "$INSTDIR\docs"
  !include "../target/uninstall.nsh"
  Delete "$INSTDIR\Uninstall.exe"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\BRT-RandomCartoons"
  RMDir "$INSTDIR"
SectionEnd
