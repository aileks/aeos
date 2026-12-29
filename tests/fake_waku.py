"""Stand-ins for the waku types Aeos uses, so its own QML files run in Qt without waku.

File views read and write real files in a temporary installation and follow waku 0.13.4's
src/features/quickshell_io/qml/file_view.cpp. Processes never start. A test ends them itself.
"""

import os
import shutil
import tempfile
from pathlib import Path

from PySide6.QtCore import Property, QCoreApplication, QEvent, QObject, QUrl, Slot
from PySide6.QtQml import QmlAnonymous, QmlAttached, QmlElement, QQmlComponent, QQmlEngine
from PySide6.QtQuick import QQuickItem

ROOT = Path(__file__).resolve().parents[1]
VERSION = (ROOT / "installer" / "WAKU_VERSION").read_text(encoding="utf-8").strip()
CACHE = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
SUCCESS, UNKNOWN, FILE_NOT_FOUND, PERMISSION_DENIED = range(4)


def waku_source(name):
    """Returns waku's own QML for a type whose behavior Aeos builds on."""
    return (CACHE / "aeos" / f"waku-{VERSION}" / "waku" / f"{name}.qml").read_text(encoding="utf-8")


WAKU = {
    "FloatingWindow": """
import QtQuick
Item {
    property string name
    property string title
    property size minimumSize
    property color color
    property bool backingWindowVisible
    property var screen: null
    readonly property Item contentItem: Item {}
    function show(): void { backingWindowVisible = true; visible = true; }
    function hide(): void { visible = false; }
}
""",
    "PersistentProperties": "import QtQml\nQtObject { property string reloadableId }",
    "ScriptModel": """
import QtQml.Models
ListModel {
    property var values: []
    property string objectProp
    onValuesChanged: {
        clear();
        values.forEach(value => append({ modelData: value }));
    }
}
""",
    "PanelWindow": """
import QtQuick
QtObject {
    id: root
    default property alias data: content.data
    readonly property Item contentItem: Item {
        id: content
        width: root.implicitWidth
        height: root.implicitHeight
    }
    component Anchors: QtObject {
        property bool top
        property bool right
    }
    component Margins: QtObject {
        property real top
        property real right
    }
    readonly property Anchors anchors: Anchors {}
    readonly property Margins margins: Margins {}
    property int exclusiveZone
    property var screen: null
    property bool visible: true
    property real implicitWidth
    property real implicitHeight
    property color color
    property string name
    property int layer
    property int keyboardFocus
    property bool dismissOnEscape
    property bool dismissOnBlur
    signal shown
    function show(): void { visible = true; }
    function hide(): void { visible = false; }
}
""",
    "WindowThumbnail": "import QtQuick\nItem { property real hwnd; property bool active; property bool available }",
    "ScreenList": "pragma Singleton\nimport QtQml\nQtObject { property var screens: []; property var primary: null }",
    "WlrKeyboardFocus": "import QtQml\nQtObject { enum Mode { None, OnDemand } }",
    "WlrLayer": "import QtQml\nQtObject { enum Layer { Top, Overlay } }",
    # The real one, because HoverHint changes a part of it that waku doesn't document.
    "Tooltip": waku_source("Tooltip"),
    "PopupWindow": waku_source("PopupWindow"),
    "PopupWindowBase": waku_source("PopupWindowBase"),
    "PopupAnchor": """
import QtQuick
QtObject {
    property Item item
    property rect rect
    property bool hasRect
    signal updateRequested
    function placementEdge(edge: int): int { return edge; }
}
""",
    "DockEdge": "import QtQml\nQtObject { enum Edge { None } }",
    "PopupPlacement": """
pragma Singleton
import QtQuick
QtObject {
    function edgeForDock(edge: int): int { return edge; }
    function anchorRect(item: rect, window: rect, vertical: bool): rect { return item; }
    function position(anchor: rect, size: size, screen: rect, edge: int, gap: real, margin: real): point { return Qt.point(200, 200); }
}
""",
    "Theme": """
pragma Singleton
import QtQuick
QtObject {
    property color popupSurface
    property color popupBorder
    property color text
    property string fontFamily
    property int padding
    property int popupGap
    property int popupRadius
    property int popupBorderWidth
    property int popupFadeMs
}
""",
}
SERVICES = {
    "FileViewError": """
import QtQml
QtObject { enum Error { Success, Unknown, FileNotFound, PermissionDenied, NotAFile } }
""",
    "FileView": """
import QtQml
QtObject {
    id: root
    property string path
    property bool blockLoading
    property bool blockAllReads
    property bool blockWrites
    property bool watchChanges
    property bool printErrors: true
    property bool atomicWrites: true
    property string fileText
    property bool complete
    signal loaded
    signal loadFailed(int error)
    signal saved
    signal saveFailed(int error)
    signal fileChanged

    function text(): string { return fileText; }
    function read(): void {
        const result = host.read(path);
        if (result.error) {
            loadFailed(result.error);
            return;
        }
        fileText = result.text;
        loaded();
    }
    function readPath(): void {
        if (!complete || !path)
            return;
        if (blockLoading || blockAllReads)
            read();
        else
            Qt.callLater(read);
    }
    function reload(): void {
        if (blockAllReads)
            read();
        else
            Qt.callLater(read);
    }
    function write(): void {
        const error = host.write(path, fileText);
        if (error)
            saveFailed(error);
        else
            saved();
    }
    // Keeps text it couldn't write, as waku does.
    function setText(text: string): void {
        fileText = text;
        if (blockWrites)
            write();
        else
            Qt.callLater(write);
    }
    onPathChanged: readPath()
    Component.onCompleted: {
        complete = true;
        readPath();
    }
}
""",
    "SplitParser": "import QtQml\nQtObject { signal read(string data) }",
    "Process": """
import QtQml
QtObject {
    id: root
    enum ExitStatus { NormalExit, CrashExit }
    property var command: []
    property bool running
    property bool elevated
    property int processId: 42
    property bool stdinEnabled
    property var writes: []
    function write(message: string): void { writes = writes.concat(message); }
    function receive(line: string): void { stdout.read(line); }
    property QtObject stdout
    property string workingDirectory
    signal started
    signal exited(int code, int status)
    onRunningChanged: if (running)
        host.started(root)
    function finish(line: string, code: int): void {
        started();
        if (stdout && line)
            stdout.read(line);
        running = false;
        exited(code, Process.NormalExit);
    }
    // A program that can't start never reports an exit.
    function failToStart(): void { running = false; }
}
""",
    "Shell": """
pragma Singleton
import QtQml
QtObject { function env(name: string): string { return host.env(name); } }
""",
    "IdleInhibitor": "import QtQml\nQtObject { property bool enabled; property var window }",
    "Network": """
pragma Singleton
import QtQml
QtObject {
    property bool available: true
    property string kind: "ethernet"
    property int connectivity: 1
    property string ipAddress: "172.26.0.1"
    property bool wifiAvailable: true
    property bool wifiEnabled: true
    property bool wifiSwitching
    property bool scanning
    property string wifiSwitchError
    property string ssid: "Office"
    property int signalPercent: 80
    property var networks: []
    signal wifiConnectionFailed(string ssid, string reason)
    signal wifiConnectionSucceeded(string ssid)
    signal updated
    function refreshConnectivity(): void { updated(); }
}
""",
    "Systray": """
pragma Singleton
import QtQml
import QtQml.Models
QtObject {
    property bool available: true
    readonly property ListModel icons: ListModel {}
    Component.onCompleted: icons.append({ id: "localsend", hidden: false, iconUrl: "", tooltip: "LocalSend" })
    function click(id: var, button: int): void {}
    function doubleClick(id: var): void {}
}
""",
    "Notifications": """
pragma Singleton
import QtQml
QtObject {
    property bool available: true
    property int refreshes: 0
    function refresh(): void { refreshes++; }
    function activate(id: int): void {}
    function dismiss(id: int): void {}
}
""",
    "NotificationFeed": """
pragma Singleton
import QtQml
QtObject {
    property bool available: true
    readonly property QtObject notifications: QtObject { property var values: [] }
}
""",
    "AppsService": "pragma Singleton\nimport QtQml\nQtObject { property bool ready }",
    "ControlCenter": "pragma Singleton\nimport QtQml\nQtObject { property bool dndActive }",
    "TaskbarService": "pragma Singleton\nimport QtQml\nQtObject {}",
    "TaskbarModel": """
import QtQml.Models
ListModel {
    property var service
    property var window
    property bool grouping
    property bool showOnlyVisible
    property bool strictFiltering
    property bool monitorExclusive
}
""",
    "WindowControl": """
pragma Singleton
import QtQml
QtObject {
    property real activated
    function activate(hwnd: real): void { activated = hwnd; }
}
""",
    "Cpu": "import QtQml\nQtObject { property int interval }",
    "Memory": "import QtQml\nQtObject { property int interval }",
    "Disks": "import QtQml\nQtObject { property int interval }",
    "Wallpapers": """
pragma Singleton
import QtQml
QtObject {
    property bool available: true
    property string current
    property string imagePath
    property bool setLockScreen
    property var files: []
    function refresh(): void { current = host.wallpaper; }
    function setWallpaperAllDesktops(path: string): bool {
        return host.wallpaperAccepted;
    }
    function setWallpaper(path: string): void { host.setCurrentDesktop(path); }
}
""",
}


