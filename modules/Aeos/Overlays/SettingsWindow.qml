pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku
import Aeos.Theme
import Aeos.Settings
import Aeos.Services
import Aeos.Ui
import "../Settings/settings.js" as Settings
import "../Settings/formats.js" as Formats
import "../Theme/themes.js" as Themes

FloatingWindow {
    id: root
    name: "settings"
    title: Preferences.installed ? "Central Command" : "Central Command - Trial data clears on exit"
    visible: false
    /** The font's scale when the window opened. waku resizes an open window whenever its implicit size changes. */
    property real openScale: 1
    readonly property var shownScreen: screen ?? ScreenList.screens.find(entry => entry.primary)
    implicitWidth: Math.min(Math.round((Tokens.overlayWidth + Tokens.popupWidth / 2) * openScale), (shownScreen?.width ?? Infinity) - 4 * Tokens.spacing)
    implicitHeight: Math.min(Math.round((Tokens.overlayHeight + Tokens.popupWidth / 2) * openScale), (shownScreen?.height ?? Infinity) - 4 * Tokens.spacing - Tokens.barHeight)
    minimumSize: Qt.size(Math.min(implicitWidth, Tokens.overlayWidth * openScale), Math.min(implicitHeight, Tokens.overlayHeight * openScale))
    color: Colors.surface
    onVisibleChanged: if (visible)
        openScale = Tokens.fontScale
    // waku reopens the window at its implicit size, but leaves the contents at the size they had when it closed.
    onWidthChanged: if (contentItem)
        contentItem.width = width
    onHeightChanged: if (contentItem)
        contentItem.height = height

    property string page: "bar"
    readonly property var current: Preferences.current

    component Choice: Segment {
        required property var value
        required property var chosen
        signal chosenClicked(var value)
        selected: value === chosen
        onClicked: chosenClicked(value)
    }

    // Closing the native window leaves `visible` true, blocking the next show().
    onBackingWindowVisibleChanged: if (!backingWindowVisible && visible)
        hide()

    property string section: "home"

    required property HotkeyStatus hotkeys
    WindowsStatus {
        id: windowsStatus
        onSettingsChanged: root.hotkeys.check()
        Component.onCompleted: if (Preferences.installed)
            run(["config"])
    }
    readonly property bool settingsVisible: visible && section === "settings"
    onSettingsVisibleChanged: if (settingsVisible) {
        hotkeys.check();
        windowsStatus.run(["config"]);
    }

    function openPage(destination: string): void {
        section = destination;
        show();
    }

    Item {
        id: frame
        anchors.centerIn: parent
        width: parent.width - 2 * Tokens.spacing
        height: Math.min(parent.height - 2 * Tokens.spacing, Tokens.overlayHeight + Tokens.popupWidth)
        Row {
            id: tabs
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: Tokens.pillSpacing
            Repeater {
                model: ["Home", "Tasks", "Timer", "Calendar", "Settings"]
                delegate: Segment {
                    required property string modelData
                    flat: true
                    width: (frame.width - 4 * tabs.spacing) / 5
                    height: Tokens.rowHeight
                    font.pixelSize: Tokens.titleFontPixelSize
                    font.bold: true
                    text: modelData
                    selected: root.section === modelData.toLowerCase()
                    onClicked: root.section = modelData.toLowerCase()
                }
            }
        }

        Item {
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

                Flickable {
                    id: sidebar
                    width: Tokens.popupWidth / 3 * Tokens.fontScale
                    height: parent.height
                    contentHeight: sidebarEntries.implicitHeight
                    clip: true
                    boundsBehavior: Flickable.StopAtBounds
                    ScrollBar.vertical: ScrollBar {}
                    Column {
                        id: sidebarEntries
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
                                    page: "tiling",
                                    label: "Tiling",
                                    glyph: "\ue80a"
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
                                },
                                {
                                    page: "updates",
                                    label: "Updates",
                                    glyph: "\ue895"
                                },
                                {
                                    page: "logs",
                                    label: "Logs",
                                    glyph: "\ue9f9"
                                },
                                {
                                    page: "about",
                                    label: "About",
                                    glyph: "\ue946"
                                }
                            ]
                            delegate: Segment {
                                required property var modelData
                                flat: true
                                width: sidebar.width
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
                            width: sidebar.width
                            height: Tokens.rowHeight
                            alignment: Qt.AlignLeft
                            text: "Reset all"
                            hint: Preferences.installed ? "Delete your settings and use the defaults" : "Reset trial settings to defaults"
                            onClicked: resetConfirmation.open()
                            ConfirmationPopup {
                                id: resetConfirmation
                                message: "This will undo all of your changes to Aeos. Are you sure?"
                                detail: "Every setting goes back to its default. Your custom themes, shortcuts, apps and commands, and window rules are deleted for good. Tasks, notes, and timer data stay."
                                action: "Reset all"
                                onConfirmed: Preferences.reset()
                            }
                        }
                        Caption {
                            width: sidebar.width
                            wrapMode: Text.Wrap
                            color: Colors.textMuted
                            font.pixelSize: Tokens.smallFontPixelSize
                            text: "Aeos " + AeosVersion.text
                        }
                    }
                }
                Flickable {
                    id: settingsScroll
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
                        Notice {
                            objectName: "topNotice"
                            text: Preferences.error && !Preferences.saveError ? "Can't save settings. " + Preferences.error : Settings.pageFor(Preferences.unsaved) === root.page ? "" : Preferences.saveError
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
                                    tiling: tilingPage,
                                    keys: keysPage,
                                    windows: windowsPage,
                                    updates: updatesPage,
                                    logs: logsPage,
                                    about: aboutPage
                                })[root.page]
                        }
                    }
                }
            }
        }
    }
    Component {
        id: aboutPage
        AboutPage {}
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
            Repeater {
                model: [
                    {
                        key: "focus",
                        label: "Focus duration in minutes"
                    },
                    {
                        key: "shortBreak",
                        label: "Short break in minutes"
                    },
                    {
                        key: "longBreak",
                        label: "Long break in minutes"
                    },
                    {
                        key: "sessions",
                        label: "Sessions before long break"
                    }
                ]
                delegate: IntegerSetting {
                    required property var modelData
                    label: modelData.label
                    value: root.current.timer[modelData.key]
                    minimum: 1
                    maximum: 1440
                    onEdited: number => Preferences.change("timer", {
                            [modelData.key]: number
                        })
                }
            }
            SaveNotice {
                settings: ["timer.focus", "timer.shortBreak", "timer.longBreak", "timer.sessions"]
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
            readonly property var groups: Settings.widgetGroups(layout)
            SectionTitle {
                text: "Widgets"
            }
            Repeater {
                model: Settings.sections.concat("hidden")
                delegate: ReorderGroup {
                    required property string modelData
                    width: Tokens.popupWidth
                    title: modelData.charAt(0).toUpperCase() + modelData.slice(1)
                    ids: bar.groups[modelData]
                    names: Settings.widgetNames
                    dragKey: "aeos-widget"
                    muted: modelData === "hidden"
                    onMoved: (id, beforeId) => Preferences.change("bar", Settings.moveWidget(bar.layout, id, modelData, beforeId))
                }
            }
            SaveNotice {
                settings: ["bar.start", "bar.center", "bar.end", "bar.disabled"]
            }
            SectionTitle {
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
            SaveNotice {
                settings: ["bar.screens"]
            }
            SectionTitle {
                text: "Media Scrolling"
            }
            Row {
                spacing: Tokens.pillSpacing
                Repeater {
                    model: Settings.mediaScrollModes
                    delegate: Choice {
                        required property string modelData
                        width: (Tokens.popupWidth - Tokens.pillSpacing) / 2
                        text: modelData === "always" ? "Always" : "On hover"
                        value: modelData
                        chosen: bar.layout.mediaScroll
                        onChosenClicked: mode => Preferences.change("bar", {
                                mediaScroll: mode
                            })
                    }
                }
            }
            SaveNotice {
                settings: ["bar.mediaScroll"]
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
            /** Edited colors of a built-in theme, kept until saved as a custom theme. */
            property var draft: ({})
            readonly property string selectedTheme: settings.theme
            onSelectedThemeChanged: draft = {}

            function setColor(role: string, value: string): void {
                if (!isCustom) {
                    const next = Object.assign({}, draft);
                    next[role] = value;
                    draft = next;
                    return;
                }
                const colors = Object.assign({}, custom[settings.theme].colors);
                colors[role] = value;
                saveColors(colors);
            }
            function saveColors(colors: var): void {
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
                SectionTitle {
                    text: "Date Format"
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
            SaveNotice {
                settings: ["look.dateFormat"]
            }
            SectionTitle {
                text: "Time Format"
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
            SaveNotice {
                settings: ["look.timeFormat"]
            }
            SectionTitle {
                text: "Motion"
            }
            Row {
                spacing: Tokens.pillSpacing
                Repeater {
                    model: [true, false]
                    delegate: Choice {
                        required property bool modelData
                        width: (look.width - Tokens.pillSpacing) / 2
                        text: modelData ? "Enabled" : "Disabled"
                        value: modelData
                        chosen: look.settings.motion
                        onChosenClicked: motion => Preferences.change("look", {
                                motion: motion
                            })
                    }
                }
            }
            SaveNotice {
                settings: ["look.motion"]
            }
            SectionTitle {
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
            SaveNotice {
                settings: ["look.theme"]
            }
            SectionTitle {
                text: "Colors"
            }
            Caption {
                visible: look.isCustom
                width: parent.width
                wrapMode: Text.Wrap
                color: Colors.textMuted
                text: look.isCustom ? look.settings.theme + " is based on " + Themes.themes[look.base].name : ""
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
                            radius: Tokens.controlRadius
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
                    enabled: Themes.isFreeName(name, look.custom) && Object.keys(look.draft).length > 0
                    onClicked: {
                        const themes = Object.assign({}, look.custom);
                        themes[name] = {
                            base: look.base,
                            colors: look.draft
                        };
                        const saved = Preferences.change("look", {
                            customThemes: themes,
                            theme: name
                        });
                        if (saved)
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
                    onClicked: look.saveColors({})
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
            SaveNotice {
                settings: ["look.customThemes"]
            }
            SectionTitle {
                text: "Font: " + look.settings.font
            }
            IntegerSetting {
                label: "Size in pixels"
                value: look.settings.fontSize
                minimum: 10
                maximum: 18
                onEdited: number => Preferences.change("look", {
                        fontSize: number
                    })
            }
            SaveNotice {
                settings: ["look.fontSize", "look.font"]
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
                    flat: true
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
        id: tilingPage
        TilingSettings {
            agent: windowsStatus
        }
    }
    Component {
        id: keysPage
        KeysSettings {
            keyList: root.hotkeys
        }
    }
    Component {
        id: updatesPage
        UpdatesSettings {}
    }
    Component {
        id: logsPage
        LogsSettings {}
    }
    Component {
        id: windowsPage
        WindowsSettings {
            agent: windowsStatus
            onScrollToTop: settingsScroll.contentY = 0
        }
    }
}
