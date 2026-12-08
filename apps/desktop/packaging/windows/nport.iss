; The Windows installer: NPort-Setup-<version>-<target>.exe, built by desktop-build.yml with Inno Setup.
;
;   iscc /DVersion=3.1.0 /DArch=x64compatible /DTarget=windows-x86_64 /DStaging=0 /DSource=<dir> nport.iss
;
; Per user, into %LOCALAPPDATA%\Programs, and never anywhere else: the app updates itself by swapping
; its own exe (ADR-0082), which works only in a folder the user can write. Program Files would turn
; every update into a "download it by hand" link. So no admin prompt, and no directory page.
;
; <Source> holds nport-desktop.exe and the artwork make-art.ps1 draws (icon, wizard panel, header). The zip beside this installer stays:
; it is what installed copies download to update.

#if Staging == "1"
  #define AppName "NPort Staging"
  #define AppGuid "{{CD4513E6-A8BE-44FB-8E9A-33D8D547F843}"
  #define FileStem "NPort-Staging"
#else
  #define AppName "NPort"
  #define AppGuid "{{9095194D-E3EE-4DCB-A147-551C98E7BBCB}"
  #define FileStem "NPort"
#endif

[Setup]
AppId={#AppGuid}
AppName={#AppName}
AppVersion={#Version}
AppVerName={#AppName} {#Version}
AppPublisher=NPort
AppPublisherURL=https://nport.link
AppSupportURL=https://nport.link
DefaultDirName={localappdata}\Programs\{#AppName}
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
OutputDir={#Source}
OutputBaseFilename={#FileStem}-Setup-{#Version}-{#Target}
SetupIconFile={#Source}\nport.ico
UninstallDisplayIcon={app}\nport.ico
UninstallDisplayName={#AppName}
WizardStyle=modern
; NPort's own panel and corner icon, at 100% and 200% so a HiDPI screen gets the sharp one.
WizardImageFile={#Source}\wizard.bmp,{#Source}\wizard-2x.bmp
WizardSmallImageFile={#Source}\header.bmp,{#Source}\header-2x.bmp
; The system's display language, without asking: a language dialog is one more click before anything.
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage
Compression=lzma2
SolidCompression=yes
; Restart Manager closes a running copy before its exe is replaced. The app hides in the tray rather
; than keeping a window, so it may not answer a polite close: `force` ends it.
CloseApplications=force
RestartApplications=no

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
; Inno Setup ships no Vietnamese; this is its community translation (jrsoftware/issrc,
; Files/Languages/Unofficial), saved with a UTF-8 BOM so it is not read as code page 1258.
Name: "vi"; MessagesFile: "Vietnamese.isl"

[Tasks]
; Checked by default (owner, 2026-12-07): that is where most people look for an app they installed.
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Source}\nport-desktop.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Source}\nport.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\nport-desktop.exe"; IconFilename: "{app}\nport.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\nport-desktop.exe"; IconFilename: "{app}\nport.ico"; Tasks: desktopicon

[Registry]
; "Open at login" writes this value (crates/ui/src/backend/real/login.rs). Nothing is written here at
; install; uninstalling removes it, so Windows does not try to start an exe that is gone.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "NPort"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\nport-desktop.exe"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; A copy hidden in the tray holds its exe open, and the uninstaller cannot delete an open file.
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM nport-desktop.exe"; Flags: runhidden; RunOnceId: "StopNPort"
