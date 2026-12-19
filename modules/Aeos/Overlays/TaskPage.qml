pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls.Basic
import waku
import waku.services as S
import Aeos.Services
import Aeos.Settings
import Aeos.Theme
import Aeos.Ui
import "../Services/agenda.js" as Logic
import "../Settings/formats.js" as Formats

Column {
    id: root
    signal openTimer
    spacing: Tokens.spacing
    property string filter: "Active"
    property string priority: ""
    property string day: ""
    property string editing: ""
    readonly property var list: Agenda.tasks.contents
    readonly property var draft: ({
            id: editing || "new",
            title: titleField.text.trim(),
            priority: priority,
            date: day,
            time: Formats.parseTime(dueTime.text, Qt.locale(), Preferences.timePattern),
            done: list.find(task => task.id === editing)?.done ?? false
        })
    function edit(task: var): void {
        editing = task?.id ?? "";
        titleField.text = task?.title ?? "";
        priority = task?.priority ?? "";
        day = task?.date ?? "";
        dueTime.text = Preferences.displayWallTime(task?.time ?? "");
        titleField.forceActiveFocus();
    }
    property string submitted: ""
    Connections {
        target: Agenda.tasks
        function onCommitted(): void {
            if (root.submitted === JSON.stringify(root.draft))
                root.edit(null);
            root.submitted = "";
        }
        function onProblemChanged(): void {
            if (Agenda.tasks.problem)
                root.submitted = "";
        }
    }
    function submit(): void {
        if (submitted || !Logic.validTask(draft))
            return;
        if (Agenda.put(Object.assign({}, draft, {
            id: editing || String(Date.now()) + "-" + S.QuickshellSingleton.processId
        })))
            submitted = JSON.stringify(draft);
    }
    Caption {
        visible: !!text
        text: Agenda.tasks.problem
        color: Colors.error
    }
    Row {
        spacing: Tokens.padding
        EntryField {
            id: titleField
            width: root.width - dueDate.width - dueTime.width - 2 * Tokens.padding
            placeholderText: "Task"
            onAccepted: root.submit()
        }
        Segment {
            id: dueDate
            width: Tokens.popupWidth / 2
            glyph: "\ue787"
            text: Preferences.displayDay(root.day) || "Due date"
            hint: "Choose a due date"
            selected: !!root.day || picker.opened
            onClicked: picker.open()
            Popup {
                id: picker
                anchors.centerIn: Overlay.overlay
                padding: Tokens.padding
                width: Tokens.popupWidth + 2 * padding
                height: contentItem.implicitHeight + 2 * padding
                modal: true
                focus: true
                enter: Transition {
                    NumberAnimation {
                        property: "opacity"
                        from: 0
                        to: 1
                        duration: Tokens.motionDuration
                    }
                }
                exit: Transition {
                    NumberAnimation {
                        property: "opacity"
                        to: 0
                        duration: Tokens.motionDuration
                    }
                }
                background: Rectangle {
                    radius: Tokens.radius
                    color: Colors.surface
                    border.color: Colors.border
                }
                onAboutToShow: month.showDay(root.day)
                contentItem: Column {
                    spacing: Tokens.spacing
                    MonthGrid {
                        id: month
                        now: new Date()
                        selectedDay: root.day
                        onPicked: date => {
                            root.day = date;
                            picker.close();
                        }
                    }
                    Row {
                        Segment {
                            width: Tokens.popupWidth / 2
                            text: "Today"
                            onClicked: {
                                root.day = Logic.dateKey(new Date());
                                picker.close();
                            }
                        }
                        Segment {
                            width: Tokens.popupWidth / 2
                            text: "Clear"
                            enabled: !!root.day
                            onClicked: {
                                root.day = "";
                                dueTime.clear();
                                picker.close();
                            }
                        }
                    }
                }
            }
        }
        EntryField {
            id: dueTime
            enabled: !!root.day
            width: Tokens.popupWidth / 3
            placeholderText: "Time " + Preferences.displayWallTime("14:30")
            property string inputPattern
            Component.onCompleted: inputPattern = Preferences.timePattern
            Connections {
                target: Preferences
                function onTimePatternChanged(): void {
                    const time = Formats.parseTime(dueTime.text, Qt.locale(), dueTime.inputPattern);
                    dueTime.inputPattern = Preferences.timePattern;
                    if (time)
                        dueTime.text = Preferences.displayWallTime(time);
                }
            }
            onAccepted: root.submit()
        }
    }
    Row {
        id: options
        anchors.horizontalCenter: parent.horizontalCenter
        readonly property real buttonWidth: (root.width - 5 * spacing) / 6
        spacing: Tokens.pillSpacing
        Repeater {
            model: ["", "Low", "Normal", "High"]
            delegate: Segment {
                required property string modelData
                width: options.buttonWidth
                text: modelData || "No priority"
                selected: root.priority === modelData
                onClicked: root.priority = modelData
            }
        }
        Segment {
            width: options.buttonWidth
            selected: enabled
            text: root.editing ? "Save" : "Add task"
            enabled: !root.submitted && Agenda.tasks.ready && Logic.validTask(root.draft)
            onClicked: root.submit()
        }
        Segment {
            width: options.buttonWidth
            text: "Cancel"
            visible: !!root.editing
            onClicked: root.edit(null)
        }
    }
    Caption {
        visible: root.draft.title !== "" && !Logic.validTask(root.draft)
        text: "Enter a time such as " + Preferences.displayWallTime("14:30") + "."
        color: Colors.warning
    }
    Row {
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: Tokens.pillSpacing
        Repeater {
            model: ["All", "Active", "Done"]
            delegate: Segment {
                required property string modelData
                text: modelData
                width: Tokens.popupWidth / 3
                selected: root.filter === text
                onClicked: root.filter = text
            }
        }
    }
    AnimatedList {
        id: results
        width: root.width
        height: root.height - y
        clip: true
        spacing: Tokens.padding
        ScrollBar.vertical: ScrollBar {}
        model: ScriptModel {
            objectProp: "id"
            values: Logic.visibleTasks(root.list, root.filter)
        }
        Caption {
            visible: !results.count
            anchors.horizontalCenter: parent.horizontalCenter
            text: "No tasks"
            color: Colors.textMuted
        }
        delegate: Row {
            id: row
            required property var modelData
            width: results.width - Tokens.spacing
            spacing: Tokens.pillSpacing
            Segment {
                id: done
                glyph: row.modelData.done ? "\ue73e" : "\ue739"
                hint: row.modelData.done ? "Reopen" : "Complete"
                onClicked: Agenda.put(Object.assign({}, row.modelData, {
                    done: !row.modelData.done
                }))
            }
            Column {
                width: row.width - done.width - buttons.width - 2 * row.spacing
                Caption {
                    width: parent.width
                    text: row.modelData.title
                    wrapMode: Text.Wrap
                    font.strikeout: row.modelData.done
                }
                Caption {
                    width: parent.width
                    text: [Preferences.displayDay(row.modelData.date), Preferences.displayWallTime(row.modelData.time), row.modelData.priority].filter(Boolean).join("  ")
                    visible: text !== ""
                    color: Colors.textMuted
                }
            }
            Row {
                id: buttons
                Segment {
                    text: "Focus"
                    visible: !row.modelData.done
                    enabled: FocusTimer.ready
                    onClicked: {
                        FocusTimer.change({
                            task: row.modelData.id
                        });
                        root.openTimer();
                    }
                }
                Segment {
                    text: "Edit"
                    onClicked: root.edit(row.modelData)
                }
                Segment {
                    property bool confirming: false
                    text: confirming ? "Confirm delete" : "Delete"
                    onActiveFocusChanged: if (!activeFocus)
                        confirming = false
                    onClicked: {
                        if (!confirming) {
                            forceActiveFocus();
                            confirming = true;
                            return;
                        }
                        if (root.editing === row.modelData.id)
                            root.edit(null);
                        Agenda.remove(row.modelData.id);
                    }
                }
            }
        }
    }
}
