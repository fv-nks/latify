; Latify's Windows installer, in English and Spanish. Built with Inno Setup 6.7:
;
;   ISCC.exe /DVersion=1.0.0 /DBinary=C:\path\Latify.exe /DOutputDir=C:\path packaging\windows\latify.iss
;
; It asks for no administrator rights: the program goes to the person's own
; Programs folder. An installer of a newer version updates the one there.
#ifndef Version
  #error Version must be defined on the ISCC command line
#endif
#ifndef Binary
  #error Binary must be defined on the ISCC command line
#endif
#ifndef OutputDir
  #error OutputDir must be defined on the ISCC command line
#endif

; Another name, for trying the installer beside a Latify that is in use.
#ifndef Name
  #define Name "Latify"
#endif

[Setup]
; Never change: this is how Windows tells an update from a new program.
AppId={{18C4562C-7939-4CD0-91BA-7C902A885845}{#Name == "Latify" ? "" : Name}
AppName={#Name}
AppVersion={#Version}
AppVerName={#Name} {#Version}
AppPublisher=fv-nks
AppPublisherURL=https://github.com/fv-nks/latify
AppSupportURL=https://github.com/fv-nks/latify/issues
AppUpdatesURL=https://github.com/fv-nks/latify/releases/latest
DefaultDirName={localappdata}\Programs\{#Name}
DisableProgramGroupPage=yes
DisableDirPage=auto
; The language of Windows, and the question only when it is neither of the two.
ShowLanguageDialog=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#OutputDir}
OutputBaseFilename={#Name}-Setup-{#Version}
SetupIconFile=surco.ico
WizardStyle=modern dynamic
WizardImageFile=installer\side.bmp
WizardSmallImageFile=installer\small.bmp
WizardSmallImageFileDynamicDark=installer\small-dark.bmp
Compression=lzma2/max
SolidCompression=yes
CloseApplications=force
RestartApplications=no
UninstallDisplayIcon={app}\Latify.exe
UninstallDisplayName={#Name}
VersionInfoVersion={#Version}.0
VersionInfoProductName=Latify

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
en.Guide=Show me how to connect Latify to Spotify
es.Guide=Ver cómo conectar Latify con Spotify
en.Forget=Do you also want to delete your Latify settings, listening history and sign-in from this computer?%n%nChoose No if you are going to install it again.
es.Forget=¿Quieres borrar también tus ajustes, tu historial de escucha y tu sesión de Latify en este computador?%n%nElige No si la vas a volver a instalar.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Binary}"; DestDir: "{app}"; DestName: "Latify.exe"; Flags: ignoreversion
Source: "latify-installer.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}\Licenses"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\assets\fonts\Figtree-OFL.txt"; DestDir: "{app}\Licenses"; Flags: ignoreversion
Source: "..\..\assets\fonts\Inter-LICENSE.txt"; DestDir: "{app}\Licenses"; Flags: ignoreversion
Source: "..\..\assets\fonts\NotoEmoji-LICENSE.txt"; DestDir: "{app}\Licenses"; Flags: ignoreversion
Source: "..\..\assets\icons\LICENSE.txt"; DestDir: "{app}\Licenses"; DestName: "Lucide-LICENSE.txt"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Name}"; Filename: "{app}\Latify.exe"
Name: "{autodesktop}\{#Name}"; Filename: "{app}\Latify.exe"; Tasks: desktopicon

[Registry]
; Latify is offered for Spotify links in Settings, Default apps. It never takes
; them from the program that already opens them.
Root: HKCU; Subkey: "Software\Classes\{#Name}.spotify"; ValueType: string; ValueName: ""; ValueData: "URL:Spotify link"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\{#Name}.spotify"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\{#Name}.spotify\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\Latify.exe"",0"
Root: HKCU; Subkey: "Software\Classes\{#Name}.spotify\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\Latify.exe"" ""%1"""
Root: HKCU; Subkey: "Software\{#Name}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\{#Name}\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#Name}"
Root: HKCU; Subkey: "Software\{#Name}\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A native Spotify client"
Root: HKCU; Subkey: "Software\{#Name}\Capabilities\URLAssociations"; ValueType: string; ValueName: "spotify"; ValueData: "{#Name}.spotify"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "{#Name}"; ValueData: "Software\{#Name}\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\Latify.exe"; Description: "{cm:LaunchProgram,Latify}"; Flags: nowait postinstall skipifsilent
Filename: "https://github.com/fv-nks/latify/blob/main/docs/{code:Doc}"; Description: "{cm:Guide}"; Flags: shellexec nowait postinstall skipifsilent

[Code]
function Doc(Param: String): String;
begin
  if ActiveLanguage = 'es' then
    Result := 'conectar.md'
  else
    Result := 'connect.md';
end;

// An open Latify holds its program file: it is closed before leaving.
function InitializeUninstall: Boolean;
var
  Locator, Services, Processes, Process, Path: Variant;
  Index: Integer;
begin
  Result := True;
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Services := Locator.ConnectServer('', 'root\CIMV2');
    Processes := Services.ExecQuery('SELECT * FROM Win32_Process WHERE Name = ''Latify.exe''');
    for Index := 0 to Processes.Count - 1 do begin
      Process := Processes.ItemIndex(Index);
      Path := Process.ExecutablePath;
      // Another copy, such as a portable one, has the same name.
      if not VarIsNull(Path) then
        if CompareText(Path, ExpandConstant('{app}\Latify.exe')) = 0 then begin
          Process.Terminate(0);
          Sleep(800);
        end;
    end;
  except
    Log('Could not close Latify: ' + GetExceptionMessage);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep <> usPostUninstall then
    Exit;
  // Starting with Windows is turned on in the app: leaving takes it out.
  if '{#Name}' = 'Latify' then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'latify');
  if UninstallSilent or ('{#Name}' <> 'Latify') then
    Exit;
  if MsgBox(CustomMessage('Forget'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then begin
    DelTree(ExpandConstant('{userappdata}\fv-nks\Latify'), True, True, True);
    DelTree(ExpandConstant('{localappdata}\fv-nks\Latify'), True, True, True);
    DelTree(ExpandConstant('{userappdata}\latify'), True, True, True);
    RemoveDir(ExpandConstant('{userappdata}\fv-nks'));
    RemoveDir(ExpandConstant('{localappdata}\fv-nks'));
  end;
end;
