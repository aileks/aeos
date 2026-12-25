pragma Singleton
import QtQuick
import "agenda.js" as Logic

QtObject {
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
    function saveNote(day: string, text: string): void {
        notes.update(current => {
            const next = Object.assign({}, current);
            if (text.trim())
                next[day] = text;
            else
                delete next[day];
            return next;
        });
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
    function remove(id: string): void {
        tasks.update(list => list.filter(task => task.id !== id));
    }
}
