#define AppVersion "0.1.14"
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
ChangesAssociations=yes
SetupIconFile=..\dist\ZenPad.ico
UninstallDisplayIcon={app}\ZenPad.exe
[Files]
Source: "..\target\release\zenpad.exe"; DestDir: "{app}"; DestName: "ZenPad.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\ZenPad"; Filename: "{app}\ZenPad.exe"
Name: "{userdesktop}\ZenPad"; Filename: "{app}\ZenPad.exe"; Tasks: desktopicon
[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
Name: "contextmenu"; Description: "Add Open with ZenPad to supported text-file context menus"
[Registry]
; Per-user registration only. Never set UserChoice or replace an existing default.
Root: HKCU; Subkey: "Software\Classes\ZenPad.Text"; ValueType: string; ValueName: ""; ValueData: "ZenPad text document"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\ZenPad.Text\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"",0"
Root: HKCU; Subkey: "Software\Classes\ZenPad.Text\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "ZenPad"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"",0"
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""
Root: HKCU; Subkey: "Software\ZenPad\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "ZenPad"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\ZenPad\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Lightweight native Windows text editor"
Root: HKCU; Subkey: "Software\ZenPad\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: """{app}\ZenPad.exe"",0"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "ZenPad"; ValueData: "Software\ZenPad\Capabilities"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".txt"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.txt\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".txt"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.txt\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".md"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.md\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".md"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.md\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".log"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.log\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".log"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.log\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.log\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.log\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".ini"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.ini\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ini"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.ini\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.ini\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.ini\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".cfg"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.cfg\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".cfg"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.cfg\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.cfg\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.cfg\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".conf"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.conf\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".conf"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.conf\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.conf\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.conf\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".csv"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.csv\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".csv"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.csv\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".json"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.json\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".json"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.json\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.json\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.json\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".xml"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.xml\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".xml"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.xml\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.xml\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.xml\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".lua"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.lua\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".lua"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.lua\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".rs"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.rs\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".rs"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.rs\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.rs\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.rs\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".toml"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.toml\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".toml"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.toml\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.toml\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.toml\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".yaml"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.yaml\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".yaml"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.yaml\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.yaml\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.yaml\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".yml"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.yml\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".yml"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.yml\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.yml\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.yml\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".js"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.js\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".js"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.js\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.js\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.js\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".ts"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.ts\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ts"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.ts\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".py"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.py\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".py"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.py\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.py\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.py\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".html"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.html\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".html"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.html\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Applications\ZenPad.exe\SupportedTypes"; ValueType: string; ValueName: ".css"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\.css\OpenWithProgids"; ValueType: string; ValueName: "ZenPad.Text"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\ZenPad\Capabilities\FileAssociations"; ValueType: string; ValueName: ".css"; ValueData: "ZenPad.Text"
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.css\shell\ZenPad.Open"; ValueType: string; ValueName: ""; ValueData: "Open with ZenPad"; Flags: uninsdeletekey; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.css\shell\ZenPad.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\ZenPad.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\SystemFileAssociations\.css\shell\ZenPad.Open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\ZenPad.exe"" ""%1"""; Tasks: contextmenu
[Run]
Filename: "{app}\ZenPad.exe"; Description: "Launch ZenPad"; Flags: nowait postinstall skipifsilent
