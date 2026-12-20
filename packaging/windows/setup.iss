#ifndef AppVersion
  #define AppVersion "1.0.0"
#endif

#ifndef ExePath
  #define ExePath "..\..\target\release\Image-Viewer.exe"
#endif

#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif

[Setup]
AppId={{8E9A3B12-4F55-4C19-9D73-6E1F2A98C104}
AppName=Image-Viewer
AppVersion={#AppVersion}
AppPublisher=baton-spb
AppPublisherURL=https://github.com/baton-spb/Image-Viewer
AppSupportURL=https://github.com/baton-spb/Image-Viewer/issues
DefaultDirName={localappdata}\Programs\Image-Viewer
DefaultGroupName=Image-Viewer
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
OutputDir={#OutputDir}
OutputBaseFilename=Image-Viewer-v{#AppVersion}-windows-x64-setup
SetupIconFile=..\..\crates\viewer-app\assets\app.ico
UninstallDisplayIcon={app}\Image-Viewer.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "registerassoc"; Description: "Register in Windows 'Open with' for images (PNG, JPG, WebP, GIF, SVG, etc.)"; GroupDescription: "Windows Integration:"

[Files]
Source: "{#ExePath}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Image-Viewer"; Filename: "{app}\Image-Viewer.exe"
Name: "{group}\Uninstall Image-Viewer"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Image-Viewer"; Filename: "{app}\Image-Viewer.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\Image-Viewer.exe"; Parameters: "--register-assoc"; Tasks: registerassoc; Flags: runhidden nowait
Filename: "{app}\Image-Viewer.exe"; Description: "{cm:LaunchProgram,Image-Viewer}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{app}\Image-Viewer.exe"; Parameters: "--unregister-assoc"; Flags: runhidden; RunOnceId: "UnregisterImageViewerAssoc"