QML_IMPORT_NAME = "waku"
QML_IMPORT_MAJOR_VERSION = 1


@QmlAnonymous
class AttachedWindow(QObject):
    window = Property(QObject, lambda self: None, constant=True)


@QmlElement
@QmlAttached(AttachedWindow)
class QsWindow(QObject):
    @staticmethod
    def qmlAttachedProperties(cls, item):
        return AttachedWindow(item)


class Host(QObject):
    """The part of Windows the stand-ins need."""

    def __init__(self, home):
        super().__init__()
        self.home = home
        self.writable = True
        self.writes = []
        self.shown_wallpaper = "C:/old.png"
        self.wallpaper_accepted = True
        self.current_desktop_sets = []
        self.processes = []
        self.commands = []

    wallpaper = Property(str, lambda self: self.shown_wallpaper)
    wallpaperAccepted = Property(bool, lambda self: self.wallpaper_accepted)

    @Slot(str)
    def setCurrentDesktop(self, path):
        self.current_desktop_sets.append(path)

    @Slot(str, result=str)
    def env(self, name):
        return str(self.home if name == "LOCALAPPDATA" else self.home / name)

    @Slot(str, result="QVariant")
    def read(self, path):
        try:
            return {"error": SUCCESS, "text": Path(path).read_text(encoding="utf-8")}
        except FileNotFoundError:
            return {"error": FILE_NOT_FOUND}

    @Slot(str, str, result=int)
    def write(self, path, text):
        self.writes.append(Path(path))
        if not self.writable:
            return PERMISSION_DENIED
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        Path(path).write_text(text, encoding="utf-8", newline="")
        return SUCCESS

    @Slot(QObject)
    def started(self, process):
        self.processes.append(process)
        command = process.property("command")
        self.commands.append(command.toVariant() if hasattr(command, "toVariant") else command)


