; The Windows installer. Installs for the current user, so it needs no administrator rights.
; Built by windows.ps1:  ISCC /DAppDir=<unpacked app> /DOut=<folder> /DVersion=<x.y.z> windows.iss
[Setup]
AppId={{7B1C0E52-6B0F-4C0B-9E55-3E1C8D2A9F41}
AppName=semi-colon
AppVersion={#Version}
AppPublisher=semi-colon contributors
AppPublisherURL=https://github.com/coleRodneyMigisha/semi-colon
DefaultDirName={localappdata}\Programs\semi-colon
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
LicenseFile={#AppDir}\LICENSE.txt
SetupIconFile=..\build\brand\app-icon.ico
UninstallDisplayIcon={app}\semi-colon.exe
OutputDir={#Out}
OutputBaseFilename=semi-colon-windows-x86_64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
ChangesAssociations=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked
Name: "openwith"; Description: "Add ""Open with semi-colon"" to the right-click menu for files and folders"

[Files]
Source: "{#AppDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\semi-colon"; Filename: "{app}\semi-colon.exe"
Name: "{autodesktop}\semi-colon"; Filename: "{app}\semi-colon.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\*\shell\semi-colon"; ValueType: string; ValueData: "Open with semi-colon"; Tasks: openwith; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\*\shell\semi-colon"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\semi-colon.exe"; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\*\shell\semi-colon\command"; ValueType: string; ValueData: """{app}\semi-colon.exe"" ""%1"""; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\Directory\shell\semi-colon"; ValueType: string; ValueData: "Open with semi-colon"; Tasks: openwith; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Directory\shell\semi-colon"; ValueType: string; ValueName: "Icon"; ValueData: "{app}\semi-colon.exe"; Tasks: openwith
Root: HKCU; Subkey: "Software\Classes\Directory\shell\semi-colon\command"; ValueType: string; ValueData: """{app}\semi-colon.exe"" ""%V"""; Tasks: openwith

[Run]
Filename: "{app}\semi-colon.exe"; Description: "Start semi-colon"; Flags: nowait postinstall skipifsilent
