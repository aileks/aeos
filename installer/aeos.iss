#define Payload "build\" + Arch + "\"
[Setup]
AppId=Aeos
AppName=Aeos
AppVersion=0.2.0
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

[InstallDelete]
; Files removed from the shell must not survive an upgrade.
Type: filesandordirs; Name: "{app}\shell"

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
  Upgrade: Boolean;

function InitializeSetup(): Boolean;
var
  Folder: String;
begin
  Folder := ExpandConstant('{commonpf64}\aeos');
  Upgrade := FileExists(Folder + '\owner.txt');
  Result := Upgrade or not DirExists(Folder);
  if not Result then
    MsgBox('An Aeos folder without an installation already exists. Remove it before installing.', mbError, MB_OK);
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := Upgrade and (PageID = Modifier.ID);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{commonpf64}\aeos')) <> 0 then
    Result := 'The agent must be installed in Program Files.'
  else if Upgrade and not (Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -Command "Stop-ScheduledTask -TaskName ''Aeos agent''; ' +
    'Wait-Process -Name aeos-agent -Timeout 15 -ErrorAction SilentlyContinue; ' +
    'if (Get-Process aeos-agent -ErrorAction SilentlyContinue) { exit 1 }"',
    '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0)) then
    Result := 'The Aeos agent did not stop, so it cannot be replaced.';
end;

procedure InitializeWizard;
begin
  Modifier := CreateInputOptionPage(wpWelcome, 'Keyboard shortcuts',
    'Choose the modifier key for Aeos.',
    'Installation sets up the shell at sign-in, hides the taskbar while it runs, and enables tiling. An elevated agent disables Snap suggestions, Snap layouts, and window animations, and watches all keyboard input to provide the shortcuts. With Win, tapping Win alone no longer opens Start; Ctrl+Esc still does. Win+Ctrl+Alt+Backspace turns the shortcuts off until you sign in again. Windows notification banners stay on.',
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
  if (CurStep = ssPostInstall) and Upgrade then begin
    if not Configure('-Mode Upgrade') then
      RaiseException('The Aeos upgrade did not finish. Run the installer again, or use the uninstaller.');
  end else if CurStep = ssPostInstall then begin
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
  if MsgBox('Delete your Aeos settings file?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
    Args := Args + ' -DeleteSettings';
  if not Configure(Args) then
    RaiseException('Recovery did not finish. Keep the agent installed until the error is resolved.');
end;