def find_items(root, name, value):
    """Returns `root` and the items under it with this property value."""
    found = [root] if root.property(name) == value else []
    for child in root.childItems():
        found += find_items(child, name, value)
    return found


def find_item(root, name, value):
    return next(iter(find_items(root, name, value)), None)


class Installation:
    """An installed shell in a temporary folder. Each one has its own QML engine and settings."""

    def __init__(self):
        self.folder = tempfile.TemporaryDirectory()
        home = Path(self.folder.name).resolve()
        self.config_home = home / "Programs" / "aeos"
        shutil.copytree(ROOT / "modules", self.config_home / "modules")
        shutil.copy(ROOT / "defaults.json", self.config_home)
        for uri, types in (("waku", WAKU), ("waku.services", SERVICES)):
            module = home.joinpath("imports", *uri.split("."))
            module.mkdir(parents=True)
            entries = [f"module {uri}"]
            for name, source in types.items():
                source = source.strip()
                (module / f"{name}.qml").write_text(source, encoding="utf-8")
                kind = "singleton " if source.startswith("pragma Singleton") else ""
                entries.append(f"{kind}{name} 1.0 {name}.qml")
            (module / "qmldir").write_text("\n".join(entries) + "\n", encoding="utf-8")
        self.settings = home / "aeos" / "settings.json"
        self.host = Host(home)
        self.engine = QQmlEngine()
        self.engine.rootContext().setContextProperty("host", self.host)
        self.engine.addImportPath(str(home / "imports"))
        self.engine.addImportPath(str(self.config_home / "modules"))
        self.components = []
        self.warnings = []
        self.logged = []
        self.engine.warnings.connect(lambda errors: self.warnings.extend(e.toString() for e in errors))
        self.window = self.create("import QtQuick\nWindow { width: 640; height: 480 }")

    def install_wallpapers(self, themes):
        # Only Dustveil ships in the clone. Use its image for the other previews.
        for theme in themes.values():
            path = self.config_home / "wallpapers" / theme["wallpaper"]
            path.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / "wallpapers/dustveil/dunes.png", path)

    def create(self, source, folder=None):
        component = QQmlComponent(self.engine)
        component.setData(source.encode(), QUrl.fromLocalFile(f"{folder}/test.qml") if folder else QUrl())
        self.components.append(component)  # Deleting it deletes what it created.
        created = component.create()
        if created is None:
            raise RuntimeError(component.errorString())
        if isinstance(created, QQuickItem):
            created.setParentItem(self.window.contentItem())  # Qt hides items without a window.
        return created

    def close(self):
        self.window.deleteLater()
        self.engine.deleteLater()
        QCoreApplication.sendPostedEvents(None, QEvent.Type.DeferredDelete)
        self.folder.cleanup()
