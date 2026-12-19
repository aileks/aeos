pragma Singleton
import QtQuick
import Aeos.Settings
import "periods.js" as Periods

LocalStore {
    id: root
    filename: "timer.json"
    initial: Periods.initial()
    validate: Periods.valid
    property real now: Date.now()
    readonly property var settings: Preferences.current?.timer
    readonly property var task: Agenda.active.find(entry => entry.id === contents.task)
    readonly property string label: Periods.names[contents.period]
    readonly property string countdown: settings ? Periods.display(Math.ceil(Periods.remaining(contents, settings, now) / 1000)) : ""
    readonly property string stopwatch: Periods.display(Math.floor(Periods.elapsed(contents, now) / 1000))
    signal finished(string period)
    property string completed: ""
    onProblemChanged: if (problem)
        completed = ""
    onCommitted: {
        if (completed)
            finished(completed);
        completed = "";
    }

    function change(changes: var): void {
        now = Date.now();
        update(current => Object.assign({}, current, changes));
    }
    function advance(): void {
        update(current => Periods.advance(current, settings.sessions));
    }
    function togglePeriod(): void {
        const time = Date.now();
        if (Periods.expired(contents, time)) {
            check();
            return;
        }
        now = time;
        update(current => {
            if (Periods.expired(current, time))
                return current;
            const left = Periods.remaining(current, settings, time);
            return Object.assign({}, current, current.deadline ? {
                deadline: 0,
                paused: left
            } : {
                deadline: time + left,
                paused: 0
            });
        });
    }
    function toggleStopwatch(): void {
        const time = Date.now();
        now = time;
        update(current => Object.assign({}, current, current.started ? {
                elapsed: Periods.elapsed(current, time),
                started: 0
            } : {
                started: time
            }));
    }
    function check(): void {
        now = Date.now();
        if (pending.length || !Periods.expired(contents, now))
            return;
        const deadline = contents.deadline;
        // Another shell may have finished this period already.
        update(current => {
            if (current.deadline !== deadline || !Periods.expired(current, now))
                return current;
            completed = Periods.names[current.period];
            return Periods.advance(current, settings.sessions);
        });
    }
    readonly property Timer tick: Timer {
        interval: 1000
        running: root.ready && !!root.settings && !root.problem && (root.contents.deadline > 0 || root.contents.started > 0)
        repeat: true
        onTriggered: root.check()
    }
}
