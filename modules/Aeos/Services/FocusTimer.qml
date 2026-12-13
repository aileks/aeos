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

    function change(changes: var): void {
        now = Date.now();
        save(Object.assign({}, contents, changes));
    }
    function advance(): void {
        save(Periods.advance(contents, settings.sessions));
    }
    function togglePeriod(): void {
        const time = Date.now();
        if (Periods.expired(contents, time)) {
            check();
            return;
        }
        const left = Periods.remaining(contents, settings, time);
        change(contents.deadline ? {
            deadline: 0,
            paused: left
        } : {
            deadline: time + left,
            paused: 0
        });
    }
    function toggleStopwatch(): void {
        const time = Date.now();
        change(contents.started ? {
            elapsed: Periods.elapsed(contents, time),
            started: 0
        } : {
            started: time
        });
    }
    function check(): void {
        now = Date.now();
        if (!Periods.expired(contents, now))
            return;
        const completed = label;
        advance();
        if (!problem)
            finished(completed);
    }
    readonly property Timer tick: Timer {
        interval: 1000
        running: root.ready && !!root.settings && !root.problem && (root.contents.deadline > 0 || root.contents.started > 0)
        repeat: true
        onTriggered: root.check()
    }
}
