pragma Singleton
import QtQuick
import waku
import waku.services as S
import Aeos.Settings

/** Keeps the shell's own log in step with the logging setting. The agent reads the setting itself. */
QtObject {
    id: root
    readonly property bool isEnabled: Preferences.current?.logs.level !== "disabled"
    /** waku opens its log only when it starts, so the shell keeps the state from then until it restarts. */
    readonly property bool isPending: run.wasEnabled !== "" && run.wasEnabled !== String(isEnabled)
    property bool startupFailed: false
    readonly property bool startupBusy: startup.running || startTimeout.running
    property string message: ""
    property bool isError: false
    readonly property bool isBusy: archive.running

    function save(): void {
        message = "";
        archive.request(["logs"]);
    }
    function openFolder(): void {
        S.Shell.open(Preferences.folder + "/logs");
    }
    function report(text: string, failed: bool): void {
        message = text;
        isError = failed;
    }

    readonly property PersistentProperties runStorage: PersistentProperties {
        id: run
        reloadableId: "aeos.logs"
        property string wasEnabled: ""
    }
    Component.onCompleted: if (run.wasEnabled === "")
        run.wasEnabled = String(isEnabled)
    onIsPendingChanged: Qt.callLater(updateStartup)

    /** user.ps1 owns the startup task, and adds the log to it unless logging is disabled. */
    function updateStartup(): void {
        if (!Preferences.installed || startupBusy)
            return;
        startupFailed = false;
        startup.wanted = isEnabled;
        startTimeout.restart();
        startup.running = true;
    }
    readonly property Timer startTimeout: Timer {
        interval: 6000
        onTriggered: {
            startup.running = false;
            if (startup.wanted !== root.isEnabled)
                Qt.callLater(root.updateStartup);
            else
                root.startupFailed = true;
        }
    }
    readonly property S.Process startupUpdate: S.Process {
        id: startup
        /** The setting when the script started. It can change while the script runs. */
        property bool wanted: true
        command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-ExecutionPolicy", "RemoteSigned", "-File", S.Shell.env("ProgramFiles") + "/aeos/user.ps1", "-Mode", "Startup"]
        onStarted: root.startTimeout.stop()
        onExited: exitCode => {
            root.startTimeout.stop();
            if (wanted !== root.isEnabled)
                Qt.callLater(root.updateStartup);
            else
                root.startupFailed = exitCode !== 0;
        }
    }
    readonly property AgentProcess archiver: AgentProcess {
        id: archive
        timeoutMode: AgentProcess.Start
        onStartFailed: message => {
            running = false;
            root.report(message, true);
        }
        onExited: root.report(reply?.ok ? "Saved " + reply.path : reply?.error ?? "Couldn't save the logs.", !reply?.ok)
    }
}
