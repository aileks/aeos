#define Payload "build\" + Arch + "\"
#define WakuPage "https://github.com/JanDeDobbeleer/waku/releases/tag/v" + Waku
#define ReleasesPage "https://github.com/aileks/aeos/releases"
; Every version before the first stable release starts with 1.0.0-. Nightlies hide the channels.
#define HasStable Copy(Version, 1, 6) != "1.0.0-"
[Setup]
AppId=Aeos
AppName=Aeos
AppVersion={#Version}
AppVerName=Aeos {#Label}
VersionInfoVersion={#FileVersion}
#if Version == "Development"
VersionInfoTextVersion=Development
#endif
VersionInfoProductTextVersion={#Version}
DefaultDirName={commonpf64}\aeos
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed={#Arch}
ArchitecturesInstallIn64BitMode={#Arch}
MinVersion=10.0.22000
OutputDir=build\{#Arch}
OutputBaseFilename={#Output}
Compression=lzma2
SolidCompression=yes
UninstallDisplayName=Aeos
SetupIconFile=..\icons\aeos.ico
UninstallDisplayIcon={app}\aeos-agent.exe
CloseApplications=no
; Upgrades keep the live configuration, including edits made after install.
UsePreviousTasks=no
SetupMutex=AeosSetup
SetupLogging=yes

; Setup applies changes in index order even when the wizard displays them differently.
#define OptionCount 52
#dim TaskNames[OptionCount]
#dim ChangeNames[OptionCount]
#dim ChangeLabels[OptionCount]
#define Option(int Index, str Task, str Change, str Label) \
  TaskNames[Index] = Task, ChangeNames[Index] = Change, ChangeLabels[Index] = Label, \
  'Name: "' + Task + '"; Description: "' + Label + '"; Flags: unchecked'

[Messages]
FinishedRestartLabel=Restart your PC for all changes to take effect. Restart now?

[Tasks]
Name: "remaps"; Description: "Keyboard remaps"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(0, "remaps\capsescape", "caps-escape", "Use Caps Lock as Escape")}
{#Option(1, "remaps\copilotkey", "copilot-key", "Open launcher with Copilot key")}
Name: "pointer"; Description: "Mouse and pointer"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(2, "pointer\focusfollowsmouse", "focus-follows-mouse", "Enable focus follows mouse")}
{#Option(3, "pointer\mouseacceleration", "mouse-acceleration", "Disable mouse acceleration")}
{#Option(4, "pointer\stickykeysprompt", "sticky-keys-prompt", "Disable Sticky Keys prompt")}
{#Option(5, "pointer\filterkeysprompt", "filter-keys-prompt", "Disable Filter Keys prompt")}
Name: "windowbehavior"; Description: "Window behavior"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(6, "windowbehavior\superdrag", "super-drag", "Enable Mod+drag to move or resize")}
{#Option(7, "windowbehavior\aeroshake", "aero-shake", "Disable Aero Shake")}
{#Option(8, "windowbehavior\edgearrange", "edge-arrange", "Disable snapping at screen edges")}
{#Option(48, "windowbehavior\snapflyout", "snap-flyout", "Disable the Snap Layouts flyout")}
{#Option(49, "windowbehavior\snapbar", "snap-bar", "Disable the Snap bar")}
{#Option(50, "windowbehavior\snapassist", "snap-assist", "Disable Snap Assist")}
{#Option(51, "windowbehavior\animations", "animations", "Disable window animations")}
{#Option(9, "windowbehavior\alttabtabs", "alt-tab-tabs", "Disable Edge tabs in Alt+Tab")}
Name: "panels"; Description: "Aeos panels"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(10, "panels\switcherkey", "switcher-key", "Use Aeos for Alt+Tab")}
{#Option(11, "panels\quicksettingskey", "quick-settings-key", "Win+A quick settings with Win modifier")}
{#Option(12, "panels\notificationskey", "notifications-key", "Win+N notifications with Win modifier")}
{#Option(47, "panels\notificationpopups", "notification-popups", "Use Aeos notification pop-ups")}
{#Option(13, "panels\poweruserkey", "power-user-key", "Win+X power-user menu with Win modifier")}
{#Option(14, "panels\overviewkey", "overview-key", "Win+Tab overview with Win modifier")}
{#Option(15, "panels\classicmenu", "classic-menu", "Full right-click menu")}
Name: "ai"; Description: "AI"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(16, "ai\copilotapp", "copilot-app", "Remove the Copilot app")}
{#Option(17, "ai\recall", "recall", "Remove Recall for all accounts")}
{#Option(18, "ai\clicktodo", "click-to-do", "Disable Click to Do")}
{#Option(19, "ai\paintai", "paint-ai", "Disable AI in Paint for all accounts")}
{#Option(20, "ai\notepadai", "notepad-ai", "Disable AI in Notepad for all accounts")}
{#Option(21, "ai\edgecopilot", "edge-copilot", "Disable Edge Copilot for all accounts")}; Check: EdgeInstalled
Name: "ads"; Description: "Ads and suggestions"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(22, "ads\startrecommendations", "start-recommendations", "Disable Start recommendations")}
{#Option(23, "ads\settingssuggestions", "settings-suggestions", "Disable Settings suggestions")}
{#Option(24, "ads\setupreminders", "setup-reminders", "Disable setup reminders")}
{#Option(25, "ads\windowstips", "windows-tips", "Disable Windows tips")}
{#Option(26, "ads\lockscreentips", "lock-screen-tips", "Disable lock screen tips")}
Name: "webcloud"; Description: "Web and cloud"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(27, "webcloud\websearch", "web-search", "Disable web results in Search for all accounts")}
{#Option(28, "webcloud\widgets", "widgets", "Disable Widgets and news for all accounts")}
{#Option(29, "webcloud\widgetsapp", "widgets-app", "Remove Widgets")}
{#Option(30, "webcloud\onedrivestartup", "onedrive-startup", "Disable OneDrive at sign-in")}
{#Option(31, "webcloud\onedriveuninstall", "onedrive-uninstall", "Uninstall OneDrive")}
{#Option(32, "webcloud\edgeprompts", "edge-prompts", "Disable Edge prompts and background activity for all accounts")}; Check: EdgeInstalled
Name: "privacy"; Description: "Privacy"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(33, "privacy\diagnosticdata", "diagnostic-data", "Minimize diagnostic data for all accounts")}
{#Option(34, "privacy\tailoredexperiences", "tailored-experiences", "Disable tailored experiences")}
{#Option(35, "privacy\advertisingid", "advertising-id", "Disable advertising ID")}
{#Option(36, "privacy\feedbackprompts", "feedback-prompts", "Disable feedback prompts")}
{#Option(37, "privacy\activityhistory", "activity-history", "Disable activity history for all accounts")}
Name: "themesync"; Description: "Theme Sync"; GroupDescription: "Optional Windows settings"; Flags: unchecked
{#Option(38, "themesync\windowsmode", "windows-mode", "Sync light and dark mode with theme")}
{#Option(39, "themesync\accentcolor", "accent-color", "Sync accent color with theme")}
{#Option(40, "themesync\transparency", "transparency", "Disable transparency effects")}
{#Option(41, "themesync\focusborder", "focus-border", "Use themed focus border")}
{#Option(42, "themesync\squarecorners", "square-corners", "Square window corners")}
{#Option(43, "themesync\themedtitlebars", "themed-title-bars", "Use themed title bars")}
{#Option(44, "themesync\wallpapersync", "wallpaper-sync", "Sync wallpaper with theme on every desktop")}
{#Option(45, "themesync\lockscreensync", "lock-screen-sync", "Sync lock screen with wallpaper")}
Name: "signin"; Description: "Sign-in"; GroupDescription: "Optional Windows settings"; Flags: unchecked; Check: SupportsSkipLockScreen
{#Option(46, "signin\skiplockscreen", "skip-lock-screen", "Skip lock screen for all accounts")}

[InstallDelete]
; Files removed from the shell must not survive an upgrade.
#if Package == "full"
Type: filesandordirs; Name: "{app}\shell"
#else
; prepare.ps1 checked that the installed wallpapers match and that no other folder is here.
Type: files; Name: "{app}\shell\*"
Type: filesandordirs; Name: "{app}\shell\modules"
#endif

[Files]
Source: "options.ps1"; Flags: dontcopy
Source: "options.ps1"; DestDir: "{app}"
Source: "prepare.ps1"; Flags: dontcopy
#if Package == "update"
Source: "assets.ps1"; Flags: dontcopy
Source: "{#Payload}build.json"; Flags: dontcopy
#endif
Source: "receipt.ps1"; Flags: dontcopy
Source: "receipt.ps1"; DestDir: "{app}"
Source: "upgrade.ps1"; Flags: dontcopy
Source: "upgrade.ps1"; DestDir: "{app}"
Source: "..\agent\target\{#Target}\release\aeos-agent.exe"; DestDir: "{app}"; Flags: ignoreversion; BeforeInstall: AddStep('Unpacking the agent')
Source: "..\agent\target\{#Target}\release\aeosctl.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\agent\target\{#Target}\release\aeos-shell.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\agent\target\{#Target}\release\aeos-update.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}build.json"; DestDir: "{app}"
#if Package == "full"
Source: "{#Payload}waku-{#Waku}.msix"; DestDir: "{app}"; DestName: "waku.msix"; BeforeInstall: AddStep('Unpacking waku {#Waku}')
Source: "{#Payload}IosevkaNerdFont-Regular.ttf"; DestDir: "{app}"; BeforeInstall: AddStep('Unpacking the Iosevka NF font')
Source: "..\wallpapers\*"; DestDir: "{app}\shell\wallpapers"; Flags: recursesubdirs; BeforeInstall: AddStep('Unpacking the wallpapers')
Source: "build\wallpapers\*"; DestDir: "{app}\shell\wallpapers"; Flags: recursesubdirs; BeforeInstall: AddStep('Unpacking the wallpapers')
#endif
Source: "{#Payload}*LICENSE*"; DestDir: "{app}"
Source: "{#Payload}Iosevka-README.md"; DestDir: "{app}"
Source: "..\LICENSE"; DestDir: "{app}"
Source: "setup.ps1"; Flags: dontcopy
Source: "setup.ps1"; DestDir: "{app}"
Source: "user.ps1"; Flags: dontcopy
Source: "user.ps1"; DestDir: "{app}"
Source: "WAKU_VERSION"; DestDir: "{app}"
Source: "..\shell.qml"; DestDir: "{app}\shell"; BeforeInstall: AddStep('Unpacking the shell')
Source: "..\theme.qml"; DestDir: "{app}\shell"
Source: "..\defaults.json"; DestDir: "{app}\shell"
Source: "{#Payload}version.txt"; DestDir: "{app}\shell"
Source: "..\modules\Aeos\*.qml"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs
Source: "..\modules\Aeos\*.js"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs
Source: "..\modules\Aeos\qmldir"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs

[Code]
const
  TaskCount = {#OptionCount};
  ThemeCount = 10;
  LayoutCount = 5;

var
  UpgradePage: TInputOptionWizardPage;
  ImportPage: TInputOptionWizardPage;
  FoundSettings: Boolean;
  Modifier: TInputOptionWizardPage;
  ThemePage: TInputOptionWizardPage;
  LayoutPage: TInputOptionWizardPage;
  FontPage: TWizardPage;
  FontList: TNewComboBox;
  UpdatesPage: TWizardPage;
  UpdateMode, UpdateChannel, UpdateFrequency: TNewComboBox;
  // Whether the settings on this PC already say how to update.
  FoundUpdateChoices: Boolean;
  Upgrade: Boolean;
  // Set while an upgrade has changed files that setup has to restore if it stops.
  UpgradeStarted: Boolean;
  FailureHeading, FailureMessage: String;
  OptionsLoaded, TasksInitialized: Boolean;
  WasOn: array [0..TaskCount - 1] of Boolean;
  EnableSystemProtection: Boolean;
  StepLabel, PreparingStepLabel: TNewStaticText;
  PreparingBar: TNewProgressBar;
  StepList: TNewMemo;
  LastStep: String;

function MessageBox(Owner: HWND; Text, Caption: String; Flags: Cardinal): Integer;
  external 'MessageBoxW@user32.dll stdcall';

// Inno Setup's own message has no owner while another program has the focus, such as the shell the scripts
// started, so it can open behind the window. A silent setup has no window to cover it. A silent uninstall
// must not call this.
procedure ShowAboveWindow(Text: String; Icon: TMsgBoxType);
var
  Flags: Cardinal;
begin
  if not IsUninstaller and WizardSilent then begin
    SuppressibleMsgBox(Text, Icon, MB_OK, IDOK);
    exit;
  end;
  // MB_SETFOREGROUND with MB_ICONERROR or MB_ICONINFORMATION.
  if Icon = mbError then Flags := $10010 else Flags := $10040;
  if IsUninstaller then
    MessageBox(UninstallProgressForm.Handle, Text, SetupMessage(msgUninstallAppTitle), Flags)
  else
    MessageBox(WizardForm.Handle, Text, SetupMessage(msgSetupAppTitle), Flags);
end;

// Shows and logs what setup is doing. Several files can belong to one step.
procedure AddStep(Step: String);
begin
  if (Trim(Step) = '') or (Step = LastStep) then exit;
  LastStep := Step;
  Log(Step);
  StepList.Lines.Add(Step);
end;

function RunScript(Script, Args: String): Integer; forward;

// Setup shows its error in the same place if it can't continue.
procedure ShowPreparing(IsRunning: Boolean);
begin
  PreparingStepLabel.Visible := IsRunning;
  PreparingBar.Visible := IsRunning;
  StepList.Visible := IsRunning;
end;

// A failed installation can leave setup's files behind, without an owner or records of changes to undo.
function IsLeftover(Folder: String): Boolean;
var
  Found: TFindRec;
begin
  Result := FileExists(Folder + '\unins000.exe') and not DirExists(Folder + '\upgrade');
  if not Result or not FindFirst(Folder + '\*.json', Found) then exit;
  try
    repeat
      if Found.Name <> 'build.json' then Result := False;
    until not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

// Everything setup installs is in this folder, apart from its entry in the list of installed apps.
procedure RemoveFailedInstall();
begin
  if FileExists(ExpandConstant('{app}\owner.txt')) then exit;
  DelTree(ExpandConstant('{app}'), True, True, True);
  RegDeleteKeyIncludingSubkeys(HKLM64, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Aeos_is1');
end;

function InitializeSetup(): Boolean;
var
  Folder: String;
  Code: Integer;
begin
  Folder := ExpandConstant('{commonpf64}\aeos');
  Upgrade := FileExists(Folder + '\owner.txt');
#if Package == "update"
  if not Upgrade then begin
    SuppressibleMsgBox('This installer only updates Aeos. Use the full installer from {#ReleasesPage} instead.', mbError, MB_OK, IDOK);
    Result := False;
    exit;
  end;
#endif
  Result := Upgrade or not DirExists(Folder) or IsLeftover(Folder);
  if not Result then begin
    if WizardSilent then
      Log('An Aeos folder without an installation already exists.')
    else
      MsgBox('An Aeos folder without an installation already exists. Remove it before installing.', mbError, MB_OK);
  end;
  // Recover before the wizard reads the current Windows choices.
  if Upgrade and FileExists(Folder + '\upgrade\state.txt') then begin
    Result := False;
    if WizardSilent then begin
      Log('Update postponed until Aeos finishes the earlier installation.');
      exit;
    end;
    ExtractTemporaryFile('prepare.ps1');
    ExtractTemporaryFile('upgrade.ps1');
    ExtractTemporaryFile('receipt.ps1');
    if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
      ExpandConstant('{tmp}\prepare.ps1') + '" -WakuVersion {#Waku} -RecoverOnly',
      '', SW_HIDE, ewWaitUntilTerminated, Code) then Code := 1;
    case Code of
      0: Result := True;
      2: MsgBox('Run setup from the account that installed Aeos.', mbError, MB_OK);
      7: MsgBox('Aeos recovery is already running. Try again when it finishes.', mbInformation, MB_OK);
    else
      MsgBox('Aeos could not finish the earlier installation. Check %ProgramFiles%\aeos\setup.log, then try again.', mbError, MB_OK);
    end;
  end;
end;

function CleanInstall(): Boolean;
begin
  Result := Upgrade and not WizardSilent and (UpgradePage.SelectedValueIndex = 1);
end;

function ImportSettings(): Boolean;
begin
  Result := FoundSettings and (ImportPage.SelectedValueIndex = 0);
end;

function KeepsSettings(): Boolean;
begin
  Result := (Upgrade and not CleanInstall()) or ImportSettings();
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  if PageID = UpgradePage.ID then
    Result := not Upgrade
  // Development builds never update.
  else if PageID = UpdatesPage.ID then
    Result := {#Channel == "dev" ? "True" : "FoundUpdateChoices and KeepsSettings()"}
  else if PageID = ImportPage.ID then
    Result := not FoundSettings
  else
    Result := KeepsSettings() and
      ((PageID = Modifier.ID) or (PageID = LayoutPage.ID) or (PageID = FontPage.ID) or (PageID = ThemePage.ID) or
       (PageID = wpSelectTasks));
end;

// Match the theme order in themes.js.
function ThemeId(Index: Integer): String;
begin
  case Index of
    0: Result := 'dustveil';
    1: Result := 'catppuccin-mocha';
    2: Result := 'catppuccin-latte';
    3: Result := 'rose-pine';
    4: Result := 'rose-pine-dawn';
    5: Result := 'tokyo-night';
    6: Result := 'tokyo-night-day';
    7: Result := 'gruvbox-dark';
    8: Result := 'gruvbox-light';
    9: Result := 'dracula';
  end;
end;

function ThemeName(Index: Integer): String;
begin
  case Index of
    0: Result := 'Dustveil';
    1: Result := 'Catppuccin Mocha';
    2: Result := 'Catppuccin Latte';
    3: Result := 'Ros' + #$E9 + ' Pine';
    4: Result := 'Ros' + #$E9 + ' Pine Dawn';
    5: Result := 'Tokyo Night';
    6: Result := 'Tokyo Night Day';
    7: Result := 'Gruvbox Dark';
    8: Result := 'Gruvbox Light';
    9: Result := 'Dracula';
  end;
end;

// Match the layout order in layouts.js.
function LayoutId(Index: Integer): String;
begin
  case Index of
    0: Result := 'mainStack';
    1: Result := 'bsp';
    2: Result := 'monocle';
    3: Result := 'columns';
    4: Result := 'float';
  end;
end;

function LayoutName(Index: Integer): String;
begin
  case Index of
    0: Result := 'Main + Stack';
    1: Result := 'BSP';
    2: Result := 'Monocle';
    3: Result := 'Columns';
    4: Result := 'Float';
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
  Args: String;
begin
  Result := '';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{commonpf64}\aeos')) <> 0 then
    Result := 'The agent must be installed in Program Files.'
  else begin
    if not FileExists(ExpandConstant('{tmp}\prepare.ps1')) then begin
      ExtractTemporaryFile('prepare.ps1');
      ExtractTemporaryFile('receipt.ps1');
      ExtractTemporaryFile('upgrade.ps1');
    end;
    ExtractTemporaryFile('setup.ps1');
    ExtractTemporaryFile('user.ps1');
#if Package == "update"
    ExtractTemporaryFile('assets.ps1');
    ExtractTemporaryFile('build.json');
#endif
    Args := '-WakuVersion {#Waku}{#Package == "update" ? " -Update" : ""}';
    if WizardSilent then Args := Args + ' -Silent';
    ShowPreparing(True);
    Code := RunScript(ExpandConstant('{tmp}\prepare.ps1'), Args);
    case Code of
      0: UpgradeStarted := Upgrade;
      2: Result := 'Upgrade from the account that installed Aeos.';
      3: begin
        if SuppressibleMsgBox('Aeos needs waku {#Waku}. Open its download page?', mbConfirmation, MB_YESNO, IDNO) = IDYES then
          ShellExec('open', '{#WakuPage}', '', '', SW_SHOWNORMAL, ewNoWait, Code);
        Result := 'Install waku {#Waku} from {#WakuPage}, then run setup again.';
      end;
      5: Result := 'Restore %LOCALAPPDATA%\aeos\installation.json from a backup of this installation and retry.';
      4: Result := 'Aeos could not show the windows it hid. Run aeosctl windows restore, then try again.';
      6: Result := 'Free up at least 500 MB so setup can back up Aeos before upgrading.';
      7: Result := 'Aeos needs to finish an earlier installation. Sign out and back in or run the installer again.';
      8: Result := 'Setup could not undo an earlier unfinished upgrade. Sign out and back in, then try again.';
      9: Result := 'This update needs files your installation does not have. Use the full installer from {#ReleasesPage} instead.';
      10: Result := 'Another program has a scheduled task named "Aeos agent", "Aeos shell", "Aeos desktop", or "Aeos recovery". Remove it in Task Scheduler, then try again.';
    else
      if Upgrade then
        Result := 'Stop the Aeos agent before upgrading.'
      else
        Result := 'Setup could not check the installed waku.';
    end;
  end;
  if Result <> '' then ShowPreparing(False);
end;

// Iosevka NF is added even when missing, since setup installs it.
procedure LoadFonts;
var
  Names: TArrayOfString;
  Path: String;
  I, Code: Integer;
begin
  Path := ExpandConstant('{tmp}\fonts.txt');
  Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -Command "Add-Type -AssemblyName System.Drawing; ' +
    '[Drawing.Text.InstalledFontCollection]::new().Families.Name | Set-Content -Encoding UTF8 -LiteralPath ''' + Path + '''"',
    '', SW_HIDE, ewWaitUntilTerminated, Code);
  if LoadStringsFromFile(Path, Names) then
    for I := 0 to GetArrayLength(Names) - 1 do
      if (Names[I] <> '') and (Length(Names[I]) <= 100) and (Pos('"', Names[I]) = 0) and (Pos('\', Names[I]) = 0) then
        FontList.Items.Add(Names[I]);
  if FontList.Items.IndexOf('Iosevka NF') < 0 then
    FontList.Items.Add('Iosevka NF');
  FontList.ItemIndex := FontList.Items.IndexOf('Iosevka NF');
end;

// Finds the line the shell writes, or the same text as setup writes it.
function HasUpdateChoices(): Boolean;
var
  Lines: TArrayOfString;
  I: Integer;
begin
  Result := False;
  if not LoadStringsFromFile(ExpandConstant('{localappdata}\aeos\settings.json'), Lines) then exit;
  for I := 0 to GetArrayLength(Lines) - 1 do
    if (Pos('"updates": {', Lines[I]) > 0) or (Pos('"updates":{', Lines[I]) > 0) or (Pos('"updates":  {', Lines[I]) > 0) then
      Result := True;
end;

function AddUpdateList(Text: String; var Top: Integer): TNewComboBox;
var
  Name: TNewStaticText;
begin
  Name := TNewStaticText.Create(UpdatesPage);
  Name.Parent := UpdatesPage.Surface;
  Name.Caption := Text;
  Name.Top := Top;
  Result := TNewComboBox.Create(UpdatesPage);
  Result.Parent := UpdatesPage.Surface;
  Result.Style := csDropDownList;
  Result.Top := Name.Top + Name.Height + ScaleY(4);
  Result.Width := UpdatesPage.SurfaceWidth;
  Name.FocusControl := Result;
  Top := Result.Top + Result.Height + ScaleY(12);
end;

// Nightlies are always checked daily.
procedure UpdateChannelChanged(Sender: TObject);
begin
  UpdateFrequency.Enabled := UpdateChannel.Text <> 'Nightly';
  if not UpdateFrequency.Enabled then UpdateFrequency.ItemIndex := 0;
end;

procedure CreateUpdatesPage;
var
  Top: Integer;
  Note: TNewStaticText;
begin
  UpdatesPage := CreateCustomPage(ThemePage.ID, 'Automatic Updates', 'Choose how to update Aeos.');
  Top := 0;
  UpdateMode := AddUpdateList('Updates', Top);
  UpdateMode.Items.Add('Disabled');
  UpdateMode.Items.Add('Download only');
  UpdateMode.Items.Add('Automatic install');
  UpdateMode.ItemIndex := 0;
#if Channel != "nightly"
  UpdateChannel := AddUpdateList('Channel', Top);
#if HasStable
  UpdateChannel.Items.Add('Stable');
#endif
  UpdateChannel.Items.Add('Beta');
  UpdateChannel.Items.Add('Nightly');
  UpdateChannel.ItemIndex := UpdateChannel.Items.IndexOf('{#Channel == "stable" ? "Stable" : "Beta"}');
  UpdateFrequency := AddUpdateList('Check frequency', Top);
  UpdateFrequency.Items.Add('Daily');
  UpdateFrequency.Items.Add('Weekly');
  UpdateFrequency.Items.Add('Monthly');
  UpdateFrequency.ItemIndex := 0;
  UpdateChannel.OnChange := @UpdateChannelChanged;
#endif
  Note := TNewStaticText.Create(UpdatesPage);
  Note.Parent := UpdatesPage.Surface;
  Note.Top := Top;
  Note.AutoSize := False;
  Note.WordWrap := True;
  Note.Width := UpdatesPage.SurfaceWidth;
  Note.Height := ScaleY(56);
  Note.Caption := 'Automatic install asks before it installs an update. Aeos contacts GitHub to check for and download updates. ' +
    'You can change this later in Settings > Updates.';
end;

// Without the page, only a Nightly installer changes these preferences. It keeps the mode.
function UpdateChoices(): String;
begin
  Result := '';
#if Channel == "nightly"
  Result := ' -UpdateChannel nightly -UpdateFrequency daily';
#endif
  if WizardSilent or ShouldSkipPage(UpdatesPage.ID) then exit;
  case UpdateMode.ItemIndex of
    0: Result := Result + ' -UpdateMode disabled';
    1: Result := Result + ' -UpdateMode download';
    2: Result := Result + ' -UpdateMode install';
  end;
#if Channel != "nightly"
  Result := Result + ' -UpdateChannel ' + Lowercase(UpdateChannel.Text) + ' -UpdateFrequency ' + Lowercase(UpdateFrequency.Text);
#endif
end;

procedure SelectUpdateChoice(List: TNewComboBox; Value: String);
var
  I: Integer;
begin
  for I := 0 to List.Items.Count - 1 do
    if Lowercase(List.Items[I]) = Value then List.ItemIndex := I;
end;

// The log stays in the user's temporary folder after setup closes.
procedure OpenLog(Sender: TObject);
var
  Code: Integer;
begin
  ShellExecAsOriginalUser('open', ExpandConstant('{log}'), '', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

// Shows the steps below the progress bar.
procedure CreateStepList(Page: TNewNotebookPage; Bar: TNewProgressBar);
begin
  StepList := TNewMemo.Create(Page);
  StepList.Parent := Page;
  StepList.Left := Bar.Left;
  StepList.Top := Bar.Top + Bar.Height + ScaleY(12);
  StepList.Width := Bar.Width;
  StepList.Height := Page.ClientHeight - StepList.Top;
  StepList.ReadOnly := True;
  StepList.TabStop := False;
  StepList.ScrollBars := ssVertical;
end;

procedure InitializeUninstallProgressForm();
begin
  with UninstallProgressForm do begin
    ProgressBar.Top := StatusLabel.Top + StatusLabel.Height + ScaleY(6);
    CreateStepList(InstallingPage, ProgressBar);
    StepList.Height := StepList.Height - ScaleY(12);
  end;
end;

procedure AddStepList;
var
  Link: TNewStaticText;
begin
  // Setup changes the text of its own labels while it copies files.
  WizardForm.StatusLabel.Visible := False;
  WizardForm.FilenameLabel.Visible := False;
  StepLabel := TNewStaticText.Create(WizardForm);
  StepLabel.Parent := WizardForm.InstallingPage;
  StepLabel.Top := WizardForm.StatusLabel.Top;
  StepLabel.Left := WizardForm.StatusLabel.Left;
  StepLabel.Caption := 'Installing Aeos...';
  WizardForm.ProgressGauge.Top := StepLabel.Top + StepLabel.Height + ScaleY(6);
  // Setup backs up and stops an installed version before that page, which can take a while.
  PreparingStepLabel := TNewStaticText.Create(WizardForm);
  PreparingStepLabel.Parent := WizardForm.PreparingPage;
  PreparingStepLabel.Top := StepLabel.Top;
  PreparingStepLabel.Left := StepLabel.Left;
  PreparingStepLabel.Caption := 'Preparing to install Aeos...';
  PreparingBar := TNewProgressBar.Create(WizardForm);
  PreparingBar.Parent := WizardForm.PreparingPage;
  PreparingBar.Left := WizardForm.ProgressGauge.Left;
  PreparingBar.Top := WizardForm.ProgressGauge.Top;
  PreparingBar.Width := WizardForm.ProgressGauge.Width;
  PreparingBar.Height := WizardForm.ProgressGauge.Height;
  PreparingBar.Style := npbstMarquee;
  CreateStepList(WizardForm.PreparingPage, PreparingBar);
  Link := TNewStaticText.Create(WizardForm);
  Link.Parent := WizardForm.FinishedPage;
  Link.Caption := 'View log';
  Link.Cursor := crHand;
  Link.Font.Color := clHotLight;
  Link.Font.Style := [fsUnderline];
  Link.Left := WizardForm.FinishedLabel.Left;
  Link.Top := WizardForm.FinishedPage.ClientHeight - Link.Height - ScaleY(12);
  Link.OnClick := @OpenLog;
end;

procedure InitializeWizard;
var
  I: Integer;
begin
  AddStepList;
  UpgradePage := CreateInputOptionPage(wpWelcome, 'Upgrade Aeos',
    'Choose how to upgrade.',
    'A clean installation resets your preferences, including themes, shortcuts, and tiling rules. ' +
    'You can choose your modifier, layout, font, theme, and Windows settings again. Tasks, notes, and timer data stay.',
    True, False);
  UpgradePage.Add('Keep my settings');
  UpgradePage.Add('Clean installation');
  UpgradePage.SelectedValueIndex := 0;
  FoundSettings := not Upgrade and FileExists(ExpandConstant('{localappdata}\aeos\settings.json'));
  ImportPage := CreateInputOptionPage(UpgradePage.ID, 'Settings', 'Import your settings?',
    'Aeos found settings from an earlier installation, including shortcuts, layout, font, theme, and tiling rules. ' +
    'Importing them skips the remaining choices and reapplies the Windows changes you kept, except app removals. ' +
    'You can change Windows options later in Settings > Windows.',
    True, False);
  ImportPage.Add('Import my settings');
  ImportPage.Add('Start with new settings');
  ImportPage.SelectedValueIndex := 0;
  Modifier := CreateInputOptionPage(ImportPage.ID, 'Keyboard shortcuts',
    'Choose a modifier key.',
    'Aeos starts at sign-in, hides the taskbar, and arranges windows. Its administrator task handles keyboard input.' + #13#10#13#10 +
    'With Win selected, use Ctrl+Esc to open Start. Win+Ctrl+Alt+Backspace returns to Windows without signing out.',
    True, False);
  Modifier.Add('Win');
  Modifier.Add('Alt');
  Modifier.Add('Ctrl + Alt');
  Modifier.SelectedValueIndex := 0;
  LayoutPage := CreateInputOptionPage(Modifier.ID, 'Layout', 'Choose a default layout.',
    'Float leaves windows where you put them. You can change it later in Aeos Settings.',
    True, False);
  for I := 0 to LayoutCount - 1 do
    LayoutPage.Add(LayoutName(I));
  LayoutPage.SelectedValueIndex := 0;
  FontPage := CreateCustomPage(LayoutPage.ID, 'Font', 'Choose a font for Aeos.');
  FontList := TNewComboBox.Create(FontPage);
  FontList.Parent := FontPage.Surface;
  FontList.Style := csDropDownList;
  FontList.Sorted := True;
  FontList.Width := FontPage.SurfaceWidth;
  if not Upgrade then LoadFonts;
  ThemePage := CreateInputOptionPage(FontPage.ID, 'Theme', 'Choose a color theme.',
    'You can change it later in Aeos Settings. To use its wallpaper, select Sync wallpaper with theme on the next page.',
    True, True);
  for I := 0 to ThemeCount - 1 do
    ThemePage.Add(ThemeName(I));
  ThemePage.SelectedValueIndex := 0;
  FoundUpdateChoices := HasUpdateChoices();
  CreateUpdatesPage;
end;

// Exit code of setup.ps1, or -1 if it could not start.
#define I
function TaskName(Index: Integer): String;
begin
  case Index of
#sub EmitTaskName
    {#I}: Result := '{#TaskNames[I]}';
#endsub
#for {I = 0; I < OptionCount; I++} EmitTaskName
  end;
end;

function ChangeName(Index: Integer): String;
begin
  case Index of
#sub EmitChangeName
    {#I}: Result := '{#ChangeNames[I]}';
#endsub
#for {I = 0; I < OptionCount; I++} EmitChangeName
  end;
end;

// Uninstall also lists changes made outside the wizard.
function ChangeLabel(Change: String): String;
var
  I: Integer;
begin
  Result := Change;
  for I := 0 to TaskCount - 1 do
    if ChangeName(I) = Change then
      case I of
#sub EmitChangeLabel
        {#I}: Result := '{#ChangeLabels[I]}';
#endsub
#for {I = 0; I < OptionCount; I++} EmitChangeLabel
      end;
  if Change = 'wallpaper' then Result := 'Set the wallpaper'
  else if Change = 'all-desktops-wallpaper' then Result := 'Set the wallpaper on every desktop'
  else if Change = 'lock-screen' then Result := 'Set the lock screen picture'
  else if Change = 'focus-raise' then Result := 'Raise the focused window'
  else if Change = 'focus-delay' then Result := 'Set the focus delay'
  else if Change = 'caps-ctrl' then Result := 'Use Caps Lock as Ctrl';
end;

// Adds a step from the scripts. "name: result" gets the change's label.
procedure ShowStep(const S: String; const Error, FirstLine: Boolean);
var
  Step: String;
  Colon: Integer;
begin
  Step := S;
  Colon := Pos(': ', Step);
  if Colon > 1 then
    Step := ChangeLabel(Copy(Step, 1, Colon - 1)) + Copy(Step, Colon, Length(Step));
  AddStep(Step);
end;

function RunScript(Script, Args: String): Integer;
begin
  try
    if not ExecAndLogOutput(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' + Script + '" ' + Args,
      '', SW_HIDE, ewWaitUntilTerminated, Result, @ShowStep) then
      Result := -1;
  except
    Log(GetExceptionMessage);
    Result := -1;
  end;
end;

function RunSetup(Args: String): Integer;
begin
  Result := RunScript(ExpandConstant('{app}\setup.ps1'), Args);
end;

procedure ReadSetupLog(Path: String; var Message: String);
var
  Lines: TArrayOfString;
  I: Integer;
begin
  if not LoadStringsFromFile(Path, Lines) then exit;
  Message := '';
  for I := 0 to GetArrayLength(Lines) - 1 do
    Message := Message + #13#10 + Lines[I];
end;

function SetupErrors(): String;
begin
  Result := '';
  ReadSetupLog(ExpandConstant('{commonpf64}\aeos\setup.log'), Result);
  if Pos('User setup failed', Result) > 0 then
    ReadSetupLog(ExpandConstant('{localappdata}\aeos\setup.log'), Result);
end;

// Returns what to tell the user. The scripts beside the backup belong to this version.
function UndoUpgrade(): String;
var
  Reason: String;
begin
  UpgradeStarted := False;
  Reason := SetupErrors();
  case RunScript(ExpandConstant('{commonpf64}\aeos\upgrade\scripts\setup.ps1'), '-Mode UndoUpgrade') of
    0: Result := 'Setup restored your previous version and settings. You can run this installer again.';
    2: Result := 'Setup restored your previous version and settings, but Aeos did not start. Sign out and back in.';
  else
    Result := 'Setup could not restore your previous version. Sign out and back in to try again, or run this installer again. ' +
      'Your settings and recovery records are still there.' + #13#10#13#10 +
      'If windows are missing, press Win+Ctrl+Alt+Backspace.';
  end;
  Result := Result + #13#10 + Reason;
end;

function Configure(Args: String): Boolean;
var
  Code: Integer;
  Reason: String;
begin
  Code := RunSetup(Args);
  Result := (Code = 0) or (Code = 2);
  if Code <> 2 then exit;
  Reason := SetupErrors();
  if Reason = '' then ReadSetupLog(ExpandConstant('{localappdata}\aeos\setup.log'), Reason);
  ShowAboveWindow('Aeos was installed, but setup could not finish some changes:' + #13#10 + Reason, mbInformation);
end;

function IsRemoval(Change: String): Boolean;
begin
  Result := (Change = 'copilot-app') or (Change = 'recall') or (Change = 'widgets-app') or (Change = 'onedrive-uninstall');
end;

function SupportsSkipLockScreen(): Boolean;
var
  Edition: String;
begin
  Result := RegQueryStringValue(HKLM64, 'SOFTWARE\Microsoft\Windows NT\CurrentVersion', 'EditionID', Edition) and
    ((Pos('Professional', Edition) = 1) or (Pos('Education', Edition) = 1) or
     (Pos('Enterprise', Edition) = 1) or (Pos('IoTEnterprise', Edition) = 1));
end;

function EdgeInstalled(): Boolean;
begin
  Result := FileExists(ExpandConstant('{commonpf32}\Microsoft\Edge\Application\msedge.exe')) or
    FileExists(ExpandConstant('{commonpf64}\Microsoft\Edge\Application\msedge.exe'));
end;

function ReadOptions(Path: String; var Output: TExecOutput): Boolean;
var
  Code: Integer;
begin
  Result := ExecAndCaptureOutput(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' + Path + '"',
    '', SW_HIDE, ewWaitUntilTerminated, Code, Output) and (Code = 0) and not Output.Error;
end;

function LoadOptions(): Boolean;
var
  Output: TExecOutput;
  I, J: Integer;
  Line: String;
begin
  Result := False;
  if not FileExists(ExpandConstant('{tmp}\options.ps1')) then
    ExtractTemporaryFile('options.ps1');
  if not ReadOptions(ExpandConstant('{tmp}\options.ps1'), Output) then exit;
  LoadFonts;
  for I := 0 to GetArrayLength(Output.StdOut) - 1 do begin
    Line := Output.StdOut[I];
    if Line = 'modifier=alt' then Modifier.SelectedValueIndex := 1
    else if Line = 'modifier=ctrl + alt' then Modifier.SelectedValueIndex := 2
    else if Pos('font=', Line) = 1 then begin
      J := FontList.Items.IndexOf(Copy(Line, 6, Length(Line)));
      if J >= 0 then FontList.ItemIndex := J;
    end else if Pos('theme=', Line) = 1 then begin
      for J := 0 to ThemeCount - 1 do
        if Copy(Line, 7, Length(Line)) = ThemeId(J) then ThemePage.SelectedValueIndex := J;
    end else if Pos('layout=', Line) = 1 then begin
      for J := 0 to LayoutCount - 1 do
        if Copy(Line, 8, Length(Line)) = LayoutId(J) then LayoutPage.SelectedValueIndex := J;
    end else if Line = 'update-mode=download' then UpdateMode.ItemIndex := 1
    else if Line = 'update-mode=install' then UpdateMode.ItemIndex := 2
#if Channel != "nightly"
    else if Pos('update-channel=', Line) = 1 then begin
      SelectUpdateChoice(UpdateChannel, Copy(Line, 16, Length(Line)));
      UpdateChannelChanged(nil);
    end else if (Pos('update-frequency=', Line) = 1) and UpdateFrequency.Enabled then
      SelectUpdateChoice(UpdateFrequency, Copy(Line, 18, Length(Line)))
#endif
    else
      for J := 0 to TaskCount - 1 do
        if Line = ChangeName(J) then WasOn[J] := True;
  end;
  OptionsLoaded := True;
  Result := True;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  I: Integer;
begin
  if (CurPageID = wpFinished) and (FailureMessage <> '') then begin
    WizardForm.FinishedHeadingLabel.Caption := FailureHeading;
    WizardForm.FinishedLabel.Caption := FailureMessage;
    WizardForm.FinishedLabel.Height := WizardForm.FinishedPage.ClientHeight - WizardForm.FinishedLabel.Top - ScaleY(40);
  end;
  // Keeps the steps so far above the ones that follow.
  if CurPageID = wpInstalling then StepList.Parent := WizardForm.InstallingPage;
  if (CurPageID <> wpSelectTasks) or not CleanInstall() or TasksInitialized then exit;
  WizardForm.SelectTasksLabel.Caption :=
    'Your current options are checked. Uncheck an option to undo it where possible.';
  for I := 0 to TaskCount - 1 do begin
    if WasOn[I] then WizardSelectTasks(TaskName(I))
    else WizardSelectTasks('!' + TaskName(I));
    // The user can't uncheck a task hidden on this PC.
    WasOn[I] := WizardIsTaskSelected(TaskName(I));
  end;
  TasksInitialized := True;
end;

function UpdateReadyMemo(Space, NewLine, MemoUserInfoInfo, MemoDirInfo, MemoTypeInfo,
  MemoComponentsInfo, MemoGroupInfo, MemoTasksInfo: String): String;
begin
  if Upgrade and not CleanInstall() then
    Result := 'Upgrade Aeos and keep your settings.'
  else if ImportSettings() then
    Result := 'Install Aeos and import your settings and kept Windows changes.'
  else begin
    Result := MemoTasksInfo;
    if CleanInstall() then
      Result := 'Reset Aeos preferences and restore unchecked options where possible.' +
        NewLine + 'Tasks, notes, and timer data will be kept.' + NewLine + NewLine + MemoTasksInfo;
  end;
end;

// Silent installs skip removals.
function SelectedRemovals(): String;
var
  I: Integer;
begin
  Result := '';
  for I := 0 to TaskCount - 1 do
    if not WasOn[I] and WizardIsTaskSelected(TaskName(I)) and IsRemoval(ChangeName(I)) then
      Result := Result + #13#10 + '- ' + ChangeName(I);
end;

function IsNewForAllAccounts(Index: Integer): Boolean;
begin
  Result := not WasOn[Index] and WizardIsTaskSelected(TaskName(Index)) and
    (Pos('for all accounts', ChangeLabel(ChangeName(Index))) > 0);
end;

// Windows keeps 1 here while System Protection is on. This is undocumented, checked on build 26300. If it is
// wrong, the agent still refuses to change settings for all accounts without a restore point.
function SystemProtectionIsOn(): Boolean;
var
  Interval: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64, 'SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore', 'RPSessionInterval', Interval) and
    (Interval <> 0);
end;

// Unchecks the changes that need a restore point if the user doesn't want System Protection.
procedure AskForSystemProtection();
var
  I: Integer;
  Names, Tasks: String;
begin
  EnableSystemProtection := False;
  if SystemProtectionIsOn() then exit;
  for I := 0 to TaskCount - 1 do
    if IsNewForAllAccounts(I) then begin
      Names := Names + #13#10 + '- ' + ChangeLabel(ChangeName(I));
      Tasks := Tasks + ',!' + TaskName(I);
    end;
  if Names = '' then exit;
  EnableSystemProtection := MsgBox('System Protection is off. Aeos needs a restore point before it changes settings for all accounts.' + #13#10#13#10 +
    'Turn on System Protection? If you choose No, setup skips:' + Names, mbConfirmation, MB_YESNO) = IDYES;
  if not EnableSystemProtection then WizardSelectTasks(Copy(Tasks, 2, Length(Tasks)));
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = UpgradePage.ID) and CleanInstall() and not OptionsLoaded then begin
    Result := LoadOptions();
    if not Result then
      MsgBox('Could not read your current settings. Start the Aeos agent and try again, or choose Keep my settings.', mbError, MB_OK);
  end;
  if (CurPageID = wpSelectTasks) and (SelectedRemovals() <> '') then
    Result := MsgBox('These choices remove parts of Windows:' + SelectedRemovals() + #13#10#13#10 +
      'Removal permanently deletes app settings and any selected Recall snapshots. ' +
      'Uninstalling OneDrive can interrupt sync and access to files that are only online. ' +
      'Apps can be registered again or reinstalled from the Microsoft Store later.' + #13#10#13#10 +
      'Continue with these removals?', mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES;
  if (CurPageID = wpSelectTasks) and Result and not WizardSilent then AskForSystemProtection();
end;

function SelectedChanges(): String;
var
  I: Integer;
  Change, ApplyList, RestoreList: String;
begin
  Result := '';
  ApplyList := '';
  RestoreList := '';
  for I := 0 to TaskCount - 1 do begin
    Change := ChangeName(I);
    if WizardIsTaskSelected(TaskName(I)) then begin
      if (not WasOn[I] or (Change = 'wallpaper-sync') or (Change = 'lock-screen-sync')) and
         not (WizardSilent and IsRemoval(Change)) then
        ApplyList := ApplyList + ',' + Change;
    end else if WasOn[I] then
      RestoreList := RestoreList + ',' + Change;
  end;
  if ApplyList <> '' then Result := ' -Changes ' + Copy(ApplyList, 2, Length(ApplyList));
  if RestoreList <> '' then Result := Result + ' -Restore ' + Copy(RestoreList, 2, Length(RestoreList));
  if EnableSystemProtection then Result := Result + ' -EnableSystemProtection';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Key, Choices: String;
begin
  if CurStep <> ssPostInstall then exit;
  Choices := '';
  // The scripts can't report how far they are, so keep the bar moving while they run.
  WizardForm.ProgressGauge.Style := npbstMarquee;
  if not Upgrade or CleanInstall() then begin
    if ImportSettings() then
      Choices := ' -ImportSettings'
    else begin
      case Modifier.SelectedValueIndex of
        1: Key := 'Alt';
        2: Key := 'CtrlAlt';
        else Key := 'Win';
      end;
      Choices := ' -Modifier ' + Key + ' -Font "' + FontList.Text + '" -Theme ' +
        ThemeId(ThemePage.SelectedValueIndex) + ' -Layout ' + LayoutId(LayoutPage.SelectedValueIndex) + SelectedChanges();
    end;
    if CleanInstall() then Choices := ' -Clean' + Choices;
  end;
  Choices := Choices + UpdateChoices();
  if Upgrade then begin
    if Configure('-Mode Upgrade' + Choices) then
      UpgradeStarted := False
    else begin
      StepLabel.Caption := 'The new version did not start. Restoring your previous version...';
      FailureHeading := 'Aeos was not upgraded';
      FailureMessage := UndoUpgrade();
    end;
  end else if not Configure('-Mode Install' + Choices) then begin
    FailureHeading := 'Aeos was not installed';
    FailureMessage := SetupErrors();
    if Configure('-Mode Remove -Rollback') then begin
      RemoveFailedInstall();
      FailureMessage := 'Setup reverted its changes to Windows.' + #13#10 + FailureMessage;
    end else
      FailureMessage := 'Setup could not revert every change to Windows. Uninstall Aeos to try again.' + #13#10 + FailureMessage;
  end;
end;

// Offers a restart on the last page. Upgrades that keep the settings change no Windows options, and Inno
// Setup can restart without asking after a silent setup.
function NeedRestart(): Boolean;
begin
  Result := not WizardSilent and (FailureMessage = '') and (not Upgrade or CleanInstall());
end;

// An updater running setup silently has no other way to tell.
function GetCustomSetupExitCode(): Integer;
begin
  Result := 0;
  if FailureMessage <> '' then Result := 1;
end;

// Setup can also stop while it copies files, before CurStepChanged can restore anything.
procedure DeinitializeSetup();
begin
  if UpgradeStarted then
    ShowAboveWindow('Aeos was not upgraded.' + #13#10#13#10 + UndoUpgrade(), mbError);
end;

// False means the agent did not answer. An empty list can still be a valid reply.
function AppliedChanges(var List: String; var Removals: Boolean): Boolean;
var
  Output: TExecOutput;
  I: Integer;
  Line: String;
begin
  List := '';
  Removals := False;
  Result := ReadOptions(ExpandConstant('{app}\options.ps1'), Output);
  if not Result then exit;
  for I := 0 to GetArrayLength(Output.StdOut) - 1 do begin
    Line := Output.StdOut[I];
    // Settings lines, and the changes uninstall always undoes.
    if (Pos('=', Line) > 0) or (Line = 'wallpaper-sync') or (Line = 'lock-screen-sync') or
       (Line = 'shortcuts') or (Line = 'notification-popups') or (Line = 'automatic-sign-in') then
      continue;
    List := List + #13#10 + '- ' + ChangeLabel(Line);
    if IsRemoval(Line) then Removals := True;
  end;
end;

function UninstallChoices(): String;
var
  List, Question: String;
  Removals: Boolean;
begin
  Result := '';
  if not AppliedChanges(List, Removals) then
    Question := 'Keep the Windows changes Aeos made?'
  else if List <> '' then begin
    Question := 'Keep these Windows changes?' + #13#10 + List;
    if Removals then
      Question := Question + #13#10#13#10 + 'Removed apps stay removed if Windows can''t register them again.';
  end else
    Question := '';
  if (Question <> '') and (MsgBox(Question + #13#10#13#10 + 'Aeos always undoes automatic sign-in.',
    mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
    Result := ' -KeepWallpaper -KeepGroups all';
  if MsgBox('Keep your Aeos settings?', mbConfirmation, MB_YESNO) = IDNO then
    Result := Result + ' -DeleteSettings';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Args, Failure: String;
begin
  if CurUninstallStep <> usUninstall then exit;
  Args := '-Mode Remove';
  // MsgBox shows even in a silent uninstall.
  if not UninstallSilent() then Args := Args + UninstallChoices();
  if RunSetup(Args) = 0 then exit;
  Failure := 'Uninstall did not finish. Aeos stays installed, so you can run the uninstaller again.' + #13#10 + SetupErrors();
  if UninstallSilent() then Log(Failure) else ShowAboveWindow(Failure, mbError);
  Abort();
end;
