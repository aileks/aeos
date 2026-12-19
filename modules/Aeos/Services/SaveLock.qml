pragma Singleton
import QtQuick
import waku.services as S

/**
 * FileView has no cross-process lock. A limited PowerShell child holds a Windows mutex
 * during the synchronous read and write. Only lock and release messages cross stdin.
 */
S.Process {
    id: root
    property var stores: []
    property bool stopping: false
    property bool flushing: false
    stdinEnabled: true
    command: [S.Shell.env("SystemRoot") + "/System32/WindowsPowerShell/v1.0/powershell.exe", "-NoProfile", "-NonInteractive", "-Command", "$ErrorActionPreference='Stop'; $mutex=[Threading.Mutex]::new($false,'Local\\AeosSave-'+[Security.Principal.WindowsIdentity]::GetCurrent().User.Value); while ([Console]::ReadLine() -eq 'lock') { try { if (!$mutex.WaitOne(5000)) { exit 1 } } catch [Threading.AbandonedMutexException] {} try { [Console]::WriteLine('locked'); if ([Console]::ReadLine() -ne 'release') { break } } finally { $mutex.ReleaseMutex() } }"]

    function schedule(store: var): void {
        if (stores.includes(store))
            return;
        stores = stores.concat([store]);
        if (stores.length > 1 || stopping || flushing)
            return;
        idle.stop();
        timeout.restart();
        if (running)
            write("lock\n");
        else
            running = true;
    }

    onStarted: write("lock\n")
    stdout: S.SplitParser {
        onRead: line => {
            if (line.trim() !== "locked" || root.stopping)
                return;
            root.timeout.stop();
            const waiting = root.stores;
            root.stores = [];
            root.flushing = true;
            try {
                for (const store of waiting)
                    store.flush();
            } finally {
                root.write("release\n");
                root.flushing = false;
                if (root.stores.length) {
                    root.timeout.restart();
                    root.write("lock\n");
                } else {
                    root.idle.restart();
                }
            }
        }
    }
    function fail(): void {
        timeout.stop();
        for (const store of stores)
            store.problem = "Could not save " + store.filename + ". Try again.";
        stores = [];
    }
    onExited: {
        if (!stopping) {
            fail();
            return;
        }
        stopping = false;
        if (stores.length) {
            timeout.restart();
            running = true;
        }
    }
    readonly property Timer timeout: Timer {
        interval: 6000
        onTriggered: {
            root.fail();
            root.stopping = root.running;
            root.running = false;
        }
    }
    // Keep the child between keystrokes, then release it while idle.
    readonly property Timer idle: Timer {
        interval: 5000
        onTriggered: {
            root.stopping = true;
            root.write("quit\n");
        }
    }
}
