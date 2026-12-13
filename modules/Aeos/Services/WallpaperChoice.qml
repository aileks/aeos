pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings
import "../Settings/settings.js" as Settings

QtObject {
    id: root
    readonly property var look: Preferences.current?.look
    readonly property string selected: look && Object.prototype.hasOwnProperty.call(look.wallpapers, look.theme) ? look.wallpapers[look.theme] : ""
    readonly property bool busy: agent.running || picker.running
    property string message: ""
    property var answer: null
    property string pending: ""
    property int desktop: -1
    readonly property bool supported: S.Wallpapers.available && S.VirtualDesktops.available
    function choose(path: string): void {
        if (!Settings.localImage(path)) {
            message = "Choose a local JPG, PNG, BMP, or WebP image.";
            return;
        }
        const paths = Object.assign({}, look.wallpapers);
        paths[look.theme] = path.replace(/\\/g, "/");
        Preferences.change("look", {
            wallpapers: paths
        });
        message = "";
    }
    function browse(): void {
        picker.running = true;
    }
    function run(args: var): void {
        if (!Preferences.installed || agent.running)
            return;
        message = "";
        answer = null;
        agent.command = [Preferences.aeosctl].concat(args, ["--json"]);
        agent.running = true;
    }
    function apply(): void {
        if (!supported || !selected || busy)
            return;
        desktop = S.VirtualDesktops.current;
        pending = selected;
        run(["prepare-wallpaper", pending]);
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
            if (!reply?.ok) {
                root.message = reply?.error ?? "No response from the Aeos agent.";
                return;
            }
            if (reply.current !== undefined) {
                S.Wallpapers.refresh();
                if (root.supported && root.desktop === S.VirtualDesktops.current && root.pending === root.selected && reply.current.replace(/\\/g, "/") === S.Wallpapers.current.replace(/\\/g, "/")) {
                    S.Wallpapers.setLockScreen = false;
                    S.Wallpapers.setWallpaper(root.pending);
                }
                Qt.callLater(() => root.run(["confirm-wallpaper"]));
                return;
            }
            S.Wallpapers.refresh();
            root.message = command[1] === "revert" ? "No recorded wallpaper change remains." : "Wallpaper applied.";
        }
    }
}
