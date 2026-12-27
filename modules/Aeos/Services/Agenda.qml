pragma Singleton
import QtQuick
import "agenda.js" as Logic

QtObject {
    id: root
    property string selectedDay: Logic.dateKey(new Date())
    /** The date when the day was last selected or followed. */
    property string today: selectedDay
    function select(day: string): void {
        today = Logic.dateKey(new Date());
        selectedDay = day;
    }
    /** After midnight, moves the selection to the new day if it was on the old one. */
    function followDate(): void {
        const date = Logic.dateKey(new Date());
        select(selectedDay === today ? date : selectedDay);
    }
    readonly property LocalStore notes: LocalStore {
        filename: "notes.json"
        initial: ({})
        validate: Logic.validNotes
    }
    property var drafts: ({})
    readonly property bool hasDrafts: Object.keys(drafts).length > 0
    readonly property Timer autosave: Timer {
        interval: 2000
        onTriggered: root.saveNotes()
    }
    function editNote(day: string, text: string): void {
        drafts = Object.assign({}, drafts, {
            [day]: text
        });
        autosave.restart();
    }
    function saveNotes(): void {
        autosave.stop();
        if (!hasDrafts)
            return;
        const saved = notes.update(current => {
            const next = Object.assign({}, current);
            for (const day of Object.keys(drafts)) {
                if (drafts[day].trim())
                    next[day] = drafts[day];
                else
                    delete next[day];
            }
            return next;
        });
        if (saved)
            drafts = {};
    }
    readonly property LocalStore tasks: LocalStore {
        filename: "tasks.json"
        initial: []
        validate: Logic.validTasks
    }
    readonly property var active: Logic.visibleTasks(tasks.contents, "Active")
    readonly property var taskDates: Logic.taskDates(tasks.contents)
    function put(task: var): bool {
        return tasks.update(list => list.some(entry => entry.id === task.id) ? list.map(entry => entry.id === task.id ? task : entry) : list.concat(task));
    }
    /** Changes part of a task, so newer edits to the rest stay. */
    function change(id: string, changes: var): void {
        tasks.update(list => list.map(task => task.id === id ? Object.assign({}, task, changes) : task));
    }
    function remove(id: string): void {
        tasks.update(list => list.filter(task => task.id !== id));
    }
}
