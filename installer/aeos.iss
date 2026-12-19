#define Payload "build\" + Arch + "\"
#define WakuPage "https://github.com/JanDeDobbeleer/waku/releases/tag/v" + Waku
[Setup]
AppId=Aeos
AppName=Aeos
; build.ps1 sets the version, label, and file name. Development builds use DEV.
AppVersion={#Version}
AppVerName=Aeos {#Label}
VersionInfoVersion={#FileVersion}
#if Version == "DEV"
VersionInfoTextVersion=DEV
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

; One checkbox per optional group, over one checkbox per change. ChangeName maps each child task to
; the agent's change name. user.ps1 checks the same names. Edge changes appear only with Edge
; installed.
[Tasks]
Name: "remaps"; Description: "Keyboard remaps"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "remaps\capsescape"; Description: "Use Caps Lock as Escape"; Flags: unchecked
Name: "remaps\copilotkey"; Description: "Open launcher with Copilot key"; Flags: unchecked
Name: "pointer"; Description: "Mouse and pointer"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "pointer\focusfollowsmouse"; Description: "Enable focus follows mouse"; Flags: unchecked
Name: "pointer\mouseacceleration"; Description: "Disable mouse acceleration"; Flags: unchecked
Name: "pointer\stickykeysprompt"; Description: "Disable Sticky Keys prompt"; Flags: unchecked
Name: "pointer\filterkeysprompt"; Description: "Disable Filter Keys prompt"; Flags: unchecked
Name: "windowbehavior"; Description: "Window behavior"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "windowbehavior\superdrag"; Description: "Enable Mod+drag to move or resize"; Flags: unchecked
Name: "windowbehavior\aeroshake"; Description: "Disable Aero Shake"; Flags: unchecked
Name: "windowbehavior\edgearrange"; Description: "Disable snapping at screen edges"; Flags: unchecked
Name: "windowbehavior\alttabtabs"; Description: "Disable Edge tabs in Alt+Tab"; Flags: unchecked
Name: "panels"; Description: "Aeos panels"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "panels\switcherkey"; Description: "Use Aeos for Alt+Tab"; Flags: unchecked
Name: "panels\quicksettingskey"; Description: "Win+A quick settings with Win modifier"; Flags: unchecked
Name: "panels\notificationskey"; Description: "Win+N notifications with Win modifier"; Flags: unchecked
Name: "panels\notificationpopups"; Description: "Use Aeos notification pop-ups"; Flags: unchecked
Name: "panels\poweruserkey"; Description: "Win+X power-user menu with Win modifier"; Flags: unchecked
Name: "panels\overviewkey"; Description: "Win+Tab overview with Win modifier"; Flags: unchecked
Name: "panels\classicmenu"; Description: "Full right-click menu (requires relog)"; Flags: unchecked
Name: "ai"; Description: "AI"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "ai\copilotapp"; Description: "Remove the Copilot app"; Flags: unchecked
Name: "ai\recall"; Description: "Remove Recall for all accounts (requires reboot)"; Flags: unchecked
Name: "ai\clicktodo"; Description: "Disable Click to Do"; Flags: unchecked
Name: "ai\paintai"; Description: "Disable AI in Paint for all accounts"; Flags: unchecked
Name: "ai\notepadai"; Description: "Disable AI in Notepad for all accounts"; Flags: unchecked
Name: "ai\edgecopilot"; Description: "Disable Edge Copilot for all accounts"; Flags: unchecked; Check: EdgeInstalled
Name: "ads"; Description: "Ads and suggestions"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "ads\startrecommendations"; Description: "Disable Start recommendations"; Flags: unchecked
Name: "ads\settingssuggestions"; Description: "Disable Settings suggestions"; Flags: unchecked
Name: "ads\setupreminders"; Description: "Disable setup reminders"; Flags: unchecked
Name: "ads\windowstips"; Description: "Disable Windows tips"; Flags: unchecked
Name: "ads\lockscreentips"; Description: "Disable lock screen tips"; Flags: unchecked
Name: "webcloud"; Description: "Web and cloud"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "webcloud\websearch"; Description: "Disable web results in Search for all accounts"; Flags: unchecked
Name: "webcloud\widgets"; Description: "Disable Widgets and news for all accounts"; Flags: unchecked
Name: "webcloud\widgetsapp"; Description: "Remove Widgets"; Flags: unchecked
Name: "webcloud\onedrivestartup"; Description: "Disable OneDrive at sign-in"; Flags: unchecked
Name: "webcloud\onedriveuninstall"; Description: "Uninstall OneDrive"; Flags: unchecked
Name: "webcloud\edgeprompts"; Description: "Disable Edge prompts and background activity for all accounts"; Flags: unchecked; Check: EdgeInstalled
Name: "privacy"; Description: "Privacy"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "privacy\diagnosticdata"; Description: "Minimize diagnostic data for all accounts"; Flags: unchecked
Name: "privacy\tailoredexperiences"; Description: "Disable tailored experiences"; Flags: unchecked
Name: "privacy\advertisingid"; Description: "Disable advertising ID"; Flags: unchecked
Name: "privacy\feedbackprompts"; Description: "Disable feedback prompts"; Flags: unchecked
Name: "privacy\activityhistory"; Description: "Disable activity history for all accounts"; Flags: unchecked
Name: "themesync"; Description: "Theme Sync"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "themesync\windowsmode"; Description: "Sync light and dark mode with theme"; Flags: unchecked
Name: "themesync\accentcolor"; Description: "Sync accent color with theme"; Flags: unchecked
Name: "themesync\transparency"; Description: "Disable transparency effects"; Flags: unchecked
Name: "themesync\focusborder"; Description: "Use themed focus border"; Flags: unchecked
Name: "themesync\squarecorners"; Description: "Square window corners"; Flags: unchecked
Name: "themesync\themedtitlebars"; Description: "Use themed title bars"; Flags: unchecked
Name: "themesync\wallpapersync"; Description: "Sync wallpaper with theme on every desktop"; Flags: unchecked
Name: "themesync\lockscreensync"; Description: "Sync lock screen with wallpaper"; Flags: unchecked
Name: "signin"; Description: "Sign-in"; GroupDescription: "Optional Windows settings"; Flags: unchecked
Name: "signin\skiplockscreen"; Description: "Skip lock screen for all accounts"; Flags: unchecked; Check: SupportsSkipLockScreen
Name: "signin\background"; Description: "Use the lock screen picture at sign-in"; Flags: unchecked

[InstallDelete]
; Files removed from the shell must not survive an upgrade.
Type: filesandordirs; Name: "{app}\shell"

[Files]
Source: "options.ps1"; Flags: dontcopy
Source: "options.ps1"; DestDir: "{app}"
Source: "prepare.ps1"; Flags: dontcopy
Source: "receipt.ps1"; Flags: dontcopy
Source: "receipt.ps1"; DestDir: "{app}"
Source: "..\agent\target\{#Target}\release\aeos*.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Payload}waku-{#Waku}.msix"; DestDir: "{app}"; DestName: "waku.msix"
Source: "{#Payload}IosevkaNerdFont-Regular.ttf"; DestDir: "{app}"
Source: "{#Payload}*LICENSE*"; DestDir: "{app}"
Source: "{#Payload}Iosevka-README.md"; DestDir: "{app}"
Source: "..\LICENSE"; DestDir: "{app}"
Source: "setup.ps1"; DestDir: "{app}"
Source: "user.ps1"; DestDir: "{app}"
Source: "WAKU_VERSION"; DestDir: "{app}"
Source: "..\shell.qml"; DestDir: "{app}\shell"
Source: "..\theme.qml"; DestDir: "{app}\shell"
Source: "..\defaults.json"; DestDir: "{app}\shell"
Source: "{#Payload}version.txt"; DestDir: "{app}\shell"
Source: "..\wallpapers\*"; DestDir: "{app}\shell\wallpapers"; Flags: recursesubdirs
Source: "build\wallpapers\*"; DestDir: "{app}\shell\wallpapers"; Flags: recursesubdirs
Source: "..\modules\Aeos\*.qml"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs
Source: "..\modules\Aeos\*.js"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs
Source: "..\modules\Aeos\qmldir"; DestDir: "{app}\shell\modules\Aeos"; Flags: recursesubdirs

[Code]
const
  TaskCount = 49;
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
  Upgrade: Boolean;
  OptionsLoaded, TasksInitialized: Boolean;
  WasOn: array [0..TaskCount - 1] of Boolean;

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

function CleanInstall(): Boolean;
begin
  Result := Upgrade and not WizardSilent and (UpgradePage.SelectedValueIndex = 1);
end;

// A new install over settings an earlier install left, where the user chose to import them.
function ImportSettings(): Boolean;
begin
  Result := FoundSettings and (ImportPage.SelectedValueIndex = 0);
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  if PageID = UpgradePage.ID then
    Result := not Upgrade
  else if PageID = ImportPage.ID then
    Result := not FoundSettings
  else
    Result := ((Upgrade and not CleanInstall()) or ImportSettings()) and
      ((PageID = Modifier.ID) or (PageID = LayoutPage.ID) or (PageID = FontPage.ID) or (PageID = ThemePage.ID) or
       (PageID = wpSelectTasks));
end;

// Built-in themes in themes.js, in its order. tools/test.py checks the ids.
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

// Layouts in layouts.js, in its order. tools/test.py checks the ids and names.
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
begin
  Result := '';
  if CompareText(ExpandConstant('{app}'), ExpandConstant('{commonpf64}\aeos')) <> 0 then
    Result := 'The agent must be installed in Program Files.'
  else begin
    // Checks the account and waku. On an upgrade, shows hidden windows and stops the agent.
    if not FileExists(ExpandConstant('{tmp}\receipt.ps1')) then
      ExtractTemporaryFile('receipt.ps1');
    if not FileExists(ExpandConstant('{tmp}\prepare.ps1')) then
      ExtractTemporaryFile('prepare.ps1');
    if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
      '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
      ExpandConstant('{tmp}\prepare.ps1') + '" -WakuVersion {#Waku}',
      '', SW_HIDE, ewWaitUntilTerminated, Code) then
      Code := 1;
    case Code of
      0: ;
      2: Result := 'Upgrade from the account that installed Aeos.';
      3: begin
        if SuppressibleMsgBox('Aeos needs waku {#Waku}. Open its download page?', mbConfirmation, MB_YESNO, IDNO) = IDYES then
          ShellExec('open', '{#WakuPage}', '', '', SW_SHOWNORMAL, ewNoWait, Code);
        Result := 'Install waku {#Waku} from {#WakuPage}, then run setup again.';
      end;
      5: Result := 'Restore %LOCALAPPDATA%\aeos\installation.json from a backup of this installation and retry.';
      4: Result := 'Aeos could not show the windows it hid. Run aeosctl windows restore, then try again.';
    else
      if Upgrade then
        Result := 'Stop the Aeos agent before upgrading.'
      else
        Result := 'Setup could not check the installed waku.';
    end;
  end;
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

procedure InitializeWizard;
var
  I: Integer;
begin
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
    'Aeos starts at sign-in, hides the taskbar, and arranges windows. Its administrator task handles keyboard input and disables Snap suggestions, Snap Layouts, and window animations.' + #13#10#13#10 +
    'With Win selected, use Ctrl+Esc to open Start. Win+Ctrl+Alt+Backspace restores the taskbar and disables shortcuts until your next sign-in.',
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
end;

// Exit code of setup.ps1, or -1 if it could not start.
function RunSetup(Args: String): Integer;
begin
  if not Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
    ExpandConstant('{app}\setup.ps1') + '" ' + Args,
    ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Result) then
    Result := -1;
end;

function Configure(Args: String): Boolean;
var
  Code: Integer;
begin
  Code := RunSetup(Args);
  Result := Code >= 0;
  if Result and (Code = 2) and CleanInstall() then begin
    MsgBox('Some Windows settings could not be restored. Check setup.log in the Aeos settings folder.', mbInformation, MB_OK);
    exit;
  end;
  Result := Result and (Code = 0);
  if not Result then
    MsgBox('Setup failed. Check setup.log in the Aeos installation folder.', mbError, MB_OK);
end;

function TaskName(Index: Integer): String;
begin
  case Index of
    0: Result := 'remaps\capsescape';
    1: Result := 'remaps\copilotkey';
    2: Result := 'pointer\focusfollowsmouse';
    3: Result := 'pointer\mouseacceleration';
    4: Result := 'pointer\stickykeysprompt';
    5: Result := 'pointer\filterkeysprompt';
    6: Result := 'windowbehavior\superdrag';
    7: Result := 'windowbehavior\aeroshake';
    8: Result := 'windowbehavior\edgearrange';
    9: Result := 'windowbehavior\alttabtabs';
    10: Result := 'panels\switcherkey';
    11: Result := 'panels\quicksettingskey';
    12: Result := 'panels\notificationskey';
    13: Result := 'panels\poweruserkey';
    14: Result := 'panels\overviewkey';
    15: Result := 'panels\classicmenu';
    16: Result := 'ai\copilotapp';
    17: Result := 'ai\recall';
    18: Result := 'ai\clicktodo';
    19: Result := 'ai\paintai';
    20: Result := 'ai\notepadai';
    21: Result := 'ai\edgecopilot';
    22: Result := 'ads\startrecommendations';
    23: Result := 'ads\settingssuggestions';
    24: Result := 'ads\setupreminders';
    25: Result := 'ads\windowstips';
    26: Result := 'ads\lockscreentips';
    27: Result := 'webcloud\websearch';
    28: Result := 'webcloud\widgets';
    29: Result := 'webcloud\widgetsapp';
    30: Result := 'webcloud\onedrivestartup';
    31: Result := 'webcloud\onedriveuninstall';
    32: Result := 'webcloud\edgeprompts';
    33: Result := 'privacy\diagnosticdata';
    34: Result := 'privacy\tailoredexperiences';
    35: Result := 'privacy\advertisingid';
    36: Result := 'privacy\feedbackprompts';
    37: Result := 'privacy\activityhistory';
    38: Result := 'themesync\windowsmode';
    39: Result := 'themesync\accentcolor';
    40: Result := 'themesync\transparency';
    41: Result := 'themesync\focusborder';
    42: Result := 'themesync\squarecorners';
    43: Result := 'themesync\themedtitlebars';
    44: Result := 'themesync\wallpapersync';
    45: Result := 'themesync\lockscreensync';
    46: Result := 'signin\skiplockscreen';
    47: Result := 'signin\background';
    48: Result := 'panels\notificationpopups';
  end;
end;

// Agent's name for each child task. User setup handles OneDrive and the two sync settings.
function ChangeName(Index: Integer): String;
begin
  case Index of
    0: Result := 'caps-escape';
    1: Result := 'copilot-key';
    2: Result := 'focus-follows-mouse';
    3: Result := 'mouse-acceleration';
    4: Result := 'sticky-keys-prompt';
    5: Result := 'filter-keys-prompt';
    6: Result := 'super-drag';
    7: Result := 'aero-shake';
    8: Result := 'edge-arrange';
    9: Result := 'alt-tab-tabs';
    10: Result := 'switcher-key';
    11: Result := 'quick-settings-key';
    12: Result := 'notifications-key';
    13: Result := 'power-user-key';
    14: Result := 'overview-key';
    15: Result := 'classic-menu';
    16: Result := 'copilot-app';
    17: Result := 'recall';
    18: Result := 'click-to-do';
    19: Result := 'paint-ai';
    20: Result := 'notepad-ai';
    21: Result := 'edge-copilot';
    22: Result := 'start-recommendations';
    23: Result := 'settings-suggestions';
    24: Result := 'setup-reminders';
    25: Result := 'windows-tips';
    26: Result := 'lock-screen-tips';
    27: Result := 'web-search';
    28: Result := 'widgets';
    29: Result := 'widgets-app';
    30: Result := 'onedrive-startup';
    31: Result := 'onedrive-uninstall';
    32: Result := 'edge-prompts';
    33: Result := 'diagnostic-data';
    34: Result := 'tailored-experiences';
    35: Result := 'advertising-id';
    36: Result := 'feedback-prompts';
    37: Result := 'activity-history';
    38: Result := 'windows-mode';
    39: Result := 'accent-color';
    40: Result := 'transparency';
    41: Result := 'focus-border';
    42: Result := 'square-corners';
    43: Result := 'themed-title-bars';
    44: Result := 'wallpaper-sync';
    45: Result := 'lock-screen-sync';
    46: Result := 'skip-lock-screen';
    47: Result := 'sign-in-background';
    48: Result := 'notification-popups';
  end;
end;

// Same text as the task descriptions in [Tasks], plus the changes Aeos makes without a task.
function ChangeLabel(Change: String): String;
var
  I: Integer;
begin
  Result := Change;
  for I := 0 to TaskCount - 1 do
    if ChangeName(I) = Change then
      case I of
        0: Result := 'Use Caps Lock as Escape';
        1: Result := 'Open launcher with Copilot key';
        2: Result := 'Enable focus follows mouse';
        3: Result := 'Disable mouse acceleration';
        4: Result := 'Disable Sticky Keys prompt';
        5: Result := 'Disable Filter Keys prompt';
        6: Result := 'Enable Mod+drag to move or resize';
        7: Result := 'Disable Aero Shake';
        8: Result := 'Disable snapping at screen edges';
        9: Result := 'Disable Edge tabs in Alt+Tab';
        10: Result := 'Use Aeos for Alt+Tab';
        11: Result := 'Win+A quick settings with Win modifier';
        12: Result := 'Win+N notifications with Win modifier';
        13: Result := 'Win+X power-user menu with Win modifier';
        14: Result := 'Win+Tab overview with Win modifier';
        15: Result := 'Full right-click menu (requires relog)';
        16: Result := 'Remove the Copilot app';
        17: Result := 'Remove Recall for all accounts (requires reboot)';
        18: Result := 'Disable Click to Do';
        19: Result := 'Disable AI in Paint for all accounts';
        20: Result := 'Disable AI in Notepad for all accounts';
        21: Result := 'Disable Edge Copilot for all accounts';
        22: Result := 'Disable Start recommendations';
        23: Result := 'Disable Settings suggestions';
        24: Result := 'Disable setup reminders';
        25: Result := 'Disable Windows tips';
        26: Result := 'Disable lock screen tips';
        27: Result := 'Disable web results in Search for all accounts';
        28: Result := 'Disable Widgets and news for all accounts';
        29: Result := 'Remove Widgets';
        30: Result := 'Disable OneDrive at sign-in';
        31: Result := 'Uninstall OneDrive';
        32: Result := 'Disable Edge prompts and background activity for all accounts';
        33: Result := 'Minimize diagnostic data for all accounts';
        34: Result := 'Disable tailored experiences';
        35: Result := 'Disable advertising ID';
        36: Result := 'Disable feedback prompts';
        37: Result := 'Disable activity history for all accounts';
        38: Result := 'Sync light and dark mode with theme';
        39: Result := 'Sync accent color with theme';
        40: Result := 'Disable transparency effects';
        41: Result := 'Use themed focus border';
        42: Result := 'Square window corners';
        43: Result := 'Use themed title bars';
        46: Result := 'Skip lock screen for all accounts';
        47: Result := 'Use the lock screen picture at sign-in';
      end;
  if Change = 'snap-assist' then Result := 'Disable Snap Assist'
  else if Change = 'snap-bar' then Result := 'Disable the Snap bar'
  else if Change = 'snap-flyout' then Result := 'Disable the Snap Layouts flyout'
  else if Change = 'animations' then Result := 'Disable window animations'
  else if Change = 'wallpaper' then Result := 'Set the wallpaper'
  else if Change = 'all-desktops-wallpaper' then Result := 'Set the wallpaper on every desktop'
  else if Change = 'lock-screen' then Result := 'Set the lock screen picture'
  else if Change = 'focus-raise' then Result := 'Raise the focused window'
  else if Change = 'focus-delay' then Result := 'Set the focus delay'
  else if Change = 'caps-ctrl' then Result := 'Use Caps Lock as Ctrl';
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

function LoadOptions(): Boolean;
var
  Output: TExecOutput;
  Code, I, J: Integer;
  Line: String;
begin
  Result := False;
  if not FileExists(ExpandConstant('{tmp}\options.ps1')) then
    ExtractTemporaryFile('options.ps1');
  if not ExecAndCaptureOutput(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
    ExpandConstant('{tmp}\options.ps1') + '"', '', SW_HIDE, ewWaitUntilTerminated, Code, Output) then exit;
  if (Code <> 0) or Output.Error then exit;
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
    end else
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

// Removals listed for confirmation. Silent installs never remove anything.
function SelectedRemovals(): String;
var
  I: Integer;
begin
  Result := '';
  for I := 0 to TaskCount - 1 do
    if not WasOn[I] and WizardIsTaskSelected(TaskName(I)) and IsRemoval(ChangeName(I)) then
      Result := Result + #13#10 + '- ' + ChangeName(I);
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
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Key, Choices: String;
begin
  if CurStep <> ssPostInstall then exit;
  if Upgrade and not CleanInstall() then begin
    if not Configure('-Mode Upgrade') then
      RaiseException('The Aeos upgrade did not finish. Run the installer again, or use the uninstaller.');
  end else begin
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
    if CleanInstall() then begin
      if not Configure('-Mode Upgrade -Clean' + Choices) then
        RaiseException('The clean installation did not finish. Run the installer again.');
    end else begin
      if not Configure('-Mode Install' + Choices) then begin
        if not Configure('-Mode Remove -Rollback') then
          RaiseException('Recovery did not finish. Use the Aeos uninstaller to retry.');
        RaiseException('Aeos setup failed. Windows changes have been reverted.');
      end;
    end;
  end;
end;

// Changes the agent reports as applied that uninstall undoes unless they are kept, one per line.
// False if the agent did not answer.
function AppliedChanges(var List: String; var Removals: Boolean): Boolean;
var
  Output: TExecOutput;
  Code, I: Integer;
  Line: String;
begin
  List := '';
  Removals := False;
  Result := ExecAndCaptureOutput(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "' +
    ExpandConstant('{app}\options.ps1') + '"', '', SW_HIDE, ewWaitUntilTerminated, Code, Output) and
    (Code = 0) and not Output.Error;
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

// What setup.ps1 and user.ps1 logged about the failure.
function SetupErrors(): String;
var
  Lines: TArrayOfString;
  I: Integer;
begin
  Result := '';
  if LoadStringsFromFile(ExpandConstant('{app}\setup.log'), Lines) then
    for I := 0 to GetArrayLength(Lines) - 1 do
      Result := Result + #13#10 + Lines[I];
  if (Pos('User setup failed', Result) > 0) and
     LoadStringsFromFile(ExpandConstant('{localappdata}\aeos\setup.log'), Lines) then begin
    Result := '';
    for I := 0 to GetArrayLength(Lines) - 1 do
      Result := Result + #13#10 + Lines[I];
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Args, List, Question: String;
  Removals: Boolean;
begin
  if CurUninstallStep <> usUninstall then exit;
  Args := '-Mode Remove';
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
    Args := Args + ' -KeepSnap -KeepAnimations -KeepWallpaper -KeepGroups ' +
      'remaps,pointer,window-behavior,panels,ai,ads,web-and-cloud,privacy,theme-sync,sign-in';
  if MsgBox('Keep your Aeos settings?', mbConfirmation, MB_YESNO) = IDNO then
    Args := Args + ' -DeleteSettings';
  if RunSetup(Args) <> 0 then
    RaiseException('Uninstall did not finish. Aeos stays installed, so you can run the uninstaller again.' + #13#10 +
      SetupErrors());
end;
