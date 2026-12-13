#define Payload "build\" + Arch + "\"
[Setup]
AppId=Aeos
AppName=Aeos
AppVersion=0.1.0
DefaultDirName={commonpf64}\aeos
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
MinVersion=10.0.22000
OutputDir=build\{#Arch}
OutputBaseFilename=aeos-{#Arch}
Compression=lzma2
SolidCompression=yes
UninstallDisplayName=Aeos
CloseApplications=no

[Files]
Source: "..\agent\target\{#Target}\release\aeos*.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}waku-{#Waku}.msix"; DestDir: "{app}"; DestName: "waku.msix"
Source: "{#Payload}IosevkaNerdFont-Regular.ttf"; DestDir: "{app}"
Source: "{#Payload}*LICENSE*"; DestDir: "{app}"
Source: "{#Payload}Iosevka-README.md"; DestDir: "{app}"
Source: "..\LICENSE"; DestDir: "{app}"
Source: "setup.ps1"; DestDir: "{app}"
Source: "user.ps1"; DestDir: "{app}"
Source: "..\WAKU_VERSION"; DestDir: "{app}"
Source: "..\shell.qml"; DestDir: "{app}\shell"
Source: "..\theme.qml"; DestDir: "{app}\shell"
Source: "..\defaults.json"; DestDir: "{app}\shell"
Source: "..\modules\Aeos\*.qml"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs
Source: "..\modules\Aeos\*.js"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs
Source: "..\modules\Aeos\qmldir"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs

[Code]
var
  Modifier: TInputOptionWizardPage;

function InitializeSetup(): Boolean;
begin
  Result := not DirExists(ExpandConstant('{commonpf64}\aeos'));
  if not Result then
    MsgBox('An Aeos folder already exists. Uninstall the previous copy before installing.', mbError, MB_OK);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{commonpf64}\aeos')) <> 0 then
    Result := 'The agent must be installed in Program Files.';
end;

procedure InitializeWizard;
begin
  Modifier := CreateInputOptionPage(wpWelcome, 'Keyboard shortcuts',
    'Choose the modifier key for Aeos.',
    'Installation sets up the shell at sign-in, hides the taskbar while it runs, and enables tiling. An elevated agent disables Snap suggestions, Snap layouts, and window animations. Windows can block many Win shortcuts. Choose Alt to avoid those conflicts. Windows notification banners stay on.',
    True, False);
  Modifier.Add('Win');
  Modifier.Add('Alt');
  Modifier.Add('Ctrl + Alt');
  Modifier.SelectedValueIndex := 0;
end;

function Configure(Args: String): Boolean;
var
  Code: Integer;
begin
  Result := Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
    ExpandConstant('{app}\setup.ps1') + '" ' + Args,
    ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
  if not Result then
    MsgBox('Aeos setup could not finish. Check the setup log in the Aeos installation folder. Resolve the error before retrying.', mbError, MB_OK);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Key: String;
begin
  if CurStep = ssPostInstall then begin
    case Modifier.SelectedValueIndex of
      1: Key := 'Alt';
      2: Key := 'CtrlAlt';
      else Key := 'Win';
    end;
    if not Configure('-Mode Install -Modifier ' + Key) then begin
      if not Configure('-Mode Remove') then
        RaiseException('Recovery did not finish. Use the Aeos uninstaller to retry.');
      RaiseException('Aeos setup failed. Windows changes have been reverted.');
    end;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Args: String;
begin
  if CurUninstallStep <> usUninstall then exit;
  Args := '-Mode Remove';
  if MsgBox('Keep the changes to Snap?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    Args := Args + ' -KeepSnap';
  if MsgBox('Keep window animations disabled?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    Args := Args + ' -KeepAnimations';
  if MsgBox('Keep the Explorer shortcut changes?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    Args := Args + ' -KeepShortcuts';
  if MsgBox('Delete your Aeos settings file?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    Args := Args + ' -DeleteSettings';
  if not Configure(Args) then
    RaiseException('Recovery did not finish. Keep the agent installed until the error is resolved.');
end;
