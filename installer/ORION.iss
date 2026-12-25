#define MyAppName "ORION"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "ORION"
#define MyAppExeName "orion_desktop.exe"

[Setup]
AppId={{B8D65A12-7A61-4C93-9E4D-ORION0000001}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\ORION
DefaultGroupName=ORION
OutputDir=..\dist
OutputBaseFilename=ORION-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
UninstallDisplayIcon={app}\{#MyAppExeName}

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\ORION"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\ORION"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a Desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch ORION"; Flags: postinstall nowait skipifsilent
