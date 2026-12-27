pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings
import "updates.js" as Schedule

/**
 * Decides when to run aeos-update and when to ask or tell the user about an update. The updater finds,
 * checks, and stores updates, so aeosctl sees the same ones.
 */
QtObject {
    id: root
    readonly property var settings: Preferences.current?.updates ?? null
    /** The updater's last description of this installation: installed, channel, update, checked. */
    property var status: null
    readonly property var update: status?.update ?? null
    /** An earlier installation still has unfinished steps, so the updater won't start another one. */
    readonly property bool recoveryPending: !!status?.recoveryPending
    readonly property string recoveryMessage: "Aeos needs to finish an earlier installation. Sign out and back in or run the installer again."
    property bool hasPostponed: false
    /** Why this installation can't update, such as a development build. */
    property string unavailable: Preferences.installed ? "" : "Trials don't update."
    property string problem: ""
    /** The running command, such as "download". */
    readonly property string operation: updater.running ? process.operation : ""
    property real received: 0
    /** The build that the notes describe: the update, or the installed build without one. */
    readonly property var notesBuild: update ?? status?.installed ?? null
    property string notes: ""
    property string notesProblem: ""
    property string notesId: ""
    property bool buildChanged: false
    property bool refreshingDownload: false
    property bool hasNotes: false

    readonly property string channel: status?.channel ?? ""
    readonly property string frequency: Schedule.frequency(channel, settings?.frequency ?? "daily")
    readonly property bool isSkipped: update !== null && prompts.contents.skipped === buildId(update)
    /** Aeos leaves skipped and failed builds alone until the user picks them. */
    readonly property bool isHeld: isSkipped || !!update?.failure
    readonly property bool isQuiet: S.ControlCenter.dndActive || WorkspaceState.isFullscreen

    /** The open pop-up: "install", "invitation", or nothing. */
    property string prompt: ""
    /** Whether the user opened the pop-up, so it can take the keyboard. */
    property bool isRequested: false
    signal announced(string title, string body)

    /** Kept across restarts, beside the updater's own files. */
    readonly property LocalStore prompts: LocalStore {
        filename: "update/prompts.json"
        initial: Schedule.initial()
        validate: Schedule.valid
        worksWithoutFile: true
    }

    property var queued: []
    property int failures: 0
    property real retryAt: 0
    /** When `status` was read. Another program can change the download later. */
    property real readAt: 0
    /** A rejected update to report once Do Not Disturb and fullscreen apps allow it. */
    property string rejection: ""

    readonly property AgentProcess updater: AgentProcess {
        id: process
        property string operation: ""
        property bool isManual: false
        property bool obsolete: false
        program: S.Shell.env("ProgramFiles") + "/aeos/aeos-update.exe"
        timeoutMode: AgentProcess.Start
        onReplyChanged: if (!obsolete && reply?.received !== undefined)
            root.received = reply.received
        onExited: root.finish(operation, isManual, reply)
        onStartFailed: {
            running = false;
            if (obsolete) {
                root.run("status");
                return;
            }
            root.unavailable = "Couldn't start the updater. Reinstall Aeos to repair it.";
        }
    }

    readonly property Timer tick: Timer {
        interval: 60000
        running: Preferences.installed
        repeat: true
        onTriggered: root.advance()
    }

    onIsQuietChanged: Qt.callLater(advance)
    readonly property string preferences: settings ? JSON.stringify(settings) : ""
    property string selection: ""
    onPreferencesChanged: {
        retryAt = 0;
        failures = 0;
        const selected = settings?.channel ?? "auto";
        const changed = selection && selection !== selected;
        selection = selected;
        if (changed && (status || updater.running || refreshingDownload || unavailable)) {
            process.obsolete = updater.running;
            queued = [];
            prompt = "";
            buildChanged = false;
            refreshingDownload = false;
            problem = "";
            rejection = "";
            status = null;
            clearNotes();
            if (!updater.running)
                run("status");
            return;
        }
        // An open pop-up from the earlier mode would still ask.
        if (prompt === "install" && !isRequested && settings?.mode !== "install")
            prompt = "";
        // The updater drops a download that doesn't belong to the new channel.
        if (status)
            run("status");
    }

    function buildId(build: var): string {
        return build ? [build.channel, build.version, build.commit].join(":") : "";
    }

    function clearNotes(): void {
        notes = "";
        notesId = "";
        notesProblem = "";
        hasNotes = false;
    }

    function run(operation: string, isManual = false, expectedBuild = ""): void {
        if (!Preferences.installed)
            return;
        if (updater.running) {
            if (!queued.some(entry => entry.operation === operation))
                queued = queued.concat({
                    operation,
                    isManual,
                    expectedBuild
                });
            return;
        }
        process.operation = operation;
        process.obsolete = false;
        process.isManual = isManual;
        if (operation === "check" || operation === "download")
            problem = "";
        // The updater describes the build it knows now, which can be newer than when this was queued.
        if (operation === "notes")
            notesId = buildId(notesBuild);
        received = 0;
        if (operation === "install")
            updater.request(["install", "--confirm", "--expected-build", expectedBuild]);
        else if (operation === "notes")
            updater.request(["notes", "--expected-build", notesId]);
        else
            updater.request([operation]);
    }

    function finish(operation: string, isManual: bool, reply: var): void {
        if (process.obsolete) {
            queued = [];
            run("status");
            return;
        }
        const error = reply?.ok ? "" : reply?.error ?? "The updater stopped.";
        if (reply?.refreshDownload) {
            refreshingDownload = operation === "install" || prompt === "install";
            prompt = "";
            queued = [];
            clearNotes();
            status = null;
            problem = error;
            run("status");
            return;
        }
        if (operation === "notes") {
            hasNotes = true;
            notes = reply?.notes ?? "";
            notesProblem = error;
        } else if (operation === "install") {
            if (reply?.recoveryPending) {
                status = Object.assign({}, status, {
                    recoveryPending: true
                });
                postpone();
            } else if (reply?.canceled || !error) {
                if (!error)
                    forgetFailure();
                remindIfAutomatic();
            } else
                announced("Couldn't start the update", error);
            if (!reply?.canceled)
                problem = reply?.recoveryPending ? "" : error;
        } else if (!error) {
            const replaced = prompt === "install" && buildId(update) !== buildId(reply.update);
            if (replaced)
                prompt = "";
            if (buildId(notesBuild) !== buildId(reply.update ?? reply.installed))
                clearNotes();
            status = reply;
            if (Preferences.installed)
                unavailable = "";
            if (refreshingDownload || replaced) {
                refreshingDownload = !!update?.isDownloaded && !update.needsWaku && !recoveryPending;
                if (refreshingDownload)
                    problem = "";
            }
            if (!recoveryPending)
                hasPostponed = false;
            else if (prompt === "install")
                prompt = "";
            readAt = Date.now();
            if (operation !== "status")
                failures = 0;
        } else if (operation === "status") {
            if (reply && !reply.temporary)
                unavailable = error;
        } else {
            problem = error;
            failures++;
            retryAt = Date.now() + Schedule.retryDelay(failures);
            if (reply && !reply.temporary && !isManual)
                rejection = error;
        }
        const next = queued[0];
        queued = queued.slice(1);
        if (next)
            run(next.operation, next.isManual, next.expectedBuild);
        else if (!error)
            Qt.callLater(advance);
    }

    /** Takes the next step that's due, if any. Each one that succeeds ends in another call. Errors wait for `tick`. */
    function advance(): void {
        if (unavailable || updater.running || !prompts.ready || !settings || prompt)
            return;
        const now = Date.now();
        if (!status || recoveryPending && now - readAt > 5000) {
            run("status");
            return;
        }
        if (refreshingDownload) {
            if (isQuiet)
                return;
            if (now - readAt > 5000)
                run("status");
            else
                confirm();
            return;
        }
        if (announce())
            return;
        if (settings.mode !== "disabled" && now >= retryAt) {
            if (Schedule.isDue(status.checked, frequency, now)) {
                run("check");
                return;
            }
            if (update && !isHeld && !update.isDownloaded && !update.needsWaku) {
                run("download");
                return;
            }
        }
        if (isQuiet || Schedule.isWaiting(prompts.contents, now, status.signedIn))
            return;
        const wanted = settings.mode === "install" && update?.isDownloaded && !update.needsWaku && !isHeld ? "install" : isInvited() ? "invitation" : "";
        if (!wanted)
            return;
        if (now - readAt > 5000) {
            run("status");
            return;
        }
        if (wanted === "install" && recoveryPending) {
            postpone();
            return;
        }
        isRequested = false;
        buildChanged = false;
        prompt = wanted;
    }

    /** Tells the user once, until recovery finishes. */
    function postpone(): void {
        if (!hasPostponed)
            announced("Update postponed", recoveryMessage);
        hasPostponed = true;
    }

    /** Shows one notification that doesn't need an answer. Each one appears once. */
    function announce(): bool {
        if (isQuiet)
            return false;
        if (rejection) {
            announced("Update rejected", rejection);
            rejection = "";
            return true;
        }
        if (!update)
            return false;
        const seen = prompts.contents;
        if (update.failure) {
            if (seen.reportedFailure === update.commit)
                return false;
            remember({
                reportedFailure: update.commit
            });
            announced(update.display + " wasn't installed", "Setup restored " + status.installed.display + ".");
            return true;
        }
        const isReady = settings.mode === "download" && update.isDownloaded && !recoveryPending;
        const isBlocked = settings.mode !== "disabled" && !!update.needsWaku;
        if (isSkipped || seen.announced === buildId(update) || !(isReady || isBlocked))
            return false;
        remember({
            announced: buildId(update)
        });
        announced(update.display + (isBlocked ? " needs waku " + update.needsWaku : " is ready to install"), isBlocked ? "Install that version of waku first." : "Open Updates to install it.");
        return true;
    }

    function isInvited(): bool {
        return status.hasStable && channel !== "stable" && !prompts.contents.invited;
    }

    function remember(changes: var): void {
        prompts.update(current => Object.assign({}, current, changes));
    }

    function remind(id: string): void {
        prompt = "";
        remember(Schedule.remind(id, Date.now(), status?.signedIn));
    }

    /** Setup is trying the build again, so only a new failure is worth a notification. */
    function forgetFailure(): void {
        remember({
            reportedFailure: ""
        });
        status = Object.assign({}, status, {
            update: Object.assign({}, update, {
                failure: null
            })
        });
    }

    /** An automatic pop-up comes back in an hour if the user cancels, or closes setup after it starts. */
    function remindIfAutomatic(): void {
        if (settings.mode === "install")
            remind("hour");
    }

    /** The pop-up closed without an answer. */
    function dismiss(): void {
        const dismissed = prompt;
        prompt = "";
        if (dismissed === "install" && !isRequested)
            remind("hour");
        if (dismissed === "invitation")
            answerInvitation(false);
    }

    function answerInvitation(accepted: bool): void {
        prompt = "";
        remember({
            invited: true
        });
        if (accepted)
            Preferences.change("updates", {
                channel: "stable"
            });
    }

    function skip(isSkipping: bool): void {
        prompt = "";
        remember({
            skipped: isSkipping ? buildId(update) : ""
        });
        if (!isSkipping)
            Qt.callLater(advance);
    }

    /** Opens the confirmation from Settings. */
    function confirm(): void {
        buildChanged = refreshingDownload;
        refreshingDownload = false;
        isRequested = true;
        prompt = "install";
    }

    function install(): void {
        if (!update?.isDownloaded || recoveryPending)
            return;
        prompt = "";
        run("install", true, buildId(update));
    }

    function loadNotes(): void {
        if (!notesBuild)
            return;
        if (update?.notes) {
            queued = queued.filter(entry => entry.operation !== "notes");
            notesId = buildId(update);
            notes = update.notes;
            notesProblem = "";
            hasNotes = true;
            return;
        }
        if (notesId === buildId(notesBuild) && !notesProblem)
            return;
        queued = queued.filter(entry => entry.operation !== "notes");
        notesId = buildId(notesBuild);
        hasNotes = false;
        notes = "";
        notesProblem = "";
        run("notes", true);
    }
}
