; Inno Setup – instalator VizRS AppManagera (Windows x86_64). Plik w UTF-8 z BOM (polskie znaki).
; Budowa: pwsh appmanager/packaging/windows.ps1 -Version 26.11.3 (wynik w dist\ w korzeniu repo).
; Domyślnie dla bieżącego użytkownika (bez administratora: %LOCALAPPDATA%\Programs\VizRS AppManager), w oknie instalatora
; można wybrać „dla wszystkich” (Program Files). AppManager sam nie potrzebuje administratora – pyta o niego dopiero
; instalacja aplikacji pakietu.
#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

[Setup]
AppId={{552C14C6-480E-452D-B220-970B6E442B87}
AppName=VizRS AppManager
AppVersion={#AppVersion}
AppVerName=VizRS AppManager {#AppVersion}
AppPublisher=VizRS
AppPublisherURL=https://github.com/sdorpl/VizRS
AppSupportURL=https://github.com/sdorpl/VizRS
AppUpdatesURL=https://github.com/sdorpl/VizRS/releases
DefaultDirName={autopf}\VizRS AppManager
DisableProgramGroupPage=yes
OutputDir=..\..\dist
OutputBaseFilename=VizRS-AppManager-{#AppVersion}-windows-x86_64-setup
SetupIconFile=..\assets\icons\appmanager.ico
UninstallDisplayIcon={app}\vizrs-appmanager.exe
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes

[Languages]
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\vizrs-appmanager.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD-PARTY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\fonts\OFL-Inter.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\VizRS AppManager"; Filename: "{app}\vizrs-appmanager.exe"; Comment: "Instalacja, aktualizacja i uruchamianie aplikacji pakietu VizRS"
Name: "{autodesktop}\VizRS AppManager"; Filename: "{app}\vizrs-appmanager.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\vizrs-appmanager.exe"; Description: "{cm:LaunchProgram,VizRS AppManager}"; Flags: nowait postinstall skipifsilent
