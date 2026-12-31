; Installer for Windows, compiled by Inno Setup. `lti-package` fills in the values in defines.

[Setup]
AppId=LegacyTestingInitiative
AppName=Legacy Testing Initiative
AppVersion={#Version}
AppPublisher=Legacy Testing Initiative (not affiliated with Valve)
; Installs for the current user, so no administrator is needed.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Legacy Testing Initiative
DisableProgramGroupPage=yes
LicenseFile={#Root}\LICENSE
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile={#Output}\icon.ico
UninstallDisplayIcon={app}\icon.ico
OutputDir={#Output}
OutputBaseFilename=legacy-testing-initiative-{#Version}-setup
WizardStyle=modern

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#Program}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Output}\icon.ico"; DestDir: "{app}"
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"

[Icons]
Name: "{autoprograms}\Legacy Testing Initiative"; Filename: "{app}\legacy-testing-initiative.exe"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\Legacy Testing Initiative"; Filename: "{app}\legacy-testing-initiative.exe"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\legacy-testing-initiative.exe"; Description: "{cm:LaunchProgram,Legacy Testing Initiative}"; Flags: nowait postinstall skipifsilent
