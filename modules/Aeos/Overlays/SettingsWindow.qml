pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku
import waku.services as S
import Aeos.Theme
import Aeos.Settings
import Aeos.Ui
import "../Settings/settings.js" as Settings
import "../Theme/themes.js" as Themes

// The settings window. Each change is saved to the overrides at once and applies right away.
FloatingWindow {
    id: root
    name: "settings"
    title: "Aeos settings"
    visible: false
    implicitWidth: Tokens.overlayWidth + Tokens.popupWidth / 2
    implicitHeight: Tokens.overlayHeight + Tokens.popupWidth / 2
    minimumSize: Qt.size(Tokens.overlayWidth, Tokens.overlayHeight)
    color: Colors.surface

    property string page: "bar"
    readonly property var current: Preferences.current

    function change(section: string, changes: var): void {
        Preferences.save(Settings.withSection(Preferences.overrides, section, changes));
    }

    component Heading: Caption {
        color: Colors.textMuted
        font.pixelSize: Tokens.smallFontPixelSize
        topPadding: Tokens.spacing
    }
    component Field: TextField {
        height: Tokens.pillHeight
        topPadding: 0
        bottomPadding: 0
        leftPadding: Tokens.padding
        rightPadding: Tokens.padding
        verticalAlignment: TextInput.AlignVCenter
        font.family: Tokens.fontFamily
        font.pixelSize: Tokens.fontPixelSize
        color: Colors.text
        placeholderTextColor: Colors.textMuted
        selectionColor: Colors.accent
        selectedTextColor: Colors.textOnAccent
        background: Rectangle {
            color: Colors.selection
            radius: Tokens.radius / 2
        }
    }
    component Choice: Segment {
        required property var value
        required property var chosen
        signal chosenClicked(var value)
        selected: value === chosen
        onClicked: chosenClicked(value)
    }

    Row {
        anchors.fill: parent
        anchors.margins: Tokens.spacing
        spacing: Tokens.spacing

        Column {
            id: sidebar
            spacing: Tokens.pillSpacing
            Repeater {
                model: [
                    {
                        page: "bar",
                        label: "Bar",
                        glyph: ""
                    },
                    {
                        page: "look",
                        label: "Look",
                        glyph: ""
                    },
                    {
                        page: "keys",
                        label: "Keys",
                        glyph: ""
                    },
                    {
                        page: "windows",
                        label: "Windows",
                        glyph: ""
                    }
                ]
                delegate: Segment {
                    required property var modelData
                    width: Tokens.popupWidth / 3
                    height: Tokens.rowHeight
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
                    text: "settings.json has an error, so changes can't be saved: " + Preferences.error
                    color: Colors.error
                    wrapMode: Text.Wrap
                }
                Loader {
                    width: parent.width
                    active: root.current !== null
                    sourceComponent: ({
                            bar: barPage,
                            look: lookPage,
                            keys: keysPage,
                            windows: windowsPage
                        })[root.page]
                }
            }
        }
    }

    Component {
        id: barPage
        Column {
            id: bar
            spacing: Tokens.pillSpacing
            readonly property var layout: root.current.bar
            // Widgets in bar order, then those not on the bar.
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
                        onClicked: root.change("bar", Settings.setWidgetEnabled(bar.layout, widgetRow.modelData, !widgetRow.shown))
                    }
                    Repeater {
                        model: Settings.sections
                        delegate: Choice {
                            required property string modelData
                            anchors.verticalCenter: parent.verticalCenter
                            text: modelData.charAt(0).toUpperCase() + modelData.slice(1)
                            value: modelData
                            chosen: widgetRow.section
                            onChosenClicked: section => root.change("bar", Settings.placeWidget(bar.layout, widgetRow.modelData, section))
                        }
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        glyph: ""
                        hint: "Move up"
                        enabled: Settings.shiftWidget(bar.layout, widgetRow.modelData, -1) !== null
                        onClicked: root.change("bar", Settings.shiftWidget(bar.layout, widgetRow.modelData, -1))
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        glyph: ""
                        hint: "Move down"
                        enabled: Settings.shiftWidget(bar.layout, widgetRow.modelData, 1) !== null
                        onClicked: root.change("bar", Settings.shiftWidget(bar.layout, widgetRow.modelData, 1))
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
                        onClicked: root.change("bar", {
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
                root.change("look", {
                    customThemes: themes
                });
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
                        onChosenClicked: id => root.change("look", {
                                theme: id
                            })
                    }
                }
            }
            Heading {
                text: look.isCustom ? "Colors of " + look.settings.theme + ", based on " + Themes.themes[look.base].name : "Colors. Edits stay unsaved until you save them as a custom theme."
                width: parent.width
                wrapMode: Text.Wrap
            }
            Grid {
                columns: 2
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
                        Field {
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
                Field {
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
                        root.change("look", {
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
                        root.change("look", {
                            customThemes: themes
                        });
                    }
                }
                Segment {
                    text: "Delete theme"
                    onClicked: {
                        const themes = Object.assign({}, look.custom);
                        delete themes[look.settings.theme];
                        root.change("look", {
                            customThemes: themes,
                            theme: look.base
                        });
                    }
                }
            }
            Heading {
                text: "Font: " + look.settings.font
            }
            Field {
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
                    onClicked: root.change("look", {
                        font: modelData
                    })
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
                        text: modelData ? "On" : "Off"
                        value: modelData
                        chosen: look.settings.motion
                        onChosenClicked: motion => root.change("look", {
                                motion: motion
                            })
                    }
                }
            }
        }
    }

    Component {
        id: keysPage
        Column {
            spacing: Tokens.pillSpacing
            // Reloading also answers with the bindings, so the list follows modifier changes.
            readonly property string modifier: root.current.keys.modifier
            onModifierChanged: keyList.running = true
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
                        onChosenClicked: modifier => root.change("keys", {
                                modifier: modifier
                            })
                    }
                }
            }
            Heading {
                text: keyList.active ? "Bindings. Win+Ctrl+Alt+Backspace turns them off until you sign in again." : "Bindings. The Aeos agent isn't handling keys right now."
                width: parent.width
                wrapMode: Text.Wrap
            }
            S.Process {
                id: keyList
                property var bindings: []
                property bool active: false
                running: true
                command: [Preferences.aeosctl, "keys", "reload", "--json"]
                stdout: S.SplitParser {
                    onRead: line => {
                        try {
                            const answer = JSON.parse(line);
                            keyList.bindings = answer.bindings ?? [];
                            keyList.active = answer.active === true;
                        } catch (e) {
                            keyList.bindings = [];
                        }
                    }
                }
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
            readonly property var labels: ({
                    "snap-flyout": "Snap Layouts flyout",
                    "snap-bar": "Snap bar",
                    "snap-assist": "Snap Assist",
                    "animations": "Window animations",
                    "shortcuts": "Explorer Win shortcuts"
                })
            property var changes: []
            property string failure: ""

            function run(args: var): void {
                if (agent.running)
                    return;
                failure = "";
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
                        windows.failure = result?.error ?? "The Aeos agent didn't answer";
                        return;
                    }
                    if (result.changes)
                        windows.changes = result.changes;
                    else
                        windows.run(["status"]);
                }
            }

            Heading {
                text: "Changes to Windows"
            }
            Caption {
                visible: !Preferences.installed
                width: parent.width
                text: "This is a development run, so changes can't be turned on or off here."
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
            Repeater {
                model: windows.changes
                delegate: Row {
                    id: changeRow
                    required property var modelData
                    spacing: Tokens.pillSpacing
                    height: Tokens.rowHeight
                    Caption {
                        width: Tokens.popupWidth * 2 / 3
                        height: parent.height
                        text: windows.labels[changeRow.modelData.change] ?? changeRow.modelData.change
                    }
                    Caption {
                        width: Tokens.popupWidth / 3
                        height: parent.height
                        // Every change in the catalog turns a Windows setting off.
                        text: changeRow.modelData.applied ? "Disabled" : "Enabled"
                        color: Colors.textMuted
                    }
                    Segment {
                        anchors.verticalCenter: parent.verticalCenter
                        text: changeRow.modelData.applied ? "Enable" : "Disable"
                        enabled: Preferences.installed && !agent.running
                        onClicked: windows.run([changeRow.modelData.recorded ? "revert" : "apply", changeRow.modelData.change])
                    }
                }
            }
            Segment {
                text: "Enable all"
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
                    model: [
                        {
                            label: "Startup apps",
                            uri: "ms-settings:startupapps"
                        },
                        {
                            label: "Windows Update",
                            uri: "ms-settings:windowsupdate"
                        },
                        {
                            label: "Power",
                            uri: "ms-settings:powersleep"
                        },
                        {
                            label: "Default apps",
                            uri: "ms-settings:defaultapps"
                        }
                    ]
                    delegate: Segment {
                        required property var modelData
                        text: modelData.label
                        onClicked: S.Shell.open(modelData.uri)
                    }
                }
            }
        }
    }
}
