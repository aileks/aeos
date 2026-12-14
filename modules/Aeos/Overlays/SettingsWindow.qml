pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "../Settings/settings.js" as Settings
import "../Settings/formats.js" as Formats
import "../Theme/themes.js" as Themes
import "windowsTools.js" as WindowsTools

FloatingWindow {
    id: root
    name: "settings"
    title: "Central Command"
    visible: false
    implicitWidth: Tokens.overlayWidth + Tokens.popupWidth / 2
    implicitHeight: Tokens.overlayHeight + Tokens.popupWidth / 2
    minimumSize: Qt.size(Tokens.overlayWidth, Tokens.overlayHeight)
    color: Colors.surface

    property string page: "bar"
    readonly property var current: Preferences.current

    component Heading: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        topPadding: Tokens.spacing
    }
    component Choice: Segment {
        required property var value
        required property var chosen
        signal chosenClicked(var value)
        selected: value === chosen
        onClicked: chosenClicked(value)
    }

    property string section: "home"
    onSectionChanged: pageReveal.play()
    onPageChanged: if (section === "settings")
        settingsReveal.play()
    function openPage(destination: string): void {
        section = destination;
        show();
    }

    Item {
        id: frame
        anchors.centerIn: parent
        width: Math.min(root.implicitWidth, parent.width - 2 * Tokens.spacing)
        height: Math.min(parent.height - 2 * Tokens.spacing, Tokens.overlayHeight + Tokens.popupWidth)
        Row {
            id: tabs
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: Tokens.pillSpacing
            Repeater {
                model: ["Home", "Tasks", "Timer", "Calendar", "Settings"]
                delegate: Segment {
                    required property string modelData
                    width: (frame.width - 4 * tabs.spacing) / 5
                    height: Tokens.rowHeight
                    text: modelData
                    selected: root.section === modelData.toLowerCase()
                    onClicked: root.section = modelData.toLowerCase()
                }
            }
        }

        Item {
            opacity: pageReveal.progress
            transform: Reveal {
                id: pageReveal
                shown: root.visible
            }
            anchors.top: tabs.bottom
            anchors.bottom: parent.bottom
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.topMargin: Tokens.spacing
            CalendarPage {
                anchors.fill: parent
                visible: root.section === "calendar"
                onOpenTasks: root.section = "tasks"
            }
            TimerPage {
                anchors.top: parent.top
                anchors.left: parent.left
                anchors.right: parent.right
                visible: root.section === "timer"
                onOpenTasks: root.section = "tasks"
            }
            TaskPage {
                onOpenTimer: root.section = "timer"
                anchors.fill: parent
                visible: root.section === "tasks"
            }
            Loader {
                id: home
                anchors.fill: parent
                active: root.section === "home" && root.current !== null && root.visible
                sourceComponent: DashboardView {
                    onNavigate: destination => {
                        if (destination === "tasks" || destination === "calendar" || destination === "timer") {
                            root.section = destination;
                            return;
                        }
                        root.page = destination;
                        root.section = "settings";
                    }
                }
            }
            Row {
                visible: root.section === "settings"
                anchors.fill: parent
                spacing: Tokens.spacing

                Column {
                    id: sidebar
                    spacing: Tokens.pillSpacing
                    Repeater {
                        model: [
                            {
                                page: "bar",
                                label: "Bar",
                                glyph: "\ue8a1"
                            },
                            {
                                page: "look",
                                label: "Look",
                                glyph: "\ue790"
                            },
                            {
                                page: "dashboard",
                                label: "Dashboard",
                                glyph: "\ue80f"
                            },
                            {
                                page: "timer",
                                label: "Timer",
                                glyph: "\ue916"
                            },
                            {
                                page: "weather",
                                label: "Weather",
                                glyph: "\ue753"
                            },
                            {
                                page: "wallpaper",
                                label: "Wallpaper",
                                glyph: "\ue91b"
                            },
                            {
                                page: "keys",
                                label: "Keys",
                                glyph: "\ue765"
                            },
                            {
                                page: "windows",
                                label: "Windows",
                                glyph: "\ue7f8"
                            }
                        ]
                        delegate: Segment {
                            required property var modelData
                            width: Tokens.popupWidth / 3
                            height: Tokens.rowHeight - Tokens.pillSpacing
                            alignment: Qt.AlignLeft
                            glyph: modelData.glyph
                            text: modelData.label
                            selected: root.page === modelData.page
                            onClicked: root.page = modelData.page
                        }
                    }
                    Item {
                        width: 1
                        height: Tokens.spacing
                    }
                    Segment {
                        width: Tokens.popupWidth / 3
                        height: Tokens.rowHeight
                        alignment: Qt.AlignLeft
                        text: "Reset all"
                        hint: "Delete your settings and use the defaults"
                        onClicked: Preferences.reset()
                    }
                }

                Flickable {
                    id: settingsScroll
                    opacity: settingsReveal.progress
                    transform: Reveal {
                        id: settingsReveal
                        shown: root.visible && root.section === "settings"
                    }
                    width: parent.width - sidebar.width - parent.spacing
                    height: parent.height
                    contentHeight: content.height
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    ScrollBar.vertical: ScrollBar {}

                    Column {
                        id: content
                        width: parent.width - Tokens.spacing
                        spacing: Tokens.pillSpacing
                        Caption {
                            width: parent.width
                            visible: Preferences.error !== ""
                            text: "Can't save settings. " + Preferences.error
                            color: Colors.error
                            wrapMode: Text.Wrap
                        }
                        Loader {
                            width: parent.width
                            active: root.current !== null && root.section === "settings"
                            onLoaded: settingsScroll.contentY = 0
                            sourceComponent: ({
                                    wallpaper: wallpaperPage,
                                    weather: weatherPage,
                                    timer: timerPage,
                                    dashboard: dashboardPage,
                                    bar: barPage,
                                    look: lookPage,
                                    keys: keysPage,
                                    windows: windowsPage
                                })[root.page]
                        }
                    }
                }
            }
        }
    }
    Component {
        id: wallpaperPage
        WallpaperPage {}
    }
    Component {
        id: weatherPage
        WeatherSettings {}
    }
    Component {
        id: timerPage
        Column {
            spacing: Tokens.spacing
            Caption {
                text: "Changes apply to the next period."
                color: Colors.textMuted
            }
            Repeater {
                model: [
                    {
                        key: "focus",
                        label: "Focus (minutes)"
                    },
                    {
                        key: "shortBreak",
                        label: "Short break (minutes)"
                    },
                    {
                        key: "longBreak",
                        label: "Long break (minutes)"
                    },
                    {
                        key: "sessions",
                        label: "Sessions before long break"
                    }
                ]
                delegate: Row {
                    id: duration
                    required property var modelData
                    Caption {
                        width: Tokens.popupWidth * 2 / 3
                        height: Tokens.pillHeight
                        text: duration.modelData.label
                    }
                    EntryField {
                        width: Tokens.popupWidth / 3
                        text: String(root.current.timer[duration.modelData.key])
                        validator: IntValidator {
                            bottom: 1
                            top: 1440
                        }
                        onEditingFinished: {
                            const next = {};
                            next[duration.modelData.key] = Number(text);
                            if (acceptableInput && Number(text) !== root.current.timer[duration.modelData.key])
                                Preferences.change("timer", next);
                        }
                    }
                }
            }
        }
    }
    Component {
        id: dashboardPage
        DashboardSettings {}
    }
    Component {
        id: barPage
        Column {
            id: bar
            spacing: Tokens.pillSpacing
            readonly property var layout: root.current.bar
            readonly property var ids: {
                const placed = Settings.sections.reduce((all, section) => all.concat(layout[section]), []).filter(id => Object.prototype.hasOwnProperty.call(Settings.widgetNames, id));
                return placed.concat(Object.keys(Settings.widgetNames).filter(id => !placed.includes(id)));
            }
            Heading {
                text: "Widgets"
            }
            Repeater {
                model: bar.ids
                delegate: Row {
                    id: widgetRow
                    required property string modelData
                    readonly property string section: Settings.sectionOf(bar.layout, modelData)
                    readonly property bool shown: section !== "" && !bar.layout.disabled.includes(modelData)
                    spacing: Tokens.pillSpacing
                    height: Tokens.rowHeight
                    Caption {
                        width: Tokens.popupWidth / 3
                        height: parent.height
                        text: Settings.widgetNames[widgetRow.modelData]
                        color: widgetRow.shown ? Colors.text : Colors.textMuted
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        width: Tokens.popupWidth / 6
                        text: widgetRow.shown ? "On" : "Off"
                        selected: widgetRow.shown
                        onClicked: Preferences.change("bar", Settings.setWidgetEnabled(bar.layout, widgetRow.modelData, !widgetRow.shown))
                    }
                    Repeater {
                        model: Settings.sections
                        delegate: Choice {
                            required property string modelData
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.charAt(0).toUpperCase() + modelData.slice(1)
                            value: modelData
                            chosen: widgetRow.section
                            onChosenClicked: section => Preferences.change("bar", Settings.placeWidget(bar.layout, widgetRow.modelData, section))
                        }
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        glyph: ""
                        hint: "Move up"
                        enabled: Settings.shiftWidget(bar.layout, widgetRow.modelData, -1) !== null
                        onClicked: Preferences.change("bar", Settings.shiftWidget(bar.layout, widgetRow.modelData, -1))
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        glyph: ""
                        hint: "Move down"
                        enabled: Settings.shiftWidget(bar.layout, widgetRow.modelData, 1) !== null
                        onClicked: Preferences.change("bar", Settings.shiftWidget(bar.layout, widgetRow.modelData, 1))
                    }
                }
            }
            Heading {
                text: "Monitors"
            }
            Flow {
                width: parent.width
                spacing: Tokens.pillSpacing
                Repeater {
                    model: ["all", "primary"].concat(ScreenList.screens.map(screen => screen.name))
                    delegate: Segment {
                        required property string modelData
                        text: modelData === "all" ? "All" : modelData === "primary" ? "Primary" : modelData
                        selected: bar.layout.screens.includes(modelData)
                        onClicked: Preferences.change("bar", {
                            screens: Settings.toggleScreen(bar.layout.screens, modelData)
                        })
                    }
                }
            }
        }
    }

    Component {
        id: lookPage
        Column {
            id: look
            spacing: Tokens.pillSpacing
            readonly property var settings: root.current.look
            readonly property var custom: settings.customThemes
            readonly property bool isCustom: Object.prototype.hasOwnProperty.call(custom, settings.theme)
            readonly property string base: isCustom ? custom[settings.theme].base : settings.theme
            readonly property real formatWidth: (width - 2 * Tokens.pillSpacing) / 3
            // Edited colors of a built-in theme, kept until saved as a custom theme.
            property var draft: ({})
            onBaseChanged: draft = {}

            function setColor(role: string, value: string): void {
                if (!isCustom) {
                    const next = Object.assign({}, draft);
                    next[role] = value;
                    draft = next;
                    return;
                }
                const colors = Object.assign({}, custom[settings.theme].colors);
                colors[role] = value;
                const themes = Object.assign({}, custom);
                themes[settings.theme] = {
                    base: base,
                    colors: colors
                };
                Preferences.change("look", {
                    customThemes: themes
                });
            }

            Row {
                spacing: Tokens.spacing
                Heading {
                    text: "Date format"
                }
                Choice {
                    anchors.bottom: parent.bottom
                    value: "auto"
                    text: "System  " + Formats.date(new Date(2026, 11, 31), Qt.locale(), value, Locale.ShortFormat)
                    chosen: look.settings.dateFormat
                    onChosenClicked: format => Preferences.change("look", {
                            dateFormat: format
                        })
                }
            }
            Flow {
                width: parent.width
                spacing: Tokens.pillSpacing
                Repeater {
                    model: Settings.dateFormats.filter(format => format !== "auto")
                    delegate: Choice {
                        required property string modelData
                        width: look.formatWidth
                        value: modelData
                        text: Formats.date(new Date(2026, 11, 31), Qt.locale(), modelData, Locale.ShortFormat)
                        chosen: look.settings.dateFormat
                        onChosenClicked: format => Preferences.change("look", {
                                dateFormat: format
                            })
                    }
                }
            }
            Heading {
                text: "Time format"
            }
            Flow {
                width: parent.width
                spacing: Tokens.pillSpacing
                Repeater {
                    model: Settings.timeFormats
                    delegate: Choice {
                        required property string modelData
                        width: look.formatWidth
                        value: modelData
                        text: (modelData === "auto" ? "System" : modelData === "HH:mm" ? "24-hour" : "12-hour") + "  " + Formats.wallTime("14:30", Qt.locale(), Formats.timePattern(Qt.locale(), modelData))
                        chosen: look.settings.timeFormat
                        onChosenClicked: format => Preferences.change("look", {
                                timeFormat: format
                            })
                    }
                }
            }
            Heading {
                text: "Motion"
            }
            Row {
                spacing: Tokens.pillSpacing
                Repeater {
                    model: [true, false]
                    delegate: Choice {
                        required property bool modelData
                        width: (look.width - Tokens.pillSpacing) / 2
                        text: modelData ? "On" : "Off"
                        value: modelData
                        chosen: look.settings.motion
                        onChosenClicked: motion => Preferences.change("look", {
                                motion: motion
                            })
                    }
                }
            }
            Heading {
                text: "Theme"
            }
            Flow {
                width: parent.width
                spacing: Tokens.pillSpacing
                Repeater {
                    model: Object.keys(Themes.themes).concat(Object.keys(look.custom))
                    delegate: Choice {
                        required property string modelData
                        text: Object.prototype.hasOwnProperty.call(Themes.themes, modelData) ? Themes.themes[modelData].name : modelData
                        value: modelData
                        chosen: look.settings.theme
                        onChosenClicked: id => Preferences.change("look", {
                                theme: id
                            })
                    }
                }
            }
            Heading {
                text: look.isCustom ? look.settings.theme + " (based on " + Themes.themes[look.base].name + ")" : "Save as a custom theme to keep your edits."
                width: parent.width
                wrapMode: Text.Wrap
            }
            Grid {
                columns: look.width >= 2 * (Tokens.popupWidth * 2 / 3 + Tokens.pillHeight + Tokens.spacing * 2) ? 2 : 1
                columnSpacing: Tokens.spacing
                rowSpacing: Tokens.pillSpacing
                Repeater {
                    model: Themes.roles
                    delegate: Row {
                        id: colorRow
                        required property string modelData
                        readonly property string value: look.draft[modelData] ?? Colors.active[modelData]
                        spacing: Tokens.pillSpacing
                        Caption {
                            width: Tokens.popupWidth / 3
                            height: Tokens.pillHeight
                            text: colorRow.modelData.replace(/[A-Z]/g, letter => " " + letter.toLowerCase()).replace(/^./, letter => letter.toUpperCase())
                        }
                        Rectangle {
                            width: Tokens.pillHeight
                            height: Tokens.pillHeight
                            radius: Tokens.radius / 2
                            color: colorRow.value
                            border.color: Colors.border
                        }
                        EntryField {
                            width: Tokens.popupWidth / 3
                            text: colorRow.value
                            validator: RegularExpressionValidator {
                                regularExpression: /#[0-9a-fA-F]{6}/
                            }
                            onEditingFinished: if (acceptableInput && text.toLowerCase() !== colorRow.value.toLowerCase())
                                look.setColor(colorRow.modelData, text.toLowerCase())
                        }
                    }
                }
            }
            Row {
                spacing: Tokens.pillSpacing
                visible: !look.isCustom
                EntryField {
                    id: themeName
                    width: Tokens.popupWidth / 2
                    placeholderText: "Custom theme name"
                }
                Segment {
                    readonly property string name: themeName.text.trim()
                    text: "Save as custom theme"
                    enabled: name !== "" && !Object.prototype.hasOwnProperty.call(Themes.themes, name) && Object.keys(look.draft).length > 0
                    onClicked: {
                        const themes = Object.assign({}, look.custom);
                        themes[name] = {
                            base: look.base,
                            colors: look.draft
                        };
                        Preferences.change("look", {
                            customThemes: themes,
                            theme: name
                        });
                        themeName.clear();
                    }
                }
                Segment {
                    text: "Discard edits"
                    enabled: Object.keys(look.draft).length > 0
                    onClicked: look.draft = {}
                }
            }
            Row {
                spacing: Tokens.pillSpacing
                visible: look.isCustom
                Segment {
                    text: "Reset to " + Themes.themes[look.base].name
                    hint: "Remove this theme's color changes"
                    onClicked: {
                        const themes = Object.assign({}, look.custom);
                        themes[look.settings.theme] = {
                            base: look.base,
                            colors: {}
                        };
                        Preferences.change("look", {
                            customThemes: themes
                        });
                    }
                }
                Segment {
                    text: "Delete theme"
                    onClicked: {
                        const themes = Object.assign({}, look.custom);
                        delete themes[look.settings.theme];
                        Preferences.change("look", {
                            customThemes: themes,
                            theme: look.base
                        });
                    }
                }
            }
            Heading {
                text: "Font: " + look.settings.font
            }
            EntryField {
                id: fontFilter
                width: Tokens.popupWidth
                placeholderText: "Filter installed fonts"
            }
            ListView {
                id: fonts
                width: Tokens.popupWidth
                height: Tokens.rowHeight * 5
                clip: true
                model: Qt.fontFamilies().filter(family => family.toLowerCase().includes(fontFilter.text.trim().toLowerCase()))
                ScrollBar.vertical: ScrollBar {}
                delegate: Segment {
                    required property string modelData
                    width: fonts.width
                    alignment: Qt.AlignLeft
                    text: modelData
                    selected: modelData === look.settings.font
                    onClicked: Preferences.change("look", {
                        font: modelData
                    })
                }
            }
        }
    }

    Component {
        id: keysPage
        Column {
            spacing: Tokens.pillSpacing
            readonly property string modifier: root.current.keys.modifier
            onModifierChanged: if (Preferences.installed)
                keyList.check("reload")
            HotkeyStatus {
                id: keyList
                Component.onCompleted: check()
            }
            Timer {
                interval: 15000
                running: root.visible && root.section === "settings" && Preferences.installed
                repeat: true
                onTriggered: keyList.check()
            }
            Row {
                spacing: Tokens.spacing
                height: Tokens.rowHeight
                Caption {
                    height: parent.height
                    text: "Agent"
                }
                Caption {
                    height: parent.height
                    text: "● " + keyList.status
                    color: !keyList.checked ? Colors.textMuted : keyList.reachable ? Colors.success : Colors.error
                }
                Segment {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "Restart hotkeys"
                    enabled: Preferences.installed && keyList.canRestart && !keyList.running
                    onClicked: keyList.check("restart")
                }
            }
            Caption {
                visible: text !== ""
                text: keyList.detail
                color: Colors.warning
                width: parent.width
                wrapMode: Text.Wrap
            }
            Heading {
                text: "Modifier"
            }
            Row {
                spacing: Tokens.pillSpacing
                Repeater {
                    model: [
                        {
                            value: "win",
                            label: "Win"
                        },
                        {
                            value: "alt",
                            label: "Alt"
                        },
                        {
                            value: "ctrl + alt",
                            label: "Ctrl+Alt"
                        }
                    ]
                    delegate: Choice {
                        required property var modelData
                        text: modelData.label
                        value: modelData.value
                        chosen: root.current.keys.modifier
                        onChosenClicked: modifier => Preferences.change("keys", {
                                modifier: modifier
                            })
                    }
                }
            }
            Heading {
                text: "Bindings"
            }
            Caption {
                text: "Win+Ctrl+Alt+Backspace disables hotkeys until your next sign-in."
                color: Colors.textMuted
                width: parent.width
                wrapMode: Text.Wrap
            }
            Repeater {
                model: keyList.bindings
                delegate: Row {
                    id: bindingRow
                    required property var modelData
                    spacing: Tokens.spacing
                    Caption {
                        width: Tokens.popupWidth / 2
                        text: bindingRow.modelData.keys
                    }
                    Caption {
                        text: bindingRow.modelData.action
                        color: Colors.textMuted
                    }
                }
            }
        }
    }

    Component {
        id: windowsPage
        Column {
            id: windows
            spacing: Tokens.pillSpacing
            // Each label names what Aeos does, so "On" always means Aeos's change is in place.
            readonly property var labels: ({
                    "snap-flyout": "No Snap Layouts flyout",
                    "snap-bar": "No Snap bar",
                    "snap-assist": "No Snap Assist",
                    "animations": "No window animations",
                    "shortcuts": "No Explorer Win shortcuts",
                    "focus-follows-mouse": "Focus follows the mouse",
                    "mouse-acceleration": "No mouse acceleration",
                    "sticky-keys-prompt": "No Sticky Keys prompt",
                    "filter-keys-prompt": "No Filter Keys prompt",
                    "aero-shake": "No Aero Shake",
                    "edge-arrange": "No arranging at screen edges",
                    "alt-tab-tabs": "Alt+Tab without Edge tabs",
                    "super-drag": "Mod+drag moves and resizes windows",
                    "quick-settings-key": "Win+A opens quick settings",
                    "notifications-key": "Win+N opens notifications",
                    "power-user-key": "Win+X opens the power-user menu",
                    "switcher-key": "Alt+Tab opens the Aeos window switcher",
                    "overview-key": "Win+Tab opens the Aeos workspace overview",
                    "classic-menu": "Full right-click menu (after you sign in again)",
                    "caps-escape": "Caps Lock",
                    "copilot-key": "Copilot key opens the launcher",
                    "copilot-app": "Remove the Copilot app",
                    "recall": "Turn off and remove Recall (after a restart)",
                    "click-to-do": "No Click to Do",
                    "paint-ai": "No AI in Paint",
                    "notepad-ai": "No AI in Notepad",
                    "edge-copilot": "No Copilot in Edge",
                    "start-recommendations": "No Start recommendations",
                    "settings-suggestions": "No suggestions in Settings",
                    "setup-reminders": "No \"finish setting up\" reminders",
                    "windows-tips": "No Windows tips",
                    "lock-screen-tips": "No tips on the lock screen",
                    "web-search": "No web results in Search",
                    "widgets": "No Widgets or news feed",
                    "widgets-app": "Remove Widgets",
                    "onedrive-startup": "OneDrive doesn't start at sign-in",
                    "edge-prompts": "No Edge prompts or background running",
                    "diagnostic-data": "Diagnostic data off",
                    "tailored-experiences": "No tailored experiences",
                    "advertising-id": "No advertising ID",
                    "feedback-prompts": "No feedback prompts",
                    "activity-history": "No activity history",
                    "windows-mode": "Windows' dark or light mode follows the theme",
                    "accent-color": "Windows' accent color follows the theme",
                    "transparency": "No transparency effects",
                    "focus-border": "Focus border in the theme's colors",
                    "square-corners": "Square window corners",
                    "themed-title-bars": "Match title bars to the theme",
                    "skip-lock-screen": "Skip the lock screen",
                    "sign-in-background": "Show lock screen picture at sign-in",
                    "automatic-sign-in": "Sign in automatically"
                })
            // A null group holds the changes every installation makes.
            readonly property var groups: [
                {
                    group: null,
                    title: ""
                },
                {
                    group: "sign-in",
                    title: "Sign-In"
                },
                {
                    group: "remaps",
                    title: "Keyboard Remaps"
                },
                {
                    group: "pointer",
                    title: "Mouse and Pointer"
                },
                {
                    group: "window-behavior",
                    title: "Window Behavior"
                },
                {
                    group: "panels",
                    title: "Aeos Panels"
                },
                {
                    group: "ai",
                    title: "AI"
                },
                {
                    group: "ads",
                    title: "Ads and Suggestions"
                },
                {
                    group: "web-and-cloud",
                    title: "Web and Cloud"
                },
                {
                    group: "privacy",
                    title: "Privacy"
                },
                {
                    group: "theme-sync",
                    title: "Theme Sync"
                }
            ]
            property var changes: []
            // Windows turns diagnostic data fully off only on Enterprise and Education.
            property bool diagnosticDataOff: true
            // A request that removes something, waiting for the user to confirm it.
            property var confirming: null
            // A removed app the agent couldn't register again, so the Store has to bring it back.
            property string storeChange: ""
            // Aeos takes Windows' own Win keys only with Win as the keys modifier.
            readonly property bool winModifier: Preferences.current?.keys.modifier === "win"
            property string failure: ""
            // Caps Lock is two exclusive changes in the agent, shown here as one choice.
            readonly property string capsChoice: changes.some(c => c.change === "caps-ctrl" && c.applied) ? "ctrl" : changes.some(c => c.change === "caps-escape" && c.applied) ? "escape" : "off"

            function setCaps(choice: string): void {
                if (choice === "off")
                    run(["revert", capsChoice === "ctrl" ? "caps-ctrl" : "caps-escape"]);
                else
                    run(["apply", choice === "ctrl" ? "caps-ctrl" : "caps-escape"]);
            }

            function label(change: var): string {
                const name = change.change === "diagnostic-data" && !diagnosticDataOff ? "Diagnostic data at Required only" : labels[change.change] ?? change.change;
                return change.allAccounts && change.change !== "automatic-sign-in" ? name + " (all accounts)" : name;
            }

            // Removals run only after the user confirms them here.
            function confirmFirst(args: var, removals: var): void {
                if (removals.length === 0) {
                    run(args);
                    return;
                }
                confirming = {
                    args: args.concat(["--confirm-removal"]),
                    names: removals.map(change => labels[change.change] ?? change.change)
                };
            }

            function run(args: var): void {
                if (agent.running)
                    return;
                failure = "";
                storeChange = args[0] === "revert" && WindowsTools.storePages[args[1]] ? args[1] : "";
                agent.command = [Preferences.aeosctl].concat(args, ["--json"]);
                agent.running = true;
            }
            Component.onCompleted: run(["status"])

            S.Process {
                id: agent
                property var answer: null
                stdout: S.SplitParser {
                    onRead: line => {
                        try {
                            agent.answer = JSON.parse(line);
                        } catch (e) {
                            agent.answer = null;
                        }
                    }
                }
                onExited: {
                    const result = answer;
                    answer = null;
                    if (!result?.ok) {
                        windows.failure = result?.error ?? "Agent unavailable";
                        settingsScroll.contentY = 0;
                        return;
                    }
                    windows.storeChange = "";
                    if (result.changes) {
                        windows.changes = result.changes;
                        windows.diagnosticDataOff = result.diagnosticDataOff;
                    } else {
                        // A Theme Sync change just turned on takes the theme's colors.
                        ThemeSync.send();
                        windows.run(["status"]);
                    }
                }
            }

            Heading {
                text: "Changes to Windows"
            }
            Caption {
                visible: !Preferences.installed
                width: parent.width
                text: "Windows settings are read-only in development."
                color: Colors.textMuted
                wrapMode: Text.Wrap
            }
            Caption {
                visible: windows.failure !== ""
                width: parent.width
                text: windows.failure
                color: Colors.error
                wrapMode: Text.Wrap
            }
            Segment {
                visible: windows.storeChange !== "" && windows.failure !== ""
                text: "Get it from the Microsoft Store"
                onClicked: S.Shell.open(WindowsTools.storePages[windows.storeChange])
            }
            Rectangle {
                visible: windows.confirming !== null
                width: parent.width
                height: confirmColumn.implicitHeight + 2 * Tokens.padding
                radius: Tokens.radius
                color: Colors.surface
                border.color: Colors.error
                onVisibleChanged: if (visible)
                    cancelRemoval.forceActiveFocus()
                Column {
                    id: confirmColumn
                    x: Tokens.padding
                    y: Tokens.padding
                    width: parent.width - 2 * Tokens.padding
                    spacing: Tokens.pillSpacing
                    Caption {
                        width: parent.width
                        wrapMode: Text.Wrap
                        font.bold: true
                        text: "Remove: " + (windows.confirming?.names.join(", ") ?? "")
                    }
                    Caption {
                        width: parent.width
                        wrapMode: Text.Wrap
                        color: Colors.textMuted
                        text: "Removal permanently deletes app settings and any selected Recall snapshots. You may need the Microsoft Store to reinstall apps."
                    }
                    Row {
                        spacing: Tokens.pillSpacing
                        Segment {
                            id: cancelRemoval
                            text: "Cancel"
                            onClicked: windows.confirming = null
                        }
                        Segment {
                            text: "Remove"
                            onClicked: {
                                const args = windows.confirming.args;
                                windows.confirming = null;
                                windows.run(args);
                            }
                        }
                    }
                }
            }
            Repeater {
                model: windows.groups
                delegate: Column {
                    id: section
                    required property var modelData
                    readonly property var members: windows.changes.filter(change => change.group === section.modelData.group && change.change !== "caps-ctrl" && (!change.windowsKey || windows.winModifier))
                    readonly property var offered: members.filter(change => !change.unavailable)
                    readonly property bool allOn: offered.every(change => change.change === "caps-escape" ? windows.capsChoice !== "off" : change.applied)
                    visible: members.length > 0
                    spacing: Tokens.pillSpacing

                    Row {
                        visible: section.modelData.group !== null
                        spacing: Tokens.pillSpacing
                        height: Tokens.rowHeight
                        Caption {
                            width: Tokens.popupWidth
                            height: parent.height
                            text: section.modelData.title
                            font.bold: true
                        }
                        Segment {
                            anchors.verticalCenter: parent.verticalCenter
                            visible: section.modelData.group !== "sign-in"
                            text: section.allOn ? "Turn all off" : "Turn all on"
                            enabled: Preferences.installed && !agent.running
                            onClicked: section.allOn ? windows.run(["revert", "--group", section.modelData.group]) : windows.confirmFirst(["apply", "--group", section.modelData.group], section.offered.filter(change => change.confirm && !change.applied))
                        }
                    }
                    Caption {
                        visible: section.modelData.group === "sign-in"
                        width: windows.width
                        wrapMode: Text.Wrap
                        color: Colors.textMuted
                        text: "To match the theme, enable wallpaper and lock screen sync in Settings > Wallpaper."
                    }
                    Repeater {
                        model: section.members
                        delegate: Row {
                            id: changeRow
                            required property var modelData
                            // Windows can already match Aeos's value without a recorded change. Aeos
                            // only reverts what it recorded, so that row has nothing to turn off.
                            readonly property bool fromWindows: modelData.applied && !modelData.recorded
                            readonly property bool isCaps: modelData.change === "caps-escape"
                            spacing: Tokens.pillSpacing
                            height: Math.max(Tokens.rowHeight, changeLabel.implicitHeight, changeState.implicitHeight)
                            Caption {
                                id: changeLabel
                                width: Tokens.popupWidth * 2 / 3
                                height: parent.height
                                text: windows.label(changeRow.modelData)
                                wrapMode: Text.Wrap
                            }
                            Row {
                                visible: changeRow.isCaps
                                spacing: Tokens.pillSpacing
                                anchors.verticalCenter: parent.verticalCenter
                                Repeater {
                                    model: [
                                        {
                                            value: "off",
                                            label: "Off"
                                        },
                                        {
                                            value: "escape",
                                            label: "Escape"
                                        },
                                        {
                                            value: "ctrl",
                                            label: "Ctrl"
                                        }
                                    ]
                                    delegate: Choice {
                                        required property var modelData
                                        value: modelData.value
                                        chosen: windows.capsChoice
                                        text: modelData.label
                                        enabled: Preferences.installed && !agent.running
                                        onChosenClicked: choice => windows.setCaps(choice)
                                    }
                                }
                            }
                            Caption {
                                id: changeState
                                visible: !changeRow.isCaps
                                width: Tokens.popupWidth / 3
                                height: parent.height
                                text: changeRow.modelData.unavailable ?? (changeRow.fromWindows ? "Set in Windows" : changeRow.modelData.applied ? "On" : changeRow.modelData.recorded ? "Changed" : "Off")
                                color: Colors.textMuted
                                wrapMode: Text.Wrap
                            }
                            Segment {
                                anchors.verticalCenter: parent.verticalCenter
                                visible: !changeRow.fromWindows && !changeRow.isCaps && !changeRow.modelData.unavailable
                                text: changeRow.modelData.recorded ? (changeRow.modelData.applied ? "Turn off" : "Restore") : changeRow.modelData.change === "automatic-sign-in" ? "Set up" : "Turn on"
                                enabled: Preferences.installed && !agent.running
                                onClicked: {
                                    const change = changeRow.modelData;
                                    if (change.recorded)
                                        windows.run(["revert", change.change]);
                                    else if (change.change === "automatic-sign-in")
                                        windows.run(["configure-sign-in"]);
                                    else
                                        windows.confirmFirst(["apply", change.change], change.confirm ? [change] : []);
                                }
                            }
                        }
                    }
                    Caption {
                        visible: section.modelData.group === "sign-in"
                        width: windows.width
                        wrapMode: Text.Wrap
                        color: Colors.warning
                        text: "Automatic sign-in gives anyone with this PC access to your account. Administrators can recover the saved password."
                    }
                    Segment {
                        visible: section.modelData.group === "sign-in" && section.members.some(change => change.change === "sign-in-background" && change.unavailable)
                        text: "Open Windows lock screen settings"
                        onClicked: S.Shell.open("ms-settings:lockscreen")
                    }
                    Caption {
                        visible: section.modelData.group === "theme-sync"
                        width: windows.width
                        wrapMode: Text.Wrap
                        color: ThemeSync.message ? Colors.warning : Colors.textMuted
                        text: ThemeSync.message || "Wallpaper and lock screen sync are in Settings > Wallpaper."
                    }
                }
            }
            Segment {
                text: "Revert all"
                hint: "Restore every Windows setting Aeos changed"
                enabled: Preferences.installed && !agent.running
                onClicked: windows.run(["revert-all"])
            }
            Heading {
                text: "Windows Settings"
            }
            Flow {
                width: parent.width
                spacing: Tokens.pillSpacing
                Repeater {
                    model: WindowsTools.settingsPages
                    delegate: Segment {
                        required property var modelData
                        text: modelData.label
                        onClicked: S.Shell.open(modelData.target)
                    }
                }
            }
            Caption {
                width: parent.width
                wrapMode: Text.Wrap
                color: Colors.textMuted
                text: "Manage AI in Photos and Snipping Tool settings. Uninstall OneDrive from Installed apps."
            }
            Flow {
                width: parent.width
                spacing: Tokens.pillSpacing
                Repeater {
                    model: WindowsTools.appsWithoutAiPolicy.concat([
                        {
                            label: "Installed apps",
                            target: "ms-settings:appsfeatures"
                        }
                    ])
                    delegate: Segment {
                        required property var modelData
                        text: modelData.label
                        onClicked: S.Shell.open(modelData.target)
                    }
                }
            }
        }
    }
}
