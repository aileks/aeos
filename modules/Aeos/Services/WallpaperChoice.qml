pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings
import "../Settings/settings.js" as Settings

QtObject {
    id: root
    readonly property var look: Preferences.current?.look ?? null
    /** Image picked on the Wallpaper page, not yet applied. */
    property string selected: ""
    readonly property bool busy: agent.running || picker.running || appliedCheck.running
    property string message: ""
    property bool isError: false
    /** The lock screen needs the user, so the page links to its Windows settings. */
    property bool offersLockScreenSettings: false
    /** A restore failed, so the next restore step keeps its message. */
    property bool restoreFailed: false
    /** The wallpaper being applied also goes on the lock screen. */
    property bool includesLockScreen: false
    /** Why the lock screen can't follow the wallpaper being applied. */
    property string lockScreenError: ""
    property string applying: ""
    /** Windows shows the wallpaper at `path`. */
    signal applied(path: string)
    property int checksLeft: 0
    property var queue: []
    readonly property bool supported: S.Wallpapers.available
    function report(text: string): void {
        message = text;
        isError = false;
    }
    function fail(text: string): void {
        message = text;
        isError = true;
    }
    function choose(path: string): void {
        if (!Settings.localImage(path)) {
            fail("Choose a local JPG, PNG, BMP, or WebP image.");
            return;
        }
        selected = path.replace(/\\/g, "/");
        message = "";
        offersLockScreenSettings = false;
    }
    function browse(): void {
        picker.running = true;
    }
    /** Commands run one at a time, so a theme switch can follow a page action. */
    function run(args: var): void {
        if (!Preferences.installed)
            return;
        // Turning lock screen sync off and restoring the original both revert the lock screen.
        const latest = queue.length ? queue[queue.length - 1] : agent.running ? agent.command.slice(1, -1) : [];
        if (latest.join("\n") === args.join("\n"))
            return;
        queue = queue.concat([args]);
        if (!agent.running)
            next();
    }
    function next(): void {
        if (queue.length === 0 || agent.running || appliedCheck.running)
            return;
        const args = queue[0];
        queue = queue.slice(1);
        agent.request(args);
    }
    function shows(path: string): bool {
        S.Wallpapers.refresh();
        const normalized = value => value.replace(/\\/g, "/").toLowerCase();
        return normalized(S.Wallpapers.current) === normalized(path);
    }
    function apply(path: string): void {
        if (!supported || !Settings.localImage(path))
            return;
        message = "";
        offersLockScreenSettings = false;
        run(["prepare-wallpaper", path.replace(/\\/g, "/")].concat(look?.lockScreenSync ? ["--lock-screen"] : []));
    }
    function restore(): void {
        message = "";
        offersLockScreenSettings = false;
        restoreFailed = false;
        // Does nothing unless an earlier attempt failed or sync just stopped.
        run(["revert", "lock-screen"]);
        // Older records cover only one desktop.
        run(["revert", "all-desktops-wallpaper"]);
        run(["revert", "wallpaper"]);
    }
    function restoreLockScreen(): void {
        message = "";
        offersLockScreenSettings = false;
        run(["revert", "lock-screen"]);
    }
    readonly property S.Process picker: S.Process {
        command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-STA", "-Command", "[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); Add-Type -AssemblyName System.Windows.Forms; $picker=New-Object System.Windows.Forms.OpenFileDialog; $picker.Filter='Images|*.jpg;*.jpeg;*.png;*.bmp;*.webp'; if($picker.ShowDialog() -eq 'OK'){$picker.FileName}"]
        stdout: S.SplitParser {
            onRead: line => root.choose(line)
        }
    }
    /**
     * Windows can take a moment to show a new wallpaper. waku 0.13.4 checks for 3 seconds and sets
     * the lock screen only once it does, so confirm after that.
     */
    readonly property Timer appliedCheck: Timer {
        interval: 150
        repeat: true
        onTriggered: {
            root.checksLeft--;
            if (!root.shows(root.applying) && root.checksLeft > 0)
                return;
            stop();
            root.next();
        }
    }
    function waitForWindows(): void {
        checksLeft = 24;
        appliedCheck.start();
    }
    readonly property AgentProcess agent: AgentProcess {
        onExited: {
            const args = command.slice(1, -1);
            if (!reply?.ok) {
                root.fail(reply?.error ?? "Agent unavailable");
                root.offersLockScreenSettings = args[1] === "lock-screen" || root.message.includes("Settings > Lock screen");
                root.restoreFailed = args[0] === "revert";
            } else if (reply.current !== undefined) {
                root.queue = [["confirm-wallpaper"]].concat(root.queue);
                root.applying = args[1];
                root.lockScreenError = reply.lockScreenError ?? "";
                root.includesLockScreen = args.includes("--lock-screen") && !root.lockScreenError;
                S.Wallpapers.setLockScreen = root.includesLockScreen;
                if (S.Wallpapers.setWallpaperAllDesktops(args[1])) {
                    if (!root.shows(args[1]))
                        root.waitForWindows();
                } else if (root.shows(args[1])) {
                    // waku refuses until Windows lists the desktops, which it doesn't on a new account.
                    // The agent set the only desktop, so this just adds the lock screen.
                    S.Wallpapers.setWallpaper(args[1]);
                }
            } else if (args[0] === "confirm-wallpaper") {
                S.Wallpapers.refresh();
                // waku only logs a failed lock screen change.
                root.report(root.includesLockScreen ? "Wallpaper applied. Check the lock screen in Windows Settings." : root.lockScreenError ? "Wallpaper applied. Lock screen unchanged: " + root.lockScreenError : "Wallpaper applied.");
                root.offersLockScreenSettings = root.includesLockScreen || root.lockScreenError !== "";
                root.applied(root.applying);
            } else if (args[0] === "revert") {
                S.Wallpapers.refresh();
                if (!root.restoreFailed || args[1] === "lock-screen")
                    root.report(args[1] === "lock-screen" ? "Lock screen restored." : "Original wallpaper restored.");
            }
            Qt.callLater(root.next);
        }
    }
}
