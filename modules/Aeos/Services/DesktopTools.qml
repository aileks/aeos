pragma Singleton
import QtQuick
import waku.services as S
import Aeos.Settings

/** What Windows' own shortcuts open. They need Explorer's desktop, so the agent asks for these without it. */
QtObject {
    readonly property var targets: ({
            files: "shell:::{52205fd8-5dfb-447d-801a-d0b52f2e83e1}",
            run: "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}",
            snip: "ms-screenclip:"
        })
    readonly property S.Process runDialog: S.Process {
        command: [S.Shell.env("ProgramFiles") + "/aeos/aeos-shell.exe", "run"]
    }

    function open(name: string): bool {
        if (!targets[name])
            return false;
        // Windows opens the shell folder for Run only with Explorer's desktop.
        if (name === "run" && Preferences.installed)
            runDialog.startDetached();
        else
            S.Shell.open(targets[name]);
        return true;
    }
}
