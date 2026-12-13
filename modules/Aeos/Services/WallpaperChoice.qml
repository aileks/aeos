pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings
import "../Settings/settings.js" as Settings

// Sets a wallpaper on every virtual desktop, and the lock screen with lock-screen sync on. The
// agent records the originals first, and the shell sets the image through waku.
QtObject {
    id: root
    readonly property var look: Preferences.current?.look ?? null
    // The image picked on the Wallpaper page, not yet applied.
    property string selected: ""
    readonly property bool busy: agent.running || picker.running
    property string message: ""
    // The last lock-screen revert failed, so Settings > Lock screen has to finish it.
    property bool lockScreenHelp: false
    property var answer: null
    property string pending: ""
    property var queue: []
    readonly property bool supported: S.Wallpapers.available
    function choose(path: string): void {
        if (!Settings.localImage(path)) {
            message = "Choose a local JPG, PNG, BMP, or WebP image.";
            return;
        }
        selected = path.replace(/\\/g, "/");
        message = "";
    }
    function browse(): void {
        picker.running = true;
    }
    // Commands run one after another, so a theme switch can follow a page action.
    function run(args: var): void {
        if (!Preferences.installed)
            return;
        queue = queue.concat([args]);
        if (!agent.running)
            next();
    }
    function next(): void {
        if (queue.length === 0 || agent.running)
            return;
        const args = queue[0];
        queue = queue.slice(1);
        answer = null;
        agent.command = [Preferences.aeosctl].concat(args, ["--json"]);
        agent.running = true;
    }
    function apply(path: string): void {
        if (!supported || !Settings.localImage(path))
            return;
        message = "";
        lockScreenHelp = false;
        pending = path.replace(/\\/g, "/");
        run(["prepare-wallpaper", pending].concat(look?.lockScreenSync ? ["--lock-screen"] : []));
    }
    function restore(): void {
        message = "";
        // A Phase 3 record covers one desktop; a newer one covers them all.
        run(["revert", "all-desktops-wallpaper"]);
        run(["revert", "wallpaper"]);
    }
    function restoreLockScreen(): void {
        message = "";
        lockScreenHelp = false;
        run(["revert", "lock-screen"]);
    }
    readonly property S.Process picker: S.Process {
        command: ["powershell.exe", "-NoProfile", "-NonInteractive", "-STA", "-Command", "[Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); Add-Type -AssemblyName System.Windows.Forms; $picker=New-Object System.Windows.Forms.OpenFileDialog; $picker.Filter='Images|*.jpg;*.jpeg;*.png;*.bmp;*.webp'; if($picker.ShowDialog() -eq 'OK'){$picker.FileName}"]
        stdout: S.SplitParser {
            onRead: line => root.choose(line)
        }
    }
    readonly property S.Process agent: S.Process {
        stdout: S.SplitParser {
            onRead: line => {
                try {
                    root.answer = JSON.parse(line);
                } catch (e) {
                    root.answer = null;
                }
            }
        }
        onExited: {
            const reply = root.answer;
            const args = command.slice(1, -1);
            if (!reply?.ok) {
                root.message = reply?.error ?? "No response from the Aeos agent.";
                root.lockScreenHelp = args[1] === "lock-screen";
            } else if (reply.current !== undefined) {
                // Set the image only if Windows still shows what the agent recorded.
                S.Wallpapers.refresh();
                if (reply.current.replace(/\\/g, "/").toLowerCase() === S.Wallpapers.current.replace(/\\/g, "/").toLowerCase()) {
                    S.Wallpapers.setLockScreen = root.look?.lockScreenSync ?? false;
                    if (!S.Wallpapers.setWallpaperAllDesktops(root.pending))
                        root.message = "Windows refused to set the wallpaper on every desktop.";
                }
                root.queue = [["confirm-wallpaper"]].concat(root.queue);
            } else if (args[0] === "confirm-wallpaper") {
                S.Wallpapers.refresh();
                root.message = "Wallpaper applied.";
            } else if (args[0] === "revert") {
                S.Wallpapers.refresh();
                root.message = args[1] === "lock-screen" ? "Lock screen restored." : "Original wallpaper restored.";
            }
            Qt.callLater(root.next);
        }
    }
}
