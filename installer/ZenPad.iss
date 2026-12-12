#define AppVersion "0.1.0"
[Setup]
AppId={{D31815B2-C0AE-48F8-A3BE-9E439D6BCAD8}
AppName=ZenPad
AppVersion={#AppVersion}
AppPublisher=ZenPad contributors
DefaultDirName={localappdata}\Programs\ZenPad
DefaultGroupName=ZenPad
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=ZenPad-Setup-x64
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\ZenPad.exe
[Files]
Source: "..\target\release\zenpad.exe"; DestDir: "{app}"; DestName: "ZenPad.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\ZenPad"; Filename: "{app}\ZenPad.exe"
Name: "{userdesktop}\ZenPad"; Filename: "{app}\ZenPad.exe"; Tasks: desktopicon
[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
[Run]
Filename: "{app}\ZenPad.exe"; Description: "Launch ZenPad"; Flags: nowait postinstall skipifsilent
