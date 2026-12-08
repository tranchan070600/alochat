; Build via scripts/package-windows.py so version, paths and architecture are checked.
#ifndef ProjectRoot
  #error ProjectRoot is required
#endif
#ifndef BinaryPath
  #error BinaryPath is required
#endif
#ifndef AppVersion
  #error AppVersion is required
#endif
#ifndef OutputDir
  #error OutputDir is required
#endif

[Setup]
AppId={{D76F25E4-66E4-46F5-B544-D2FD6F04B4D2}
AppName=AloChat
AppVersion={#AppVersion}
AppVerName=AloChat {#AppVersion}
AppPublisher=AloChat contributors
AppPublisherURL=https://github.com/phucph1998/alochat
AppSupportURL=https://github.com/phucph1998/alochat/issues
AppUpdatesURL=https://github.com/phucph1998/alochat/releases
DefaultDirName={localappdata}\Programs\AloChat
DefaultGroupName=AloChat
UninstallDisplayIcon={app}\ZaloRust.exe
UninstallDisplayName=AloChat
LicenseFile={#ProjectRoot}\vendor\zalo-rust\LICENSE
OutputDir={#OutputDir}
OutputBaseFilename=AloChat-windows-x86_64-setup
SetupIconFile={#ProjectRoot}\vendor\zalo-rust\crates\zalo-app\assets\zalo_rust.ico
WizardStyle=modern
Compression=lzma2
SolidCompression=yes
MinVersion=10.0
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#AppVersion}.0
VersionInfoDescription=AloChat Windows installer
VersionInfoProductName=AloChat
VersionInfoProductVersion={#AppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#BinaryPath}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\vendor\zalo-rust\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ProjectRoot}\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\AloChat"; Filename: "{app}\ZaloRust.exe"; AppUserModelID: "ZaloRust.Desktop"
Name: "{autodesktop}\AloChat"; Filename: "{app}\ZaloRust.exe"; Tasks: desktopicon; AppUserModelID: "ZaloRust.Desktop"

[Run]
Filename: "{app}\ZaloRust.exe"; Description: "{cm:LaunchProgram,AloChat}"; Flags: nowait postinstall skipifsilent
