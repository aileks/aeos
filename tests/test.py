"""Run the shell logic in Qt without starting waku."""

import json
import os
import re
import subprocess
import sys
import time
import unittest
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PySide6.QtCore import QDateTime, QEvent, QLocale, QMetaObject, QPoint, QPointF, Qt, QtMsgType, QUrl, qFormatLogMessage, qInstallMessageHandler
from PySide6.QtGui import QGuiApplication, QWindow
from PySide6.QtQml import QQmlComponent, QQmlEngine, QQmlProperty
from PySide6.QtTest import QTest

from fake_waku import PERMISSION_DENIED, Installation, find_item, find_items

ROOT = Path(__file__).resolve().parents[1]
os.environ["QT_QPA_PLATFORM"] = "offscreen"
os.environ.setdefault("QT_QPA_FONTDIR", str(Path(os.environ["WINDIR"]) / "Fonts"))
os.environ["QT_FORCE_STDERR_LOGGING"] = "1"
app = QGuiApplication([])
engine = QQmlEngine()
component = QQmlComponent(engine)
component.setData(b"""
import QtQml
import "modules/Aeos/Overlays/calculator.js" as Calculator
import "modules/Aeos/Overlays/credits.js" as Credits
import "modules/Aeos/Services/weather.js" as Weather
import "modules/Aeos/Services/periods.js" as Periods
import "modules/Aeos/Services/updates.js" as Updates
import "modules/Aeos/Services/agenda.js" as Agenda
import "modules/Aeos/Settings/settings.js" as Settings
import "modules/Aeos/Settings/formats.js" as Formats
import "modules/Aeos/Theme/themes.js" as Themes
import "modules/Aeos/Bar/calendar.js" as Calendar
import "modules/Aeos/Bar/layouts.js" as Layouts
import "modules/Aeos/Overlays/launcher.js" as Launcher
import "modules/Aeos/Overlays/windowsTools.js" as WindowsTools
import "modules/Aeos/Overlays/notifications.js" as Notifications
import "modules/Aeos/Overlays/switcher.js" as Switcher
import "modules/Aeos/Overlays/overview.js" as Overview
import "modules/Aeos/Bar/workspaces.js" as Workspaces
import "modules/Aeos/Settings/bindings.js" as Bindings
import "modules/Aeos/Services/steam.js" as Steam
import "modules/Aeos/Services/shortcuts.js" as Shortcuts

QtObject {
    function credits(): string {
        return JSON.stringify([Credits.software, Credits.themes]);
    }
    function queuedUpdate(): string {
        const queued = [{id: 2, title: "old"}, {id: 1}];
        const message = {id: 2, aumid: "Signal", summary: "new", body: "updated"};
        const next = Notifications.update([2, 1], queued, [message], ["Signal"]).queue;
        const same = Notifications.update([2], next, [message], ["Signal"]).queue;
        return [next[0].title, next[0].body, next[0] === same[0]].join("|");
    }
    function notifications(previous: string, queued: string, messages: string, enabled: bool): string {
        const queue = JSON.parse(queued).map(id => ({id}));
        const items = JSON.parse(messages).map(id => ({
            id, aumid: id === 4 ? "Windows" : "Signal", time: new Date(0)
        }));
        const result = Notifications.update(JSON.parse(previous), queue, items, enabled ? ["signal"] : []);
        return JSON.stringify([result.ids, result.queue.map(entry => entry.id)]);
    }
    function sample(locale: string, dateFormat: string, timeFormat: string): string {
        const region = Qt.locale(locale);
        const day = Formats.date(new Date(2028, 1, 29), region, dateFormat, Locale.ShortFormat);
        const pattern = Formats.timePattern(region, timeFormat);
        const time = Formats.wallTime("14:30", region, pattern);
        return [day, time, Formats.parseTime(time, region, pattern), Formats.notificationDate("29 Feb", region, dateFormat)].join("|");
    }
    function parseTime(value: string): string {
        return Formats.parseTime(value, Qt.locale("en_US"), "h:mm AP") ?? "invalid";
    }
    function calculate(query: string): string { return Calculator.calculate(query) ?? ""; }
    function forecast(response: string): string {
        try { return JSON.stringify(Weather.forecast(JSON.parse(response))); }
        catch (error) { return "invalid"; }
    }
    function recover(state: string, now: double): string {
        const current = JSON.parse(state);
        if (!Periods.valid(current)) return "invalid";
        return JSON.stringify(Periods.expired(current, now) ? Periods.advance(current, 4) : current);
    }
    function retryHours(failures: int): double { return Updates.retryDelay(failures) / Updates.hour; }
    function isDue(checked: double, now: double): bool { return Updates.isDue(checked, "daily", now * 1000); }
    function sortedTasks(tasks: string, filter: string): string {
        const list = JSON.parse(tasks);
        return Agenda.validTasks(list) ? Agenda.visibleTasks(list, filter).map(t => t.id).join(",") : "invalid";
    }
    function dayTasks(tasks: string, day: string): string {
        return Agenda.dayTasks(JSON.parse(tasks), day).map(t => t.id).join(",");
    }
    function taskDates(tasks: string): string {
        return Array.from(Agenda.taskDates(JSON.parse(tasks))).join(",");
    }
    function verb(change: string): string {
        return WindowsTools.verb(JSON.parse(change));
    }
    function unchangedNotifications(): bool {
        const queue = [];
        const items = [{ id: 2, aumid: "Signal" }, { id: 1, aumid: "Signal" }];
        return Notifications.update([2, 1], queue, items, ["Signal"]).queue === queue;
    }
    function resolve(base: string, overrides: string): string {
        try {
            return JSON.stringify(Settings.resolve(JSON.parse(base), JSON.parse(overrides)));
        } catch (error) {
            return String(error);
        }
    }
    function selected(): string {
        return Settings.widgets(["clock", "missing", "tasks", "apps", "toString"], ["apps"]).join(",");
    }
    function edit(name: string, target: string, args: string): string {
        return JSON.stringify(Settings[name](JSON.parse(target), ...JSON.parse(args)));
    }
    function palette(id: string, custom: string): string {
        return JSON.stringify(Themes.palette(id, JSON.parse(custom)));
    }
    function themeSync(id: string, custom: string): string {
        const theme = Themes.builtIn(id, JSON.parse(custom));
        return JSON.stringify({ light: theme.light, wallpaper: theme.wallpaper });
    }
    function builtInThemes(): string {
        return JSON.stringify(Themes.themes);
    }
    function withSection(overrides: string, section: string, changes: string): string {
        return JSON.stringify(Settings.withSection(JSON.parse(overrides), section, JSON.parse(changes)));
    }
    function screens(current: var, choice: string): string {
        return Settings.toggleScreen(current, choice).join(",");
    }
    function isoWeek(year: int, month: int, day: int): int {
        return Calendar.isoWeek(new Date(year, month, day));
    }
    function monthWeeks(year: int, month: int, firstDay: int): string {
        return JSON.stringify(Calendar.monthWeeks(year, month, firstDay));
    }
    function dayProgress(year: int, month: int, day: int, hour: int, minute: int): real {
        return Calendar.dayProgress(new Date(year, month, day, hour, minute));
    }
    function greeting(hour: int, name: string): string {
        return Calendar.greeting(hour, name);
    }
    function layoutName(id: string): string {
        return Layouts.layoutName(id);
    }
    function layoutShortName(id: string): string {
        return Layouts.layoutShortName(id);
    }
    function layouts(): string {
        return JSON.stringify(Layouts.layouts.map(layout => [layout.id, layout.name]));
    }
    function steamGame(fileName: string, text: string): string {
        return JSON.stringify(Steam.game(fileName, text));
    }
    function missedApps(paths: var): string {
        return JSON.stringify(Shortcuts.missedApps(paths).map(entry => [entry.name, entry.target]));
    }
    function extraMatches(games: var, apps: var, query: string): string {
        return Launcher.extras(games.map(name => ({ name: name })), apps.map(name => ({ name: name })), query).map(entry => entry.name).join(",");
    }
    function parseRun(text: string): string {
        return JSON.stringify(Launcher.parseRun(text));
    }
    function entryNames(apps: var, query: string): string {
        return Launcher.entries(apps.map(name => ({ name: name })), query).map(entry => entry.name).join(",");
    }
    function canRunAsAdmin(entry: string): bool {
        return Launcher.canRunAsAdmin(JSON.parse(entry));
    }
    function revertFailure(reply: string): string {
        return WindowsTools.revertFailure(JSON.parse(reply));
    }
    function windowsSetting(change: string): string {
        const setting = JSON.parse(change);
        return [WindowsTools.state(setting, true), WindowsTools.action(setting, true)].join("|");
    }
    function switcherOrder(history: var, windows: var): string {
        return Switcher.order(history, windows.map(hwnd => ({ hwnd: hwnd }))).map(window => window.hwnd).join(",");
    }
    function remember(history: var, hwnd: double): string {
        return Switcher.remember(history, hwnd).join(",");
    }
    function switcherStep(index: int, count: int, delta: int): int {
        return Switcher.step(index, count, delta);
    }
    function spaces(lists: var): var {
        return lists.map((list, index) => ({ number: index + 1, windows: list.map(hwnd => ({ hwnd: hwnd, title: "t" + hwnd })) }));
    }
    function overviewEntries(lists: var, listed: var): string {
        return Overview.entries(spaces(lists), listed.map(hwnd => ({ hwnd: hwnd, title: "w" + hwnd, icon: "i" })))
            .map(entry => entry.workspace + ":" + (entry.window ? entry.window.hwnd + entry.window.title : "-")).join(",");
    }
    function belongsTo(window: string, app: string): bool {
        return Switcher.belongsTo(JSON.parse(window), JSON.parse(app));
    }
    function selection(lists: var, moved: var, focused: double, active: int): int {
        const entry = moved.length ? { workspace: moved[0], window: moved[1] ? { hwnd: moved[1] } : null } : null;
        return Overview.selection(Overview.entries(spaces(lists), []), entry, focused, active);
    }
    function workspaceStep(lists: var, index: int, delta: int): int {
        return Overview.workspaceStep(Overview.entries(spaces(lists), []), index, delta, lists.length);
    }
    function merged(listed: var, managed: var): string {
        return Switcher.merge(listed.map(hwnd => ({ hwnd: hwnd, title: "", icon: "i" })), managed.map(hwnd => ({ hwnd: hwnd, title: "" })))
            .map(window => window.hwnd + window.icon).join(",");
    }
    function pills(lists: var, active: int): string {
        return Workspaces.pills({ active: active, workspaces: spaces(lists) }).map(pill => pill.number + (pill.active ? "*" : "")).join(",");
    }
    function wheelTarget(lists: var, active: int, delta: int): int {
        return Workspaces.wheelTarget({ active: active, workspaces: spaces(lists) }, delta);
    }
    function shortcutRows(category: string, query: string): string {
        const actions = [
            { id: "close", category: "windows", action: "Close window", keys: "Win+Q", default: "Win+Q" },
            { id: "workspace-2", category: "workspaces", action: "Go to workspace 2", keys: "Win+2", default: "Win+2" },
            { id: "notes", category: "apps", action: "Run app or command", keys: null, default: null }
        ];
        return Bindings.rows(Bindings.withNames(actions, { notes: { name: "Notes" } }), category, query).map(action => action.id).join(",");
    }
    function shortcutOverview(query: string): string {
        const actions = [
            { id: "workspace-2", category: "workspaces", action: "Go to workspace 2", keys: "Win+2", default: "Win+2" },
            { id: "close", category: "windows", action: "Close window", keys: null, default: "Win+Q" },
            { id: "keyboard-shortcuts", category: "panels", action: "Toggle keyboard shortcuts", keys: "Win+Shift+Slash", default: "Win+Shift+Slash" },
            { id: "notes", category: "apps", action: "Run app or command", keys: "Alt+[", default: null }
        ];
        const extras = [{ keys: "Caps Lock", action: "send Escape" }];
        return Bindings.overview(Bindings.withNames(actions, { notes: { name: "Notes" } }), extras, query).map(row => row.heading ?? row.name + " " + row.keys.join(" ")).join("|");
    }
    function withShortcut(bindings: string, keys: var): string {
        return JSON.stringify(Bindings.withShortcut(JSON.parse(bindings), { id: "close", default: "Win+Q" }, keys));
    }
    function withRule(rules: string, index: int, rule: string): string {
        return JSON.stringify(Settings.withRule(JSON.parse(rules), index, JSON.parse(rule)));
    }
    function shellActionId(name: string, taken: var): string {
        return Settings.shellActionId(name, taken);
    }
    function usedBy(keys: var, id: string): string {
        const actions = [{ id: "close", action: "Close window", keys: "Win+Shift+Q" }, { id: "notes", name: "Notes", keys: "Win+Q" }, { keys: "Win+X", action: "opens the power user menu" }];
        return Bindings.usedBy(actions, keys, id)?.name ?? Bindings.usedBy(actions, keys, id)?.action ?? "";
    }
    function retiredLayout(layout: string): string {
        return Settings.retiredLayout({ layout: layout });
    }
    function matchesSearch(query: string, texts: var): bool {
        return Settings.matchesSearch(query, texts);
    }
}
""", QUrl.fromLocalFile(str(ROOT / "Test.qml")))
if not component.isReady():
    raise RuntimeError(component.errorString())
logic = component.create()
defaults = (ROOT / "defaults.json").read_text(encoding="utf-8")


class NotificationTests(unittest.TestCase):
    def test_a_refresh_without_news_keeps_the_queue(self):
        self.assertTrue(logic.unchangedNotifications())

    def test_history_bursts_removal_and_quiet_mode(self):
        self.assertEqual(logic.queuedUpdate(), "new|updated|true")

        def update(previous, queue, messages, enabled=True):
            return json.loads(logic.notifications(
                json.dumps(previous), json.dumps(queue), json.dumps(messages), enabled
            ))

        self.assertEqual(update(None, [], [2, 1]), [[2, 1], []])
        ids, queue = update([1], [], [4, 3, 2, 1])
        self.assertEqual(queue, [2, 3])
        self.assertEqual(update(ids, queue, [3, 1]), [[3, 1], [3]])
        self.assertEqual(update(ids, [3], ids), [ids, [3]])
        ids, queue = update(ids, queue, [5, 3], False)
        self.assertEqual(update(ids, queue, [5, 3]), [[5, 3], []])


class WindowsSettingTests(unittest.TestCase):
    def test_aeos_only_restores_what_it_changed(self):
        for change, verb in (
            ({"change": "focus-raise", "applied": False, "recorded": False}, "apply"),
            ({"change": "focus-raise", "applied": True, "recorded": True}, "revert"),
            ({"change": "focus-raise", "applied": False, "recorded": True}, "revert"),
            ({"change": "focus-raise", "applied": True, "recorded": False}, ""),
            ({"change": "focus-raise", "applied": False, "recorded": False, "unavailable": "Not installed"}, ""),
            ({"change": "focus-delay", "applied": False, "recorded": False}, ""),
            ({"change": "focus-delay", "applied": True, "recorded": True}, "revert"),
        ):
            self.assertEqual(logic.verb(json.dumps(change)), verb, change)


class SettingsTests(unittest.TestCase):
    def resolved(self, overrides):
        defaults = (Path(__file__).resolve().parents[1] / "defaults.json").read_text(encoding="utf-8")
        return json.loads(logic.resolve(defaults, json.dumps(overrides)))

    def test_a_repeated_widget_shows_once(self):
        bar = self.resolved({"bar": {"start": ["clock", "tasks", "clock"], "center": ["clock"], "end": ["tasks", "power"]}})["bar"]
        self.assertEqual([bar["start"], bar["center"], bar["end"]], [["clock", "tasks"], [], ["power"]])

    def test_the_split_stays_in_the_range_the_agent_applies(self):
        for saved, applied in ((0.01, 0.1), (0.3, 0.3), (0.99, 0.9)):
            self.assertEqual(self.resolved({"tiling": {"ratio": saved}})["tiling"]["ratio"], applied)

    def test_a_failed_revert_all_says_what_failed(self):
        for reply in ("null", '{"ok":false}', '{"ok":false,"failed":[]}'):
            self.assertEqual(logic.revertFailure(reply), "Revert all failed. Check the Aeos agent and try again.")
        for error in ("Agent unavailable", "Window recovery failed: access denied\nWindows settings recovery failed: unreadable journal"):
            reply = json.dumps({"ok": False, "error": error})
            self.assertEqual(logic.revertFailure(reply), error)
        failed = [
            {"change": "edge-arrange", "error": "Windows did not retain the change"},
            {"change": "accent-color", "error": "Windows did not retain the change"},
        ]
        reply = json.dumps({"ok": False, "error": "raw", "windowError": "access denied", "failed": failed})
        self.assertEqual(
            logic.revertFailure(reply),
            "Window recovery failed: access denied\nCouldn't restore:\n"
            "Snap at screen edges: Windows did not retain the change\n"
            "Sync accent color: Windows did not retain the change",
        )

    def test_windows_buttons_describe_the_feature_not_the_override(self):
        for name, initial, applied in [
            ("web-search", "Enabled|Disable", "Disabled|Enable"),
            ("classic-menu", "Disabled|Enable", "Enabled|Disable"),
            ("automatic-sign-in", "Disabled|Set up", "Enabled|Disable"),
            ("focus-raise", "Disabled|Enable", "Enabled|Disable"),
        ]:
            for active, expected in [(False, initial), (True, applied)]:
                change = {"change": name, "applied": active, "recorded": active}
                self.assertEqual(logic.windowsSetting(json.dumps(change)), expected, name)
        removal = {"change": "widgets-app", "confirm": True, "applied": False, "recorded": False}
        self.assertEqual(logic.windowsSetting(json.dumps(removal)), "Installed|Remove")
        removal.update(applied=True, recorded=True)
        self.assertEqual(logic.windowsSetting(json.dumps(removal)), "Removed|Restore")
        self.assertEqual(logic.windowsSetting(json.dumps(dict(removal, applied=False))), "Changed|Restore")
        delay = {"change": "focus-delay", "applied": True, "recorded": True, "value": 300}
        self.assertEqual(logic.windowsSetting(json.dumps(delay)).split("|")[1], "Restore")

    def test_nested_overrides_replace_arrays_and_keep_defaults(self):
        changes = {"bar": {"start": ["clock"], "end": []}, "tiling": {"gap": 0}}
        actual = json.loads(logic.resolve(defaults, json.dumps(changes)))
        self.assertEqual(actual["bar"]["start"], ["clock"])
        self.assertEqual(actual["bar"]["end"], [])
        self.assertEqual(actual["bar"]["center"], ["apps"])
        self.assertEqual(actual["tiling"]["gap"], 0)
        self.assertEqual(json.loads(logic.resolve(defaults, "{}")), json.loads(defaults))

    def test_unknown_settings_are_ignored(self):
        actual = self.resolved({"newer": {"a": 1}, "toString": 1, "tiling": {"gap": 3, "newer": True}, "look": {"wallpapers": {}}})
        expected = json.loads(defaults)
        expected["tiling"]["gap"] = 3
        self.assertEqual(actual, expected)

    def test_invalid_settings_are_rejected(self):
        for invalid in ('{', 'null', '{"bar":{"end":true}}', '{"keys":{"modifier":"win\\\\ncmd"}}',
                        '{"tiling":{"rules":[{"action":"ignore"}]}}'):
            with self.subTest(invalid=invalid):
                self.assertIn("Error", logic.resolve(defaults, invalid))

    def test_timer_and_update_settings_have_limits(self):
        for section, name, good, bad in (("timer", "focus", 1440, 1441), ("updates", "mode", "download", "always")):
            self.assertEqual(self.resolved({section: {name: good}})[section][name], good)
            self.assertIn("Error", logic.resolve(defaults, json.dumps({section: {name: bad}})))

    def test_disabled_and_unknown_widgets_skip_but_planned_widgets_stay(self):
        self.assertEqual(logic.selected(), "clock,tasks")

    def test_dashboard(self):
        changed = {"dashboard": {"cards": ["clock", "profile"], "hidden": ["media"]}}
        actual = json.loads(logic.resolve(defaults, json.dumps(changed)))["dashboard"]
        self.assertEqual(actual["cards"][:2], ["clock", "profile"])
        self.assertCountEqual(actual["cards"], json.loads(defaults)["dashboard"]["cards"])
        self.assertEqual(actual["hidden"], ["media"])
        self.assertIn("Error", logic.resolve(defaults, '{"dashboard":{"cards":["clock","clock"]}}'))

    def test_date_formats(self):
        custom = json.loads(logic.resolve(defaults, '{"look":{"dateFormat":"dd/MM/yyyy"}}'))
        self.assertEqual(custom["look"]["dateFormat"], "dd/MM/yyyy")
        self.assertIn("Error", logic.resolve(defaults, '{"look":{"dateFormat":"nonsense"}}'))
        self.assertIn("Error", logic.resolve(defaults, '{"look":{"timeFormat":"nonsense"}}'))

    def test_system_formats_and_independent_overrides(self):
        self.assertEqual(logic.sample("en_GB", "auto", "auto"), "29/02/2028|14:30|14:30|29/02")
        self.assertEqual(logic.sample("en_US", "auto", "auto").replace("\u202f", " "),
                         "2/29/28|2:30 PM|14:30|2/29")
        self.assertEqual(logic.sample("en_US", "dd.MM.yyyy", "HH:mm"), "29.02.2028|14:30|14:30|29.02")
        self.assertEqual(logic.sample("en_GB", "yyyy-MM-dd", "h:mm AP"), "2028-02-29|2:30 PM|14:30|02-29")
        for name in ("zh_TW", "fr_CA", "ar_EG"):
            self.assertEqual(logic.sample(name, "auto", "auto").split("|")[2], "14:30")

    def test_due_time_input(self):
        for value, expected in (("", ""), ("12:05 am", "00:05"), ("12:30 PM", "12:30"),
                                ("7:30pm", "19:30"), ("23:59", "23:59"), ("24:00", "invalid"),
                                ("1:99 AM", "invalid"), ("13:00 PM", "invalid")):
            with self.subTest(value=value):
                self.assertEqual(logic.parseTime(value), expected)

    def test_look_settings(self):
        custom = {"look": {"theme": "mine", "customThemes": {"mine": {"base": "dracula", "colors": {"accent": "#123abc"}}}}}
        self.assertEqual(json.loads(logic.resolve(defaults, json.dumps(custom)))["look"]["theme"], "mine")
        for look in ({"theme": "missing"}, {"font": " "}, {"fontSize": 9}, {"fontSize": 19}, {"fontSize": 13.5}, {"motion": "yes"},
                     {"customThemes": {"dracula": {"base": "dracula", "colors": {}}}},
                     {"customThemes": {"mine": {"base": "missing", "colors": {}}}},
                     {"customThemes": {"mine": {"base": "dracula", "colors": {"glow": "#123abc"}}}},
                     {"customThemes": {"mine": {"base": "dracula", "colors": {"accent": "red"}}}}):
            with self.subTest(look=look):
                self.assertIn("Error", logic.resolve(defaults, json.dumps({"look": look})))

    def test_media_scroll_setting(self):
        hover = json.dumps({"bar": {"mediaScroll": "hover"}})
        self.assertEqual(json.loads(logic.resolve(defaults, hover))["bar"]["mediaScroll"], "hover")
        self.assertIn("Error", logic.resolve(defaults, json.dumps({"bar": {"mediaScroll": "never"}})))

    def test_bar_edits(self):
        bar = json.dumps({"start": ["clock", "tray"], "center": [], "end": ["power"], "disabled": ["tray"]})

        def move(*args):
            return json.loads(logic.edit("moveWidget", bar, json.dumps(args)))

        groups = json.loads(logic.edit("widgetGroups", bar, "[]"))
        self.assertEqual((groups["start"], groups["center"], groups["end"]), (["clock"], [], ["power"]))
        self.assertIn("tray", groups["hidden"])
        self.assertNotIn("clock", groups["hidden"])
        self.assertEqual(move("power", "start", "clock"),
                         {"disabled": ["tray"], "start": ["power", "clock", "tray"], "center": [], "end": []})
        self.assertEqual(move("clock", "start", "")["start"], ["tray", "clock"])
        self.assertEqual(move("clock", "start", "clock")["start"], ["clock", "tray"])
        self.assertEqual(move("tray", "end", ""), {"disabled": [], "start": ["clock"], "center": [], "end": ["power", "tray"]})
        self.assertEqual(move("clock", "hidden", ""), {"disabled": ["tray"], "start": ["tray"], "center": [], "end": ["power"]})

    def test_card_edits(self):
        dashboard = json.dumps({"cards": ["clock", "media", "usage"], "hidden": ["media"]})

        def move(*args):
            return json.loads(logic.edit("moveCard", dashboard, json.dumps(args)))

        self.assertEqual(move("usage", "shown", "clock"), {"cards": ["usage", "clock", "media"], "hidden": ["media"]})
        self.assertEqual(move("clock", "hidden", ""), {"cards": ["clock", "media", "usage"], "hidden": ["media", "clock"]})
        self.assertEqual(move("media", "shown", ""), {"cards": ["clock", "usage", "media"], "hidden": []})

    def test_custom_theme_colors_lay_over_base(self):
        custom = json.dumps({"mine": {"base": "dracula", "colors": {"accent": "#123abc"}}})
        dracula = json.loads(logic.palette("dracula", "{}"))
        mine = json.loads(logic.palette("mine", custom))
        self.assertEqual(mine, {**dracula, "accent": "#123abc"})
        self.assertEqual(json.loads(logic.palette("missing", custom)), json.loads(logic.palette("dustveil", "{}")))

    def test_installer_offers_every_built_in_theme_in_order(self):
        script = (ROOT / "installer" / "aeos.iss").read_text(encoding="utf-8")
        body = script.split("function ThemeId(")[1].split("\nend;")[0]
        offered = re.findall(r"\d+: Result := '([a-z-]+)';", body)
        self.assertEqual(offered, list(json.loads(logic.builtInThemes())))
        self.assertIn(f"ThemeCount = {len(offered)};", script)

    def test_installer_offers_every_layout_in_order(self):
        script = (ROOT / "installer" / "aeos.iss").read_text(encoding="utf-8")
        ids = re.findall(r"\d+: Result := '(\w+)';", script.split("function LayoutId(")[1].split("\nend;")[0])
        names = re.findall(r"\d+: Result := '([^']+)';", script.split("function LayoutName(")[1].split("\nend;")[0])
        self.assertEqual([list(pair) for pair in zip(ids, names)], json.loads(logic.layouts()))
        self.assertIn(f"LayoutCount = {len(ids)};", script)

    def test_every_theme_has_a_mode_and_a_bundled_wallpaper(self):
        for theme_id, theme in json.loads(logic.builtInThemes()).items():
            with self.subTest(theme=theme_id):
                self.assertIsInstance(theme["light"], bool)
                self.assertRegex(theme["wallpaper"], r"^[a-z-]+/[a-z-]+\.png$")
        custom = json.dumps({"mine": {"base": "gruvbox-light", "colors": {}}})
        self.assertEqual(json.loads(logic.themeSync("mine", custom)),
                         {"light": True, "wallpaper": "gruvbox/gruvbox-light.png"})

    def test_old_per_theme_wallpapers_still_load_and_are_dropped_on_write(self):
        old = {"look": {"theme": "dracula", "wallpapers": {"dracula": "C:/a.png"}}}
        self.assertEqual(json.loads(logic.resolve(defaults, json.dumps(old)))["look"]["theme"], "dracula")
        self.assertEqual(json.loads(logic.withSection(json.dumps(old), "look", json.dumps({"motion": False}))),
                         {"look": {"theme": "dracula", "motion": False}})

    def test_screens(self):
        self.assertEqual(logic.screens(["all"], "DISPLAY1"), "DISPLAY1")
        self.assertEqual(logic.screens(["DISPLAY1"], "DISPLAY2"), "DISPLAY1,DISPLAY2")
        self.assertEqual(logic.screens(["DISPLAY1"], "DISPLAY1"), "all")
        self.assertEqual(logic.screens(["DISPLAY1"], "primary"), "primary")


class InstalledShellTests(unittest.TestCase):
    """An installed shell with a real settings file and stand-ins for waku."""

    def setUp(self):
        self.shell = Installation()
        self.previous_handler = qInstallMessageHandler(self.qt_message)
        self.addCleanup(qInstallMessageHandler, self.previous_handler)
        self.addCleanup(self.shell.close)
        self.settings = self.shell.create("""
            import QtQml
            import Aeos.Settings
            QtObject {
                readonly property string error: Preferences.saveError
                readonly property string current: JSON.stringify(Preferences.current)
                function change(section: string, changes: string): bool {
                    return Preferences.change(section, JSON.parse(changes));
                }
                /** Saves a setting's own value, or a whole section without a name. */
                function fail(section: string, name: string): void {
                    if (name)
                        Preferences.change(section, { [name]: Preferences.current[section][name] });
                    else
                        Preferences.update(previous => previous, section);
                }
            }
        """)
        app.processEvents()

    def qt_message(self, kind, context, message):
        if kind == QtMsgType.QtWarningMsg:
            if context.category == "default" and message == "This plugin does not support raise()":
                return
            if (not self.shell.host.writable and context.category == "qml"
                    and message == f"Cannot save Aeos settings: {PERMISSION_DENIED}"
                    and Path(QUrl(context.file).toLocalFile()) == self.shell.config_home / "modules/Aeos/Settings/Preferences.qml"):
                return
            # Many tests make a request fail, and the shell logs that.
            if message.startswith(("aeosctl ", "aeos-update ")) and context.file.endswith("/AgentProcess.qml"):
                self.shell.logged.append(message)
                return
        if self.previous_handler:
            self.previous_handler(kind, context, message)
        else:
            print(qFormatLogMessage(kind, context, message), file=sys.stderr)

    def tearDown(self):
        app.processEvents()
        self.assertEqual(self.shell.warnings, [])

    def current(self):
        return json.loads(self.settings.property("current"))

    def saved(self):
        return json.loads(self.shell.settings.read_text(encoding="utf-8"))


class DayNoteTests(InstalledShellTests):
    def setUp(self):
        super().setUp()
        self.path = self.shell.settings.parent / "notes.json"
        self.path.parent.mkdir(exist_ok=True)
        self.notes = self.shell.create("""
            import QtQml
            import Aeos.Services
            QtObject {
                function edit(day: string, text: string): void { Agenda.editNote(day, text); }
                function select(day: string): void { Agenda.select(day); }
                function reload(): void { Agenda.notes.reload(); }
                readonly property bool pending: Agenda.hasDrafts
            }
        """)

    def test_autosave_waits_for_inactivity_and_merges_by_day(self):
        self.notes.edit("2026-12-01", "first")
        QTest.qWait(1100)
        self.notes.edit("2026-12-01", "updated")
        self.notes.select("2026-12-02")
        self.notes.edit("2026-12-02", "")
        self.notes.select("2026-12-03")
        self.path.write_text('{"2026-12-01":"old","2026-12-02":"removed","2026-12-03":"other"}')
        QTest.qWait(1100)
        self.assertNotIn(self.path, self.shell.host.writes)
        QTest.qWait(1100)
        self.assertEqual(self.shell.host.writes.count(self.path), 1)
        self.assertEqual(json.loads(self.path.read_text()), {"2026-12-01": "updated", "2026-12-03": "other"})

    def test_save_keeps_the_draft_until_the_file_can_be_written(self):
        page = self.shell.create("import Aeos.Overlays\nCalendarPage { width: 900; height: 640 }")
        self.shell.window.show()
        app.processEvents()
        self.notes.select("2026-12-01")
        editor = find_item(page, "placeholderText", "Day note")
        editor.forceActiveFocus()
        QTest.keyClick(self.shell.window, Qt.Key.Key_A)
        self.notes.select("2026-12-02")
        self.assertEqual(editor.property("text"), "")
        self.notes.select("2026-12-01")
        self.assertEqual(editor.property("text"), "a")
        save = find_item(page, "text", "Save")
        self.path.write_text("invalid")
        save.clicked.emit()
        self.assertEqual(self.path.read_text(), "invalid")
        self.path.write_text("{}")
        self.notes.reload()
        self.shell.host.writable = False
        save.clicked.emit()
        self.assertTrue(self.notes.property("pending"))
        self.shell.host.writable = True
        save.clicked.emit()
        self.assertEqual(json.loads(self.path.read_text()), {"2026-12-01": "a"})
        self.assertFalse(self.notes.property("pending"))
        QTest.qWait(2100)
        self.assertEqual(self.shell.host.writes.count(self.path), 2)


class WindowsResultTests(InstalledShellTests):
    def test_refresh_keeps_failures_and_skipped_settings_by_name(self):
        agent = self.shell.create("import Aeos.Services\nWindowsStatus {}")
        for command, result, prop, expected in [
            (["revert-all"], {"windowError": "Busy", "failed": [{"change": "edge-arrange", "error": "Access denied"}]},
             "error", "Window recovery failed: Busy\nCouldn't restore:\nSnap at screen edges: Access denied"),
            (["apply", "--group", "window-behavior"], {"skipped": [{"change": "aero-shake", "reason": "Unavailable"}]},
             "skipped", "Skipped:\nAero Shake: Unavailable"),
        ]:
            agent.run(command)
            agent.finish(json.dumps({"ok": False, "error": "Other failures", **result}), 1)
            app.processEvents()
            agent.finish('{"ok":true,"changes":[],"diagnosticDataOff":true}', 0)
            app.processEvents()
            self.assertEqual(agent.property(prop), expected)


class LogsTests(InstalledShellTests):
    def setUp(self):
        super().setUp()
        self.page = self.shell.create("import Aeos.Overlays\nLogsSettings { width: 800 }")
        app.processEvents()

    def requests(self, name):
        return [p for p, c in zip(self.shell.host.processes, self.shell.host.commands) if name in c]

    def test_turning_logging_off_and_on_updates_the_startup_task_and_says_when_it_counts(self):
        notice = "The shell's log stops when you next sign in."
        find_item(self.page, "text", "Detailed").clicked.emit()
        app.processEvents()
        self.assertEqual(self.requests("Startup"), [])
        find_item(self.page, "text", "Disabled").clicked.emit()
        app.processEvents()
        self.assertEqual(self.saved()["logs"]["level"], "disabled")
        self.assertIsNone(find_item(self.page, "text", notice))
        first, = self.requests("Startup")
        # The script reads the setting only once, so a change while it runs needs another run.
        find_item(self.page, "text", "Basic").clicked.emit()
        app.processEvents()
        self.assertIsNone(find_item(self.page, "text", notice))
        first.finish("", 0)
        app.processEvents()
        self.assertEqual(len(self.requests("Startup")), 2)
        self.requests("Startup")[-1].finish("", 1)
        app.processEvents()
        self.assertIsNotNone(find_item(self.page, "text", "Couldn't change the shell's log. Try again."))
        find_item(self.page, "text", "Retry").clicked.emit()
        self.assertEqual(len(self.requests("Startup")), 3)
        self.requests("Startup")[-1].finish("", 0)
        app.processEvents()
        self.assertIsNone(find_item(self.page, "text", "Couldn't change the shell's log. Try again."))
        self.assertFalse(find_item(self.page, "text", "Retry").isVisible())
        find_item(self.page, "text", "Disabled").clicked.emit()
        app.processEvents()
        self.requests("Startup")[-1].finish("", 0)
        app.processEvents()
        self.assertIsNotNone(find_item(self.page, "text", notice))

    def test_saving_the_logs_says_where_they_are(self):
        for reply, shown in (
            ('{"ok": true, "path": "C:/Downloads/aeos-logs.zip"}', "Saved C:/Downloads/aeos-logs.zip"),
            ('{"ok": false, "error": "Disk full"}', "Disk full"),
        ):
            find_item(self.page, "text", "Save logs").clicked.emit()
            self.requests("logs")[-1].finish(reply, 0)
            app.processEvents()
            self.assertIsNotNone(find_item(self.page, "text", shown))

    def test_a_repeated_failure_is_logged_once_without_shortcut_names(self):
        agent = self.shell.create("import Aeos.Settings\nAgentProcess {}")
        for args, error, logged in (
            (["config"], "No agent", ["aeosctl config failed: No agent"]),
            (["config"], "No agent", []),
            (["keys"], "Win+P is used by signal", ["aeosctl keys failed"]),
            (["keys"], None, []),
            (["keys"], "Win+P is used by signal", ["aeosctl keys failed"]),
        ):
            self.shell.logged.clear()
            agent.request(args)
            agent.finish(json.dumps({"ok": error is None, "error": error}), 0)
            self.assertEqual(self.shell.logged, logged, args)


class SavedSettingsTests(InstalledShellTests):
    def test_an_unknown_setting_survives_a_save(self):
        self.shell.settings.parent.mkdir()
        self.shell.settings.write_text('{"newer": 1, "tiling": {"newer": 2}}', encoding="utf-8")
        self.settings.change("tiling", '{"gap": 3}')
        self.assertEqual(self.saved(), {"newer": 1, "tiling": {"newer": 2, "gap": 3}})

    def test_changes_made_right_after_each_other_are_all_saved(self):
        self.settings.change("look", '{"theme": "catppuccin-mocha"}')
        self.settings.change("bar", '{"mediaScroll": "always"}')
        self.settings.change("look", '{"fontSize": 15}')
        app.processEvents()
        expected = {"look": {"theme": "catppuccin-mocha", "fontSize": 15}, "bar": {"mediaScroll": "always"}}
        self.assertEqual(self.saved(), expected)
        self.assertEqual(self.current()["look"]["theme"], "catppuccin-mocha")
        self.assertEqual(self.current()["bar"]["mediaScroll"], "always")

    def test_a_change_keeps_an_edit_made_in_the_file(self):
        self.settings.change("look", '{"theme": "catppuccin-mocha"}')
        app.processEvents()
        self.shell.settings.write_text('{"weather": {"units": "Metric"}}', encoding="utf-8")
        self.settings.change("look", '{"fontSize": 15}')
        self.assertEqual(self.saved(), {"weather": {"units": "Metric"}, "look": {"fontSize": 15}})

    def test_a_failed_save_is_reported_and_changes_nothing(self):
        self.assertTrue(self.settings.change("look", '{"theme": "catppuccin-mocha"}'))
        self.shell.host.writable = False
        self.assertFalse(self.settings.change("look", '{"theme": "catppuccin-latte"}'))
        app.processEvents()
        self.assertIn("Can't save settings", self.settings.property("error"))
        self.assertEqual(self.current()["look"]["theme"], "catppuccin-mocha")
        self.shell.host.writable = True
        self.assertTrue(self.settings.change("look", '{"fontSize": 15}'))
        self.assertEqual(self.settings.property("error"), "")
        self.assertEqual(self.saved(), {"look": {"theme": "catppuccin-mocha", "fontSize": 15}})

    def test_reset_reports_a_failed_save_and_replaces_a_damaged_file(self):
        window = self.page('SettingsWindow { hotkeys: HotkeyStatus {} section: "settings" }')
        window.show()
        window.setProperty("section", "settings")
        top, reset = find_item(window, "objectName", "topNotice"), find_item(window, "text", "Reset all")
        self.settings.change("look", '{"fontSize": 15}')
        self.shell.settings.write_text("{", encoding="utf-8")
        self.settings.change("look", '{"fontSize": 16}')
        self.confirm(reset, "Cancel")
        self.assertEqual(self.shell.settings.read_text(encoding="utf-8"), "{")
        self.shell.host.writable = False
        self.confirm(reset, "Reset all")
        self.assertEqual(self.current()["look"]["fontSize"], 15)
        self.assertEqual(top.property("text"), "Can't save settings. Check folder permissions.")
        self.shell.host.writable = True
        self.confirm(reset, "Reset all")
        self.assertEqual((self.saved(), self.current()), ({}, json.loads(defaults)))
        self.assertEqual(top.property("text"), "")

    def confirm(self, button, answer):
        """Opens a button's pop-up, which is outside its page, and answers it."""
        overlay = self.shell.window.contentItem()
        before = find_items(overlay, "text", answer)
        button.clicked.emit()
        app.processEvents()
        choice, = [item for item in find_items(overlay, "text", answer) if item not in before and hasattr(item, "clicked")]
        choice.clicked.emit()
        app.processEvents()
        self.assertEqual(len(find_items(overlay, "text", answer)), len(before))

    def test_revert_all_asks_first(self):
        self.shell.window.show()
        page = self.page("WindowsSettings { width: 800; agent: WindowsStatus {} }")
        for answer, expected in ("Cancel", []), ("Revert all", ["revert-all"]):
            self.confirm(find_item(page, "text", "Revert all"), answer)
            self.assertEqual([command[1] for command in self.shell.host.commands if command[1] == "revert-all"], expected)

    def page(self, source):
        page = self.shell.create(f"import QtQuick\nimport Aeos.Services\nimport Aeos.Overlays\nimport Aeos.Ui\n{source}")
        app.processEvents()
        return page

    def test_a_window_rule_stays_open_until_it_is_saved(self):
        page = self.page("TilingSettings { agent: WindowsStatus {} property bool open: editing !== null }")
        page.edit(-1)
        self.shell.host.writable = False
        page.saveRule({"action": "float", "process": "notepad.exe"})
        app.processEvents()
        self.assertTrue(page.property("open"))
        self.shell.host.writable = True
        page.saveRule({"action": "float", "process": "notepad.exe"})
        app.processEvents()
        self.assertFalse(page.property("open"))
        self.assertEqual(self.saved()["tiling"]["rules"][-1:], [{"action": "float", "process": "notepad.exe"}])

    def test_a_title_pattern_is_checked_before_its_rule_is_saved(self):
        page = self.page("TilingSettings { agent: WindowsStatus {} property bool open: editing !== null }")
        rule = {"action": "float", "title": "- Mail$"}
        before = self.current()["tiling"]["rules"]

        def save():
            page.saveRule(rule)
            self.assertEqual(self.shell.host.commands[-1][1:], ["check-title", "--pattern=- Mail$", "--json"])
            return self.shell.host.processes[-1]

        page.edit(-1)
        save().finish('{"ok": false, "error": "Can\'t use this title pattern: x."}', 1)
        self.assertEqual((page.property("titleError"), page.property("open")), ("Can't use this title pattern: x.", True))
        # Cancel, then open another rule before the answer arrives.
        check = save()
        find_item(page, "text", "Cancel").clicked.emit()
        page.edit(0)
        check.finish('{"ok": true}', 0)
        self.assertEqual(self.current()["tiling"]["rules"], before)
        page.edit(-1)
        save().finish('{"ok": true}', 0)
        self.assertFalse(page.property("open"))
        self.assertEqual(self.saved()["tiling"]["rules"], before + [rule])

    def test_an_unchanged_percentage_keeps_the_exact_split(self):
        self.settings.change("tiling", '{"ratio": 0.456}')
        page = self.page("TilingSettings { agent: WindowsStatus {} }")
        field = next(item for item in find_items(page, "text", "46") if item.property("validator"))
        field.editingFinished.emit()
        self.assertEqual(self.saved()["tiling"]["ratio"], 0.456)
        for text, ratio in ("50", 0.5), ("50", 0.5), ("99", 0.5):
            field.setProperty("text", text)
            field.editingFinished.emit()
            self.assertEqual(self.saved()["tiling"]["ratio"], ratio)

    def test_numbers_can_have_the_separators_of_the_locale(self):
        self.addCleanup(QLocale.setDefault, QLocale())
        for locale, text in ("de_DE", "1.000"), ("en_US", "1,000"), ("en_US", "1000"):
            QLocale.setDefault(QLocale(locale))
            page = self.page("""Row {
                property real minutes: 25
                IntegerSetting { label: "Minutes"; value: 25; minimum: 1; maximum: 1440; onEdited: number => parent.minutes = number }
                FocusDelayField { agent: WindowsStatus {} change: ({ value: 0 }) }
            }""")
            for field in (item for value in ("25", "0") for item in find_items(page, "text", value) if item.property("validator")):
                field.setProperty("text", text)
                field.editingFinished.emit()
            self.assertEqual(page.property("minutes"), 1000, locale)
            self.assertEqual(self.shell.host.commands[-1][1:], ["focus-delay", "1000", "--json"], locale)
            self.shell.host.processes[-1].finish('{"ok": true}', 0)

    def test_a_new_command_stays_open_until_it_is_saved(self):
        page = self.page("KeysSettings { keyList: HotkeyStatus {} property string draft: adding?.name ?? '' }")
        page.setProperty("adding", {"name": "Notes", "type": "command", "target": "notepad.exe"})
        self.shell.host.writable = False
        page.addShellAction()
        app.processEvents()
        self.assertEqual(page.property("draft"), "Notes")
        self.shell.host.writable = True
        page.addShellAction()
        app.processEvents()
        self.assertEqual(page.property("draft"), "")
        self.assertEqual([action["name"] for action in self.saved()["shellActions"].values()], ["Notes"])

    def test_a_custom_theme_keeps_its_name_until_it_is_saved(self):
        window = self.page('SettingsWindow { hotkeys: HotkeyStatus {} section: "settings"; page: "look" }')
        name = find_item(window, "placeholderText", "Custom theme name")
        save = find_item(window, "text", "Save as custom theme")
        name.setProperty("text", "Mine")
        self.shell.host.writable = False
        save.clicked.emit()
        app.processEvents()
        self.assertEqual(name.property("text"), "Mine")
        self.assertIsNotNone(find_item(window, "text", self.settings.property("error")))
        self.shell.host.writable = True
        save.clicked.emit()
        app.processEvents()
        self.assertEqual(name.property("text"), "")
        self.assertIn("Mine", self.saved()["look"]["customThemes"])

    def test_a_weather_search_stays_until_a_place_is_saved(self):
        page = self.page("""
            WeatherSettings {
                property int places: WeatherFeed.places.length
                Component.onCompleted: WeatherFeed.places = [{ location: "Oslo", latitude: 59.9, longitude: 10.7 }]
            }
        """)
        place = find_item(page, "text", "Oslo")
        self.shell.host.writable = False
        place.clicked.emit()
        app.processEvents()
        self.assertEqual(page.property("places"), 1)
        self.shell.host.writable = True
        place.clicked.emit()
        app.processEvents()
        self.assertEqual(page.property("places"), 0)
        self.assertEqual(self.saved()["weather"]["location"], "Oslo")

    def test_a_failed_save_shows_once_beside_its_setting_and_on_top_of_other_pages(self):
        self.shell.install_wallpapers(json.loads(logic.builtInThemes()))
        window = self.page('SettingsWindow { hotkeys: HotkeyStatus {} section: "settings" }')
        window.show()
        window.setProperty("section", "settings")
        app.processEvents()
        top = find_item(window, "objectName", "topNotice")
        self.shell.host.writable = False
        for section, values in json.loads(defaults).items():
            names = [""] if section == "shellActions" else values
            for name in names:
                with self.subTest(section=section, setting=name):
                    wallpaper = ["wallpaperSync", "syncedTheme", "lockScreenSync"]
                    page = {"shellActions": "keys"} | dict.fromkeys(wallpaper, "wallpaper")
                    page = page.get(name or section, section)
                    window.setProperty("page", page)
                    self.settings.fail(section, name)
                    app.processEvents()
                    shown = find_items(window, "text", self.settings.property("error"))
                    self.assertEqual(len([item for item in shown if item.isVisible()]), 1)
                    self.assertFalse(top.isVisible())
                    window.setProperty("page", "timer" if page != "timer" else "bar")
                    app.processEvents()
                    self.assertTrue(top.isVisible())
        self.shell.host.writable = True
        self.settings.change("look", '{"fontSize": 15}')
        app.processEvents()
        self.assertFalse(top.isVisible())

    def test_a_custom_theme_name_must_differ_in_more_than_case(self):
        window = self.page('SettingsWindow { hotkeys: HotkeyStatus {} section: "settings"; page: "look" }')
        colors = {"Ocean": {"base": "dustveil", "colors": {}}, "ocean": {"base": "dracula", "colors": {}}}
        self.settings.change("look", json.dumps({"customThemes": colors}))
        self.assertEqual(self.current()["look"]["customThemes"], colors)
        name = find_item(window, "placeholderText", "Custom theme name")
        save = find_item(window, "text", "Save as custom theme")
        look = name.parentItem().parentItem()
        look.setColor("accent", "#123456")
        for taken in "OCEAN", "Dracula":
            name.setProperty("text", taken)
            self.assertFalse(save.property("enabled"), taken)
        name.setProperty("text", "Sea")
        self.assertTrue(save.property("enabled"))

    def test_a_dashboard_link_stays_until_it_is_saved(self):
        page = self.page("DashboardSettings {}")
        name = find_item(page, "placeholderText", "Link name")
        address = find_item(page, "placeholderText", "https://example.com")
        name.setProperty("text", "Aeos")
        address.setProperty("text", "https://aeos.example")
        add = find_item(page, "text", "Add link")
        self.shell.host.writable = False
        add.clicked.emit()
        self.assertEqual([name.property("text"), address.property("text")], ["Aeos", "https://aeos.example"])
        self.shell.host.writable = True
        add.clicked.emit()
        self.assertEqual([name.property("text"), address.property("text")], ["", ""])
        self.assertEqual(self.saved()["dashboard"]["shortcuts"][-1]["name"], "Aeos")


class BarPopupTests(InstalledShellTests):
    def setUp(self):
        super().setUp()
        self.shell.window.show()

    def visible_windows(self):
        app.sendPostedEvents(None, QEvent.Type.DeferredDelete)  # Closing deletes the backdrops.
        return [w for w in app.topLevelWindows() if w.isVisible() and w is not self.shell.window]

    def open(self, source):
        item = self.shell.create(source)
        QMetaObject.invokeMethod(item, "clicked")
        # Windows shows the pop-up's last picture until it draws, so nothing may delay that.
        self.assertEqual(len(self.visible_windows()), 1)
        popup = self.visible_windows()[0]
        for _ in range(100):
            if len(self.visible_windows()) > 1:
                break
            QTest.qWait(10)
        popup.requestActivate()
        self.assertTrue(QTest.qWaitForWindowActive(popup))
        return popup

    def open_plain(self):
        return self.open("""
            import QtQuick
            import Aeos.Ui
            Item {
                id: root
                signal clicked
                onClicked: popup.toggle()
                BarPopup {
                    id: popup
                    anchor.item: root
                    onOpened: field.forceActiveFocus()
                    Item {
                        id: field
                        width: 80
                        height: 80
                    }
                }
            }
        """)

    def click(self, window, x, y, button=Qt.MouseButton.LeftButton):
        QTest.mouseClick(window, button, Qt.KeyboardModifier.NoModifier, QPoint(x, y))
        app.processEvents()

    def wait_until_closed(self):
        for _ in range(100):
            if not self.visible_windows():
                return
            QTest.qWait(10)
        self.fail("The pop-up stayed open")

    def click_outside(self, popup):
        backdrop = next(w for w in self.visible_windows() if w is not popup)
        self.click(backdrop, 5, 5)
        self.wait_until_closed()

    def focus_another_window(self, popup):
        other = QWindow()
        other.show()
        other.requestActivate()
        self.assertTrue(QTest.qWaitForWindowActive(other))
        self.assertFalse(popup.isActive())
        other.destroy()

    def test_a_popup_stays_open_when_the_focus_moves_and_closes_on_an_outside_click(self):
        popup = self.open_plain()
        self.focus_another_window(popup)
        self.click(popup, 40, 40)
        self.assertTrue(popup.isVisible())
        self.click_outside(popup)

    def test_escape_closes_a_popup_wherever_its_focus_is(self):
        popup = self.open_plain()
        QTest.keyClick(popup, Qt.Key.Key_Escape)
        self.wait_until_closed()

    def test_a_popup_is_drawn_empty_before_it_hides(self):
        popup = self.open_plain()
        drawn = []
        popup.frameSwapped.connect(lambda: drawn.append(popup.contentItem().opacity()))
        popup.visibleChanged.connect(lambda: drawn.append("hidden"))
        for _ in range(2):  # A second click while it closes changes nothing.
            QMetaObject.invokeMethod(popup, "toggle")
        self.assertTrue(popup.isVisible())
        self.wait_until_closed()
        self.assertGreaterEqual(drawn.index("hidden"), 2)
        self.assertEqual({opacity for opacity in drawn if opacity != "hidden"}, {0})
        QTest.qWait(260)  # waku ignores a click this soon after closing.
        QMetaObject.invokeMethod(popup, "toggle")
        self.assertEqual((popup.isVisible(), popup.contentItem().opacity()), (True, 1))
        QMetaObject.invokeMethod(popup, "close")
        self.wait_until_closed()

    def test_the_backdrop_covers_each_screen_below_the_bar(self):
        popup = self.open_plain()
        backdrops = [w.geometry() for w in self.visible_windows() if w is not popup]
        expected = []
        for screen in app.screens():
            area = screen.geometry()
            area.setTop(area.bottom() + 1 - screen.availableGeometry().height())
            expected.append(area)
        self.assertEqual(backdrops, expected)
        self.click_outside(popup)

    def test_network_follows_internet_access_even_when_ethernet_stays_up(self):
        network = self.shell.create("""
            import QtQml
            import waku.services as S
            QtObject {
                function change(level: int): void {
                    S.Network.connectivity = level;
                    S.Network.updated();
                }
            }
        """)
        popup = self.open("import Aeos.Bar\nBarNetwork {}")
        host = self.shell.host

        def shown(text):
            label = find_item(popup.contentItem(), "text", text)
            return label is not None and label.isVisible()

        def lookups():
            return [cmd for cmd in host.commands if cmd[1:] == ["internet-address", "--json"]]

        self.assertTrue(shown("Disconnected"))
        self.assertFalse(shown("IP 172.26.0.1"))
        self.assertEqual(lookups(), [])
        network.change(3)
        self.assertEqual(host.commands[-1][1:], ["internet-address", "--json"])
        host.processes[-1].finish('{"ok":true,"address":"192.168.1.2"}', 0)
        self.assertTrue(shown("Ethernet connected"))
        self.assertTrue(shown("IP 192.168.1.2"))
        network.change(1)
        self.assertTrue(shown("Disconnected"))
        self.assertFalse(shown("IP 192.168.1.2"))
        network.change(3)
        network.change(0)
        network.change(3)
        host.processes[-1].finish('{"ok":true,"address":"192.168.1.2"}', 0)
        self.assertFalse(shown("IP 192.168.1.2"))
        host.processes[-1].finish('{"ok":true,"address":"192.168.1.3"}', 0)
        self.assertTrue(shown("IP 192.168.1.3"))
        self.click_outside(popup)
        network.change(3)
        self.assertEqual(len(lookups()), 3)
        QTest.qWait(260)
        QMetaObject.invokeMethod(popup, "toggle")
        self.assertEqual(len(lookups()), 4)
        self.assertFalse(shown("IP 192.168.1.3"))
        host.processes[-1].finish('{"ok":true,"address":null}', 0)
        self.assertTrue(shown("Ethernet connected"))
        self.assertFalse(shown("IP 172.26.0.1"))
        QMetaObject.invokeMethod(popup, "close")
        self.wait_until_closed()

    def test_the_tray_stays_open_for_a_menu_and_closes_on_an_outside_click(self):
        popup = self.open("import Aeos.Bar\nBarTray {}")
        self.click(popup, popup.width() // 2, popup.height() // 2, Qt.MouseButton.RightButton)
        self.focus_another_window(popup)
        self.assertTrue(popup.isVisible())
        self.click_outside(popup)



class KeysPageTests(InstalledShellTests):
    def setUp(self):
        super().setUp()
        self.keys = self.shell.create("""
            import QtQuick
            import Aeos.Overlays
            import Aeos.Services
            KeysSettings {
                id: page
                keyList: HotkeyStatus {}
                readonly property bool prompts: recording !== null
                readonly property bool asks: confirming !== null
                function start(): void { record({ id: "close", action: "Close window" }); }
                function fill(count: int): void {
                    keyList.actions = Array.from({ length: count }, (_, i) => ({ id: "custom-" + i, category: "apps", action: "Run", keys: null, default: null }));
                }
            }
        """)
        app.processEvents()

    def fail_to_start(self):
        """Runs out the start timer without waiting for it."""
        process = self.shell.host.processes[-1]
        self.assertTrue(QQmlProperty.write(process, "requestTimeout.interval", 1, self.shell.engine))
        process.failToStart()
        QTest.qWait(50)

    def test_the_prompt_closes_if_the_recorder_cannot_start(self):
        self.keys.start()
        self.assertTrue(self.keys.property("prompts"))
        self.fail_to_start()
        self.assertFalse(self.keys.property("prompts"))
        self.assertIn("aeosctl", self.keys.property("failure"))
        self.keys.start()
        self.assertEqual(self.keys.property("failure"), "")
        self.shell.host.processes[-1].finish('{"ok": true, "keys": "Win+Y"}', 0)
        self.assertEqual(self.saved()["keys"]["bindings"], {"close": "Win+Y"})
        self.assertFalse(self.keys.property("prompts"))

    def test_a_long_list_creates_only_the_rows_on_screen(self):
        self.shell.window.show()
        for count, rows in (19, 19), (300, None):
            self.keys.fill(count)
            self.keys.setProperty("category", "apps")
            QTest.qWait(100)
            created = sum(item.property("flat") is not None for item in find_items(self.keys, "text", "Change"))
            if rows:
                self.assertEqual(created, rows)
            else:
                self.assertLess(created, 50)

    def test_a_new_modifier_drops_a_shortcut_waiting_for_confirmation(self):
        self.keys.start()
        self.shell.host.processes[-1].finish('{"ok": true, "keys": "Win+D", "replaces": "shows the desktop"}', 0)
        self.assertTrue(self.keys.property("asks"))
        self.keys.chooseModifier("alt")
        self.assertFalse(self.keys.property("asks"))

    def test_the_modifier_stays_if_its_check_cannot_start(self):
        self.keys.chooseModifier("alt")
        self.fail_to_start()
        self.assertIn("aeosctl", self.keys.property("failure"))
        self.assertEqual(self.current()["keys"]["modifier"], "win")


class CentralCommandSizeTests(InstalledShellTests):
    def test_it_opens_at_a_size_that_fits_the_font(self):
        window = self.shell.create("import Aeos.Services\nimport Aeos.Overlays\nSettingsWindow { hotkeys: HotkeyStatus {} section: \"settings\" }")

        def reopen(font_size):
            self.settings.change("look", json.dumps({"fontSize": font_size}))
            window.hide()
            window.show()
            return window.property("implicitWidth"), window.property("implicitHeight")

        normal = reopen(13)
        self.assertEqual(reopen(10), normal)
        self.assertEqual(reopen(18), tuple(round(length * 18 / 13) for length in normal))
        # A new font size must not resize a window the user has open.
        self.settings.change("look", json.dumps({"fontSize": 13}))
        self.assertGreater(window.property("implicitWidth"), normal[0])

    def test_its_contents_follow_the_window_size(self):
        window = self.shell.create("import Aeos.Services\nimport Aeos.Overlays\nSettingsWindow { hotkeys: HotkeyStatus {} section: \"settings\" }")
        for width, height in (1100, 700), (820, 600):
            window.setProperty("width", width)
            window.setProperty("height", height)
            content = window.property("contentItem")
            self.assertEqual((content.property("width"), content.property("height")), (width, height))


class ShortcutOverviewTests(InstalledShellTests):
    def test_it_reads_the_shortcuts_again_and_clears_the_search_when_it_opens(self):
        window = self.shell.create("""
            import QtQuick
            import Aeos.Overlays
            import Aeos.Services
            ShortcutOverview {
                hotkeys: HotkeyStatus {}
                readonly property string names: rows.map(row => row.heading ?? row.name).join()
            }
        """)
        search = find_item(window.property("contentItem"), "placeholderText", "Search shortcuts")
        actions = [{"id": "close", "category": "windows", "action": "Close window", "keys": "Win+Q", "default": "Win+Q"},
                   {"id": "launcher", "category": "panels", "action": "Open launcher", "keys": "Win+D", "default": "Win+D"}]
        for _ in range(2):
            window.shown.emit()
            self.assertEqual(search.property("text"), "")
            agent = self.shell.host.processes[-1]
            self.assertEqual(agent.property("command").toVariant()[1:], ["keys", "--json"])
            agent.finish(json.dumps({"ok": True, "active": True, "actions": actions, "extras": []}), 0)
            self.assertEqual(window.property("names"), "Windows,Close window,Aeos Panels,Open launcher")
            search.setProperty("text", "laun")
            self.assertEqual(window.property("names"), "Aeos Panels,Open launcher")


class WindowsSearchTests(InstalledShellTests):
    def texts(self, modifier, query):
        page = self.shell.create("""
            import QtQuick
            import Aeos.Overlays
            import Aeos.Services
            import Aeos.Settings
            WindowsSettings {
                agent: WindowsStatus {
                    changes: [
                        { change: "quick-settings-key", group: "panels", windowsKey: true, applied: false, recorded: false },
                        { change: "switcher-key", group: "panels", windowsKey: false, applied: false, recorded: false },
                        { change: "caps-ctrl", group: "remaps", applied: false, recorded: false }
                    ]
                }
                function choose(modifier: string): void { Preferences.change("keys", { modifier: modifier }); }
            }
        """)
        page.choose(modifier)
        page.setProperty("query", query)
        app.processEvents()
        return {text for text in ("No matches", "Win+A quick settings", "Alt+Tab window switcher")
                if any(item.isVisible() for item in find_items(page, "text", text))}

    def test_a_search_that_finds_only_hidden_changes_has_no_matches(self):
        self.assertEqual(self.texts("alt", "Win+A"), {"No matches"})
        self.assertEqual(self.texts("alt", "caps-ctrl"), {"No matches"})
        self.assertEqual(self.texts("alt", "Alt+Tab"), {"Alt+Tab window switcher"})

    def test_a_search_finds_a_win_shortcut_with_win_as_the_modifier(self):
        self.assertEqual(self.texts("win", "Win+A"), {"Win+A quick settings"})


class LauncherListTests(InstalledShellTests):
    def test_steam_games_load_once_and_follow_later_changes(self):
        folder = self.shell.host.home / "APPDATA" / "Microsoft" / "Windows" / "Start Menu" / "Programs" / "Steam"
        folder.mkdir(parents=True)
        for number in range(100):
            (folder / f"Game {number:02}.url").write_text(f"URL=steam://rungameid/{number + 1}\n", encoding="utf-8")
        watcher = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                property int updates: 0
                readonly property var games: SteamGames.games
                readonly property int shortcuts: SteamGames.files.count
                onGamesChanged: if (games.length) updates++
                readonly property string names: games.map(game => game.name).join()
            }
        """)
        self.wait_for(lambda: watcher.property("names").count(",") == 99)
        self.assertEqual(watcher.property("updates"), 1)
        shortcut = folder / "Another.url"
        shortcut.write_text("[InternetShortcut]\n", encoding="utf-8")
        self.wait_for(lambda: watcher.property("shortcuts") == 101)
        self.assertNotIn("Another", watcher.property("names"))
        shortcut.write_text("[InternetShortcut]\nURL=steam://rungameid/500\n", encoding="utf-8")
        self.wait_for(lambda: watcher.property("names").startswith("Another,"))
        shortcut.unlink()
        self.wait_for(lambda: watcher.property("names").startswith("Game 00,"))

    def test_steam_folder_created_after_startup(self):
        programs = self.shell.host.home / "APPDATA" / "Microsoft" / "Windows" / "Start Menu" / "Programs"
        (programs / "Other").mkdir(parents=True)
        watcher = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                readonly property int folders: SteamGames.programs.count
                readonly property string target: SteamGames.games[0]?.target ?? ""
            }
        """)
        self.wait_for(lambda: watcher.property("folders") == 1)
        folder = programs / "Steam"
        folder.mkdir()
        (folder / "First.url").write_text("URL=steam://rungameid/42\n", encoding="utf-8")
        self.wait_for(lambda: watcher.property("target") == "steam://rungameid/42")

    def wait_for(self, condition):
        for _ in range(200):
            if condition():
                return
            QTest.qWait(20)
        self.fail("Timed out")

    def test_reopening_the_launcher_reuses_a_recent_scan(self):
        apps = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                readonly property int found: MissedApps.apps.length
                function open(): void { MissedApps.refresh(); }
                function age(ms: real): void { MissedApps.scannedAt -= ms; }
            }
        """)
        scans = self.shell.host.processes

        def finish_scan():
            for _ in range(2):  # One for each Start Menu folder.
                scans[-1].finish("", 0)

        finish_scan()
        self.assertEqual(len(scans), 2)
        apps.open()
        self.assertEqual(len(scans), 2)
        apps.age(5 * 60 * 1000)
        apps.open()
        apps.open()
        self.assertEqual(len(scans), 3)
        finish_scan()
        self.assertEqual(len(scans), 4)


class WorkspaceStateTests(InstalledShellTests):
    def test_every_workspace_error_is_shown(self):
        state = self.shell.create("""
            import QtQml
            import Aeos.Services
            QtObject {
                readonly property string error: WorkspaceState.error
                function read(reply: string): void { WorkspaceState.read(JSON.parse(reply)); }
            }
        """)
        for reply, error in (
            ({"ok": True, "active": True, "monitors": []}, ""),
            ({"ok": True, "active": True, "monitors": [], "stateError": "Can't save"}, "Can't save"),
            ({"ok": True, "active": True, "monitors": [], "suspended": "Paused", "settingsError": "Bad rule", "stateError": "Can't save"},
             "Paused\nBad rule\nCan't save"),
            ({"ok": True, "active": False, "reason": "Off", "monitors": []}, "Off"),
            ({"ok": False, "error": "Timed out"}, "Timed out"),
            (None, "Agent unavailable"),
        ):
            state.read(json.dumps(reply))
            self.assertEqual(state.property("error"), error)

    def test_a_switch_shows_at_once_and_an_older_reply_cannot_undo_it(self):
        state = self.shell.create("""
            import QtQml
            import Aeos.Services
            QtObject {
                readonly property string shown: WorkspaceState.monitors.map(monitor => monitor.active).join()
                function show(shown: string): void { WorkspaceState.show(shown); }
                function refresh(): void { WorkspaceState.refresh(); }
            }
        """)
        app.processEvents()

        def answer(active):
            monitors = [{"handle": 7, "active": active, "workspaces": []}, {"handle": 9, "active": 2, "workspaces": []}]
            query = next(p for p in self.shell.host.processes if p.property("running") and "windows" in str(command(p)))
            query.finish(json.dumps({"ok": True, "active": True, "current": 7, "monitors": monitors}), 0)
            app.processEvents()

        def command(process):
            value = process.property("command")
            return value.toVariant() if hasattr(value, "toVariant") else value

        answer(1)
        self.assertEqual(state.property("shown"), "1,2")
        state.show("7:4,9:2")
        self.assertEqual(state.property("shown"), "4,2")
        state.refresh()
        state.show("7:5,9:2")
        answer(4)
        self.assertEqual(state.property("shown"), "5,2")
        state.refresh()
        answer(3)
        self.assertEqual(state.property("shown"), "3,2")


class NotificationPopupTests(InstalledShellTests):
    def setUp(self):
        super().setUp()
        self.popup = self.shell.create("""
            import QtQml
            import waku.services as S
            import Aeos.Overlays
            ToastWindow {
                readonly property string title: current?.title ?? ""
                readonly property int refreshes: S.Notifications.refreshes
                function receive(ids: var): void {
                    receiveAt(ids, Date.now());
                }
                function receiveAt(ids: var, time: real): void {
                    S.NotificationFeed.notifications.values = ids.map(id => ({
                        id, aumid: "App", appName: "App", appIcon: "", summary: "Message " + id, body: "",
                        time: new Date(time)
                    }));
                }
                function next(): void { dismiss(); }
            }
        """)

    def connect(self):
        QTest.qWait(1100)
        self.watch = next(p for p, command in zip(self.shell.host.processes, self.shell.host.commands)
                          if "watch" in command and p.property("running"))
        self.watch.receive('{"ok":true,"connected":true}')
        self.assertEqual(self.popup.notificationListener("42"), "ready")
        self.assertEqual(self.popup.notificationListener("999"), "unknown")

    def answer(self, **reply):
        if hasattr(self, "watch"):
            self.change_settings()
        else:
            self.connect()
        self.watch.receive(json.dumps(reply or {"ok": False}))
        app.processEvents()
        self.assertEqual(self.popup.notificationListener("42"), "unknown")

    def change_settings(self):
        self.shell.create("import QtQml\nimport Aeos.Settings\nQtObject { Component.onCompleted: Surfaces.notificationSettingsChanged() }")

    def test_the_shell_checks_only_when_the_agent_asks(self):
        managed = {"ok": True, "enabled": True, "bannersDisabled": True, "managedApps": ["App"], "durationMs": 5000}
        self.answer(**managed)
        QTest.qWait(5200)
        self.assertEqual(self.watch.property("writes").toVariant(), ["1"])
        self.watch.receive('{"changed":true,"bannersDisabled":true}')
        self.watch.receive('{"changed":true,"bannersDisabled":true}')
        self.assertEqual(self.watch.property("writes").toVariant(), ["1", "1"])
        # The second message came during a check, so the shell checks once more.
        for _ in range(2):
            self.watch.receive(json.dumps(managed))
            app.processEvents()
        self.assertEqual(self.watch.property("writes").toVariant(), ["1", "1", "1"])
        self.assertEqual([c[1] for c in self.shell.host.commands if c[1] in ("keys", "watch", "notifications")], ["watch"])

    def test_the_shell_stops_connecting_until_the_agent_calls(self):
        self.popup.setProperty("connectionAttempts", 2)
        self.connect()

        def running():
            return self.watch.property("running")

        self.watch.finish("", 1)
        QTest.qWait(1100)
        self.assertTrue(running())
        self.watch.finish('{"ok":false}', 1)
        QTest.qWait(2200)
        self.assertFalse(running())
        self.popup.agentCalled()
        self.assertTrue(running())
        self.watch.receive('{"ok":true,"connected":true}')
        self.assertEqual(self.watch.property("writes").toVariant(), ["1", "1"])

    def test_a_stopped_agent_is_reported_except_during_setup(self):
        self.popup.showAgentStatus()
        agent = next(process for process in self.shell.host.processes if "keys" in process.property("command").toVariant())

        agent.finish('{"ok":true,"active":true}', 0)
        self.assertEqual(self.popup.property("title"), "Agent running")
        self.popup.next()
        self.connect()
        self.watch.finish("", 1)
        self.connect()
        self.assertEqual(self.popup.property("title"), "")
        self.watch.finish("", 1)
        QTest.qWait(1100)
        self.watch.finish('{"ok":false}', 1)
        self.assertTrue(agent.property("running"))
        agent.finish('{"ok":false}', 1)
        self.assertEqual(self.popup.property("title"), "Agent unavailable")
        self.popup.next()
        QTest.qWait(1100)
        self.connect()
        self.assertEqual(self.popup.property("title"), "Agent reconnected")
        self.popup.next()
        # The supervisor restarts the agent and shows its own pop-up.
        self.watch.finish("", 1)
        QTest.qWait(1100)
        self.watch.finish('{"ok":false}', 1)
        self.assertTrue(agent.property("running"))
        agent.finish('{"ok":false,"supervised":true}', 1)
        self.assertEqual(self.popup.property("title"), "")
        QTest.qWait(2100)
        self.watch.receive('{"ok":true,"connected":true}')
        self.assertEqual(self.popup.property("title"), "")
        self.popup.showAgentStatus()
        agent.finish('{"ok":false,"supervised":true}', 1)
        self.assertEqual(self.popup.property("title"), "Agent unavailable")
        self.popup.next()
        self.watch.finish('{"ok":false,"setupRunning":true}', 1)
        QTest.qWait(1100)
        self.assertFalse(self.watch.property("running"))
        self.assertEqual(self.popup.property("title"), "")

    def test_waiting_pop_ups_survive_a_failed_check(self):
        managed = {"ok": True, "enabled": True, "bannersDisabled": True, "managedApps": ["App"], "durationMs": 5000}
        self.answer(**managed)
        self.popup.receive([1])
        app.processEvents()
        self.popup.receive([2, 1])
        app.processEvents()
        self.assertEqual(self.popup.property("title"), "Message 1")
        self.answer()
        self.assertEqual(self.popup.property("title"), "Message 1")
        self.popup.receive([3, 2, 1])
        app.processEvents()
        self.answer(**managed)
        for title in ("Message 2", "Message 3", ""):
            self.popup.next()
            self.assertEqual(self.popup.property("title"), title)
        self.popup.receive([4, 3, 2, 1])
        app.processEvents()
        self.assertEqual(self.popup.property("title"), "Message 4")
        self.answer(ok=True, enabled=False, bannersDisabled=False, managedApps=[], durationMs=5000)
        self.assertEqual(self.popup.property("title"), "")

    def test_without_explorer_new_apps_get_pop_ups_and_muted_ones_stay_quiet(self):
        without_explorer = {"ok": True, "enabled": True, "bannersDisabled": True, "managedApps": [], "durationMs": 5000}
        self.answer(**without_explorer, mutedApps=["Other"])
        self.popup.receive([1])
        app.processEvents()
        self.answer(**without_explorer, mutedApps=["Other"])
        self.popup.receive([2, 1])
        app.processEvents()
        self.assertEqual(self.popup.property("title"), "Message 1")
        self.popup.next()
        self.assertEqual(self.popup.property("title"), "Message 2")
        self.answer(**without_explorer, mutedApps=["APP"])
        self.assertEqual(self.popup.property("title"), "")
        self.answer(**without_explorer | {"bannersDisabled": False})
        self.popup.receive([3, 2, 1])
        app.processEvents()
        self.assertEqual(self.popup.property("title"), "")

    def test_pop_ups_stop_when_windows_banners_return(self):
        managed = {"ok": True, "enabled": True, "bannersDisabled": True, "managedApps": ["App"], "durationMs": 5000}

        def shows(message):
            self.popup.receive([message])
            app.processEvents()
            title = self.popup.property("title")
            self.popup.next()
            return title == f"Message {message}"

        self.answer(**managed)
        self.assertTrue(shows(2))
        self.answer(ok=False, error="Access denied", bannersDisabled=False)
        self.assertFalse(shows(3))

        # The agent gave them back because the shell didn't answer in time.
        self.answer(**managed)
        self.watch.receive('{"changed":true,"bannersDisabled":false}')
        self.assertFalse(shows(4))
        self.watch.receive(json.dumps(managed))
        self.assertTrue(shows(5))

        # A stopped agent leaves banners off. It gives them back when it starts.
        self.watch.finish("", 1)
        self.assertTrue(shows(6))
        self.change_settings()
        self.assertTrue(shows(7))
        self.watch.finish("", 1)
        self.popup.agentCalled()
        self.assertFalse(shows(8))
        self.assertTrue(self.watch.property("running"))

    def test_restored_access_shows_only_new_messages(self):
        managed = {"ok": True, "enabled": True, "bannersDisabled": True, "managedApps": ["App"], "durationMs": 5000}
        blocked = {"ok": True, "enabled": True, "bannersDisabled": False, "managedApps": [], "warning": "Allow access"}
        an_hour_ago = time.time() * 1000 - 3600000

        def shown():
            app.processEvents()
            titles = []
            while title := self.popup.property("title"):
                titles.append(title)
                self.popup.next()
            return titles

        self.answer(**managed)
        self.popup.receiveAt([1], an_hour_ago)
        self.assertEqual(shown(), ["Message 1"])
        self.answer(**blocked)
        self.popup.receive([])
        app.processEvents()
        # waku reads the history again only after the agent has turned banners off.
        self.answer(**managed)
        self.popup.receiveAt([2, 1], an_hour_ago)
        self.assertEqual(shown(), [])
        # Apps can give a new message an old time.
        self.popup.receiveAt([3, 2, 1], an_hour_ago)
        self.assertEqual(shown(), ["Message 3"])

        self.answer(**blocked)
        self.popup.receive([])
        app.processEvents()
        self.answer(**managed)
        self.popup.receiveAt([4], time.time() * 1000 + 1000)
        self.assertEqual(shown(), ["Message 4"])

    def test_the_history_is_read_again_only_when_access_changes(self):
        managed = {"ok": True, "enabled": True, "bannersDisabled": True, "managedApps": ["App"], "durationMs": 5000}
        blocked = {"ok": True, "enabled": True, "bannersDisabled": False, "managedApps": [], "warning": "Allow access"}
        refreshes = []
        for reply in (managed, managed, blocked, blocked, managed, managed):
            self.answer(**reply)
            refreshes.append(self.popup.property("refreshes"))
        started = refreshes[0]
        self.assertEqual(refreshes, [started + count for count in (0, 0, 1, 1, 2, 2)])


class ServiceFailureTests(InstalledShellTests):
    def test_weather_is_tried_again_soon_after_a_failed_request(self):
        weather = self.shell.create("""
            import QtQml
            import Aeos.Services
            QtObject {
                readonly property real minutes: WeatherFeed.refresh.interval / 60000
                function answer(json: string): void { WeatherFeed.refreshRequest.received(JSON.parse(json)); }
            }
        """)
        self.assertEqual(weather.property("minutes"), 30)
        waits = []
        for _ in range(7):
            weather.answer("null")
            waits.append(weather.property("minutes"))
        self.assertEqual(waits, [1, 2, 4, 8, 16, 30, 30])
        weather.answer(json.dumps(weather_response()))
        self.assertEqual(weather.property("minutes"), 30)

    def test_a_focus_period_ends_even_if_the_timer_cannot_be_saved(self):
        timer = self.shell.create("""
            import QtQml
            import Aeos.Services
            QtObject {
                id: root
                property var finished: []
                readonly property bool running: FocusTimer.tick.running
                readonly property string countdown: FocusTimer.countdown
                function start(milliseconds: int): void { FocusTimer.change({ deadline: Date.now() + milliseconds }); }
                function check(): void { FocusTimer.check(); }
                readonly property Connections connections: Connections {
                    target: FocusTimer
                    function onFinished(period: string): void { root.finished = root.finished.concat(period + " is over, " + FocusTimer.label + " is next"); }
                }
            }
        """)
        app.processEvents()
        timer.start(50)
        self.shell.host.writable = False
        timer.start(100)
        self.assertTrue(timer.property("running"))
        time.sleep(0.1)
        for _ in range(3):
            timer.check()
        self.assertEqual(timer.property("finished").toVariant(), ["Focus is over, Short break is next"])
        self.assertEqual((timer.property("countdown"), timer.property("running")), ("00:05:00", False))
        self.shell.host.writable = True
        timer.start(0)
        timer.check()
        self.assertEqual(timer.property("finished").toVariant()[1:], ["Short break is over, Focus is next"])
        saved = json.loads((self.shell.settings.parent / "timer.json").read_text(encoding="utf-8"))
        self.assertEqual((saved["period"], saved["session"]), ("focus", 2))


class UpdateTests(InstalledShellTests):
    COMMIT = "0123456789abcdef0123456789abcdef01234567"

    def setUp(self):
        super().setUp()
        self.updates = self.shell.create("""
            import QtQml
            import waku.services as S
            import Aeos.Services
            QtObject {
                id: root
                readonly property string prompt: Updates.prompt
                readonly property string unavailable: Updates.unavailable
                readonly property string notes: Updates.notes
                readonly property bool changed: Updates.buildChanged
                readonly property string problem: Updates.problem
                readonly property string notesFor: Updates.notesBuild?.display ?? ""
                property var announcements: []
                function advance(): void { Updates.advance(); }
                function call(name: string, value: var): void {
                    if (value === undefined || value === null)
                        Updates[name]();
                    else
                        Updates[name](value);
                }
                function readPrompts(): void { Updates.prompts.reload(); }
                function quiet(enabled: bool): void { S.ControlCenter.dndActive = enabled; }
                function fullscreen(enabled: bool): void {
                    WorkspaceState.monitors = [{ fullscreen: enabled, workspaces: [] }];
                }
                readonly property Connections connections: Connections {
                    target: Updates
                    function onAnnounced(title: string, body: string): void {
                        root.announcements = root.announcements.concat(title);
                    }
                }
            }
        """)
        app.processEvents()
        self.now = time.time()

    def announcements(self):
        return self.updates.property("announcements").toVariant()

    def running(self):
        """Returns the updater's current command, without waiting for other programs."""
        app.processEvents()
        for process in reversed(self.shell.host.processes):
            command = process.property("command")
            command = command.toVariant() if hasattr(command, "toVariant") else command
            if process.property("running") and command[0].endswith("aeos-update.exe"):
                self.process = process
                return command[1]
        return None

    def answer(self, expected, **reply):
        self.assertEqual(self.running(), expected)
        self.process.finish(json.dumps({"ok": "error" not in reply, **reply}), 1 if "error" in reply else 0)
        app.processEvents()

    def status(self, downloaded=None, checked=0, commit=COMMIT, channel="beta", **update):
        found = None if downloaded is None else {
            "channel": channel, "version": "1.0.0-beta.10",
            "display": "Beta 10", "commit": commit, "size": 4000000, "isDownloaded": downloaded,
            "failure": None, "needsWaku": None, **update}
        return {"installed": {"display": "Beta 9", "channel": "beta", "version": "1.0.0-beta.9", "commit": "a" * 40}, "channel": channel, "update": found, "hasStable": False,
                "signedIn": 5, "checked": None if checked is None else int(self.now) - checked}

    def set_mode(self, mode, **others):
        self.settings.change("updates", json.dumps({"mode": mode, **others}))

    def prompts(self):
        return json.loads((self.shell.settings.parent / "update" / "prompts.json").read_text(encoding="utf-8"))

    def test_a_channel_change_discards_the_first_reply_and_queued_work(self):
        self.set_mode("install", channel="beta")
        self.updates.advance()
        self.updates.call("run", "check")
        self.set_mode("install", channel="stable")
        self.set_mode("install", channel="nightly")
        self.answer("status", **self.status(True))
        self.assertEqual(self.updates.property("prompt"), "")
        self.answer("status", **self.status(channel="nightly"))
        self.assertIsNone(self.running())

    def test_retry_clears_an_old_status_error(self):
        self.updates.advance()
        self.answer("status", error="Not installed")
        self.assertEqual(self.updates.property("unavailable"), "Not installed")
        self.updates.call("run", "status")
        self.answer("status", **self.status())
        self.assertEqual(self.updates.property("unavailable"), "")

    def test_channel_changes_during_download_drop_the_old_prompt(self):
        self.set_mode("install", channel="beta")
        self.updates.advance()
        self.answer("status", **self.status(False))
        self.set_mode("install", channel="stable")
        self.set_mode("install", channel="nightly")
        self.answer("download", **self.status(True))
        self.assertEqual(self.updates.property("prompt"), "")
        self.answer("status", **self.status(channel="nightly"))
        self.assertIsNone(self.running())

    def test_a_missing_download_does_not_keep_the_previous_consent(self):
        self.updates.advance()
        self.answer("status", **self.status(True))
        self.updates.call("confirm", None)
        self.updates.call("install", None)
        self.answer("install", error="No update is downloaded.", refreshDownload=True)
        self.answer("status", **self.status(False))
        self.assertEqual(self.updates.property("prompt"), "")
        self.assertIsNone(self.running())

    def test_a_queued_install_keeps_its_build_and_replacement_needs_a_new_answer(self):
        self.updates.advance()
        self.answer("status", **self.status(True, notes="Old"))
        self.updates.call("confirm", None)
        self.updates.call("loadNotes", None)
        self.updates.call("run", "status")
        self.updates.call("install", None)
        newer = self.status(True, version="1.0.0-beta.11", notes="New")
        self.answer("status", **newer)
        self.assertEqual(self.running(), "install")
        self.assertIn("beta:1.0.0-beta.10:" + self.COMMIT, self.process.property("command").toVariant())
        self.answer("install", error="Changed", refreshDownload=True)
        self.updates.quiet(True)
        self.answer("status", **newer)
        self.assertEqual(self.updates.property("prompt"), "")
        self.updates.quiet(False)
        app.processEvents()
        self.assertTrue(self.updates.property("changed"))
        self.assertEqual(self.updates.property("prompt"), "install")
        self.updates.call("loadNotes", None)
        self.assertEqual(self.updates.property("notes"), "New")
        self.assertIsNone(self.running())

    def test_disabled_never_contacts_github_by_itself(self):
        self.updates.advance()
        self.answer("status", **self.status(checked=None))
        self.updates.advance()
        self.assertIsNone(self.running())
        self.assertEqual(self.updates.property("prompt"), "")

    def test_automatic_install_checks_downloads_and_then_asks(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(checked=86400))
        self.answer("check", **self.status(False))
        self.answer("download", **self.status(True))
        self.assertEqual(self.updates.property("prompt"), "install")
        self.assertIsNone(self.running())
        self.updates.call("remind", "hour")
        self.updates.advance()
        self.assertEqual(self.updates.property("prompt"), "")
        self.assertAlmostEqual(self.prompts()["remindAt"] / 1000, self.now + 3600, delta=60)
        self.updates.call("remind", "signIn")
        self.updates.advance()
        self.assertEqual((self.updates.property("prompt"), self.prompts()["remindAfterSignIn"]), ("", 5))

    def test_download_only_tells_once_and_never_asks(self):
        self.set_mode("download")
        self.updates.advance()
        self.answer("status", **self.status(checked=60))
        self.assertIsNone(self.running())
        self.updates.call("run", "status")
        self.answer("status", **self.status(False))
        self.answer("download", **self.status(True))
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Beta 10 is ready to install"])
        self.assertEqual(self.updates.property("prompt"), "")

    def test_pop_ups_wait_for_do_not_disturb_and_fullscreen_apps(self):
        self.set_mode("install")
        self.updates.quiet(True)
        self.updates.fullscreen(True)
        self.updates.advance()
        self.answer("status", **self.status(False))
        self.answer("download", **self.status(True))
        self.updates.quiet(False)
        self.assertIsNone(self.running())
        self.assertEqual(self.updates.property("prompt"), "")
        self.updates.fullscreen(False)
        app.processEvents()
        self.assertEqual(self.updates.property("prompt"), "install")

    def test_skipped_and_failed_builds_are_left_alone_until_a_newer_one(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True))
        self.assertEqual(self.updates.property("prompt"), "install")
        self.updates.call("skip", True)
        self.updates.advance()
        self.assertEqual(self.updates.property("prompt"), "")
        self.updates.call("run", "status")
        self.answer("status", **self.status(False, commit="b" * 40, failure="The agent did not stop"))
        self.assertIsNone(self.running())
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Beta 10 wasn't installed"])
        self.updates.call("run", "status")
        self.answer("status", **self.status(True, commit="c" * 40))
        self.assertEqual(self.updates.property("prompt"), "install")

    def test_a_release_from_a_skipped_nightly_commit_is_still_offered(self):
        def promoted(mode):
            self.set_mode(mode, channel="stable")
            self.updates.advance()
            while self.running():
                self.answer("status", **self.status(True, channel="stable", version="1.0.0"))

        self.set_mode("install", channel="nightly")
        self.updates.advance()
        self.answer("status", **self.status(True, channel="nightly"))
        self.updates.call("skip", True)
        promoted("install")
        self.assertEqual(self.updates.property("prompt"), "install")

        self.updates.call("skip", True)
        self.set_mode("download", channel="nightly")
        self.answer("status", **self.status(True, channel="nightly", commit="b" * 40))
        self.updates.advance()
        self.assertEqual(len(self.announcements()), 1)
        self.set_mode("download", channel="stable")
        self.answer("status", **self.status(True, channel="stable", version="1.0.0", commit="b" * 40))
        self.updates.advance()
        self.assertEqual(len(self.announcements()), 2)

    def test_changing_the_mode_closes_only_an_automatic_prompt(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True))
        for mode in "disabled", "download":
            self.updates.advance()
            self.assertEqual(self.updates.property("prompt"), "install")
            self.set_mode(mode)
            self.assertEqual(self.updates.property("prompt"), "")
            self.answer("status", **self.status(True))
            self.assertEqual(self.updates.property("prompt"), "")
            self.set_mode("install")
            self.answer("status", **self.status(True))
        self.updates.call("remind", "hour")
        self.updates.call("confirm", None)
        self.set_mode("disabled")
        self.answer("status", **self.status(True))
        self.assertEqual(self.updates.property("prompt"), "install")

    def test_the_next_sign_in_is_offered_only_if_this_one_is_known(self):
        popup = self.shell.create("import Aeos.Overlays\nUpdatePrompt {}")
        self.set_mode("install")
        for signed_in in 5, None:
            self.updates.call("run", "status")
            self.answer("status", **{**self.status(True), "signedIn": signed_in})
            self.updates.advance()
            self.assertEqual(self.updates.property("prompt"), "install")
            popup.setProperty("isChoosingReminder", True)
            choices = [find_item(popup.property("contentItem"), "text", text).isVisible() for text in ("Tomorrow", "At next sign-in")]
            self.assertEqual(choices, [True, signed_in is not None])

    def test_a_failed_check_waits_before_the_next_one(self):
        self.set_mode("download")
        self.updates.advance()
        self.answer("status", **self.status(checked=None))
        self.answer("check", error="Couldn't reach GitHub", temporary=True)
        self.updates.advance()
        self.assertIsNone(self.running())
        self.assertEqual(self.announcements(), [])
        self.assertEqual(self.updates.property("problem"), "Couldn't reach GitHub")

    def test_a_rejected_update_is_reported(self):
        self.set_mode("download")
        self.updates.advance()
        self.answer("status", **self.status(checked=None))
        self.answer("check", error="The update isn't signed by Aeos.", temporary=False)
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Update rejected"])

    def test_a_damaged_reminder_file_does_not_stop_updates(self):
        path = self.shell.settings.parent / "update" / "prompts.json"
        path.parent.mkdir(parents=True)
        path.write_text("{", encoding="utf-8")
        self.updates.readPrompts()
        self.set_mode("install")
        page = self.shell.create("import Aeos.Overlays\nUpdatesSettings { width: 800 }")
        self.updates.advance()
        self.answer("status", **self.status(True))
        problem = "Invalid update/prompts.json. The next change replaces it."
        self.assertEqual(len(find_items(page, "text", problem)), 1)
        self.assertEqual(self.updates.property("prompt"), "install")
        self.updates.call("skip", True)
        self.assertEqual(self.prompts()["skipped"], "beta:1.0.0-beta.10:" + self.COMMIT)
        self.assertEqual(find_items(page, "text", problem), [])

    def test_a_skipped_build_stays_skipped_even_if_that_cannot_be_saved(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True))
        self.shell.host.writable = False
        self.updates.call("skip", True)
        self.updates.advance()
        self.assertEqual(self.updates.property("prompt"), "")
        self.shell.host.writable = True
        self.updates.call("remind", "hour")
        self.assertEqual(self.prompts()["skipped"], "beta:1.0.0-beta.10:" + self.COMMIT)

    def test_a_canceled_administrator_prompt_asks_again_later(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True))
        self.updates.call("install", None)
        self.answer("install", error="Canceled", canceled=True)
        self.updates.advance()
        self.assertEqual((self.updates.property("prompt"), self.updates.property("problem")), ("", ""))
        self.assertGreater(self.prompts()["remindAt"], self.now * 1000)

    def test_retrying_a_failed_update_only_reports_a_new_failure(self):
        self.set_mode("install")
        failed = self.status(True, failure="The agent did not stop")
        self.updates.advance()
        self.answer("status", **failed)
        self.updates.advance()
        self.updates.call("install", None)
        self.answer("install", error="Canceled", canceled=True)
        self.updates.advance()
        self.updates.call("install", None)
        self.answer("install")
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Beta 10 wasn't installed"])
        self.updates.call("run", "status")
        self.answer("status", **failed)
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Beta 10 wasn't installed"] * 2)

    def test_a_busy_updater_is_tried_again_only_on_the_next_tick(self):
        self.updates.advance()
        self.answer("status", error="Aeos setup is running", temporary=True)
        self.assertIsNone(self.running())
        self.updates.advance()
        self.answer("status", **self.status())
        self.assertIsNone(self.running())

    def test_the_pop_up_stays_closed_once_setup_starts(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True))
        self.assertEqual(self.updates.property("prompt"), "install")
        self.updates.call("install", None)
        self.answer("install")
        self.assertEqual((self.updates.property("prompt"), self.running()), ("", None))
        self.updates.advance()
        self.assertEqual((self.updates.property("prompt"), self.running()), ("", None))
        self.assertGreater(self.prompts()["remindAt"], self.now * 1000)

    def test_recovery_postpones_install_and_notifies_once_when_quiet_ends(self):
        self.set_mode("install")
        self.updates.quiet(True)
        self.updates.advance()
        self.answer("status", **self.status(True), recoveryPending=True)
        self.assertEqual(self.announcements(), [])
        self.updates.quiet(False)
        app.processEvents()
        self.updates.advance()
        self.assertEqual((self.updates.property("prompt"), self.running()), ("", None))
        self.assertEqual(self.announcements(), ["Update postponed"])
        self.updates.call("run", "status")
        self.answer("status", **self.status(True), recoveryPending=False)
        self.assertEqual(self.updates.property("prompt"), "install")

    def test_recovery_starting_after_confirmation_is_not_a_failed_update(self):
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True))
        self.updates.call("install", None)
        self.answer("install", error="Postponed", recoveryPending=True)
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Update postponed"])
        self.assertEqual((self.updates.property("problem"), self.updates.property("prompt")), ("", ""))

    def test_recovery_only_reports_an_install_it_holds_up(self):
        self.set_mode("download")
        self.updates.advance()
        self.answer("status", **self.status(True), recoveryPending=True)
        self.updates.advance()
        self.assertEqual(self.announcements(), [])
        self.updates.call("run", "status")
        self.answer("status", **self.status(True), recoveryPending=False)
        self.updates.advance()
        self.assertEqual(self.announcements(), ["Beta 10 is ready to install"])
    def test_stable_is_offered_once(self):
        self.updates.advance()
        self.answer("status", **{**self.status(), "hasStable": True})
        self.assertEqual(self.updates.property("prompt"), "invitation")
        self.updates.call("answerInvitation", True)
        self.assertEqual(self.saved()["updates"]["channel"], "stable")
        self.settings.change("updates", '{"channel": "beta"}')
        app.processEvents()
        self.answer("status", **{**self.status(), "hasStable": True})
        while self.running():
            self.answer("status", **{**self.status(), "hasStable": True})
        self.assertEqual(self.updates.property("prompt"), "")

    def test_nightly_checks_daily_whatever_was_chosen(self):
        self.set_mode("download", frequency="monthly")
        self.updates.advance()
        self.answer("status", **self.status(checked=90000))
        self.assertIsNone(self.running())
        self.updates.call("run", "status")
        self.answer("status", **self.status(checked=90000, channel="nightly"))
        self.assertEqual(self.running(), "check")

    def test_the_page_offers_what_the_update_needs(self):
        window = self.shell.create("import Aeos.Services\nimport Aeos.Overlays\nSettingsWindow { hotkeys: HotkeyStatus {} section: \"settings\"; page: \"updates\" }")
        window.show()
        window.setProperty("section", "settings")
        window.setProperty("page", "updates")
        self.answer("status", **self.status(False))

        def shown(text):
            return any(item.isVisible() for item in find_items(window, "text", text))

        self.assertTrue(shown("Download") and shown("Beta 10  4.0 MB") and not shown("Install"))
        self.assertFalse(shown("Stable"))
        self.updates.call("run", "download")
        self.assertEqual(self.running(), "download")
        self.process.property("stdout").read.emit('{"received": 1000000, "size": 4000000}')
        app.processEvents()
        self.assertTrue(shown("Downloading 1.0 of 4.0 MB"))
        self.answer("download", **self.status(True))
        self.assertTrue(shown("Install") and not shown("Download"))
        recovery = "Aeos needs to finish an earlier installation. Sign out and back in or run the installer again."
        install = next(item for item in find_items(window, "text", "Install") if item.isVisible())
        self.assertTrue(install.isEnabled() and not shown("Update postponed. " + recovery))
        self.updates.call("run", "status")
        self.answer("status", **self.status(True), recoveryPending=True)
        self.assertFalse(install.isEnabled())
        self.assertTrue(shown("Update postponed. " + recovery))
        self.updates.call("run", "status")
        self.answer("status", **self.status(), recoveryPending=True)
        self.assertTrue(shown(recovery))
        self.updates.call("run", "status")
        self.answer("status", error="Only installed official builds can update.", temporary=False)
        self.assertFalse(shown("Check now"))

    def test_install_prompt_shows_downloaded_notes_without_another_request(self):
        prompt = self.shell.create("import Aeos.Overlays\nUpdatePrompt {}")
        content = prompt.property("contentItem")
        content.setParentItem(self.shell.window.contentItem())
        self.set_mode("install")
        self.updates.advance()
        self.answer("status", **self.status(True, notes="### Fixes\n\n- Ten"))
        self.assertTrue(prompt.property("visible"))
        find_item(content, "text", "What's new").clicked.emit()
        self.assertIsNone(self.running())
        self.assertTrue(find_item(content, "text", "\u2022 Ten").isVisible())

    def test_whats_new_describes_the_installed_build_until_an_update_is_found(self):
        window = self.shell.create("""
            import QtQuick
            import Aeos.Overlays
            Window {
                width: 800; height: 800
                UpdatesSettings { width: 800 }
            }
        """)
        window.show()
        self.answer("status", **self.status())
        self.assertTrue(any(item.isVisible() for item in find_items(window.contentItem(), "text", "What's new")))
        self.updates.call("loadNotes", None)
        self.answer("notes", notes="### Fixes\n\n- Nine")
        self.updates.call("loadNotes", None)
        self.assertIsNone(self.running())
        self.assertEqual(self.updates.property("notesFor"), "Beta 9")
        self.updates.call("run", "check")
        self.answer("check", **self.status(False))
        self.updates.call("loadNotes", None)
        self.answer("notes", notes="### Fixes\n\n- Ten")
        self.assertEqual(self.updates.property("notesFor"), "Beta 10")

    def test_open_notes_follow_a_newer_build(self):
        self.updates.advance()
        self.answer("status", **self.status())
        window = self.shell.create("import Aeos.Overlays\nWhatsNew {}")
        content = window.property("contentItem")
        content.setParentItem(self.shell.window.contentItem())

        def shows(text):
            return any(item.isVisible() for item in find_items(content, "text", text))

        def open_window():
            window.setProperty("visible", True)
            window.shown.emit()

        open_window()
        self.answer("notes", notes="- Nine")
        self.updates.call("run", "check")
        self.answer("check", **self.status(False))
        self.assertTrue(shows("What's new in Beta 10") and shows("Loading...") and not shows("\u2022 Nine"))
        self.answer("notes", notes="- Ten")
        self.assertTrue(shows("\u2022 Ten"))
        # These notes come with the update, so nothing is requested.
        self.updates.call("run", "check")
        self.answer("check", **self.status(False, commit="c" * 40, notes="- Eleven"))
        self.assertTrue(shows("\u2022 Eleven"))
        window.setProperty("visible", False)
        self.updates.call("run", "status")
        self.answer("status", **self.status(False, commit="d" * 40))
        self.assertIsNone(self.running())
        # A request that waited for a check gets the notes of what the check found.
        self.updates.call("run", "check")
        open_window()
        open_window()
        self.answer("check", **self.status(False, commit="e" * 40))
        self.answer("notes", notes="- Twelve")
        self.assertTrue(shows("\u2022 Twelve"))
        self.assertIsNone(self.running())

    def test_notes_are_plain_text(self):
        lines = self.shell.create("""
            import QtQml
            import "Programs/aeos/modules/Aeos/Services/updates.js" as Schedule
            QtObject {
                readonly property string text: JSON.stringify(Schedule.noteLines("One line.\\n\\n### Fixes\\n\\n- Press <kbd>Mod</kbd> in `BSP`, see [Keys](https://x.y).\\n- ![a](https://x.y/a.png)"))
            }
        """, self.shell.settings.parents[1]).property("text")
        self.assertEqual([(line["heading"], line["text"]) for line in json.loads(lines)], [
            (False, "One line."), (True, "Fixes"), (False, "\u2022 Press Mod in BSP, see Keys."), (False, "\u2022 a")])


class CreditsTests(unittest.TestCase):
    def test_the_app_and_the_readme_credit_the_same_projects(self):
        root = Path(__file__).resolve().parents[1]
        section = (root / "README.md").read_text(encoding="utf-8").split("## Acknowledgements")[1].split("\n## ")[0]
        links = {value for group in json.loads(logic.credits()) for credit in group for value in credit.values() if value.startswith("https:")}
        self.assertEqual(links, set(re.findall(r"\((https:[^)]+)\)", section)))
        version = (root / "installer/WAKU_VERSION").read_text(encoding="utf-8").strip()
        self.assertIn(f"https://github.com/JanDeDobbeleer/waku/blob/v{version}/LICENSE", links)


class MonthGridTests(InstalledShellTests):
    def test_the_highlight_follows_the_date_and_the_month_stays(self):
        month = self.shell.create("""
            import QtQuick
            import Aeos.Ui
            MonthGrid {
                readonly property string month: shown.getFullYear() + "-" + (shown.getMonth() + 1)
                readonly property bool isCurrent: now.toDateString() === new Date().toDateString()
                function open(day: string): void { now = new Date(day + "T12:00:00"); monthShift = 2; }
            }
        """)
        for day, shown in ("2020-01-31", "2020-3"), ("2019-12-31", "2020-2"):
            month.open(day)
            self.assertEqual((month.property("month"), month.property("isCurrent")), (shown, False))
            month.followDate()
            self.assertEqual((month.property("month"), month.property("isCurrent")), (shown, True))


class HoverHintTests(InstalledShellTests):
    def test_hints_follow_the_window_corner_setting(self):
        self.shell.window.show()
        QTest.qWaitForWindowExposed(self.shell.window)
        page = self.shell.create("""
            import QtQuick
            import Aeos.Settings
            import Aeos.Theme
            import Aeos.Ui
            Item {
                width: 50; height: 50
                readonly property int expected: Tokens.controlRadius
                readonly property real radius: hint.tip?.contentItem.children[0].radius ?? -1
                function setSquare(applied: bool): void {
                    WindowCorners.update([{ change: "square-corners", applied: applied }]);
                }
                HoverHint { id: hint; text: "Volume"; delay: 0 }
            }
        """)
        page.setSquare(True)
        QTest.mouseMove(self.shell.window, QPoint(10, 10))
        QTest.qWait(50)
        self.assertEqual(page.property("radius"), 0)
        page.setSquare(False)
        self.assertEqual([page.property("radius"), page.property("expected")], [4, 4])


class RecoveryLookTests(InstalledShellTests):
    def test_the_recovery_pop_up_gets_the_resolved_theme_once_its_corners_are_known(self):
        path = self.shell.settings.with_name("recovery-look.json")
        self.shell.create("import QtQuick\nimport Aeos.Services\nItem { property var themeSync: ThemeSync }")
        app.processEvents()
        # Until the agent answers, an earlier file has the right corners.
        self.assertFalse(path.exists())
        corners = next(p for p, c in zip(self.shell.host.processes, self.shell.host.commands) if "square-corners" in c)
        corners.finish('{"ok":true,"square":true}', 0)
        QTest.qWait(50)
        saved = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(saved, {
            "surface": 0x232323, "border": 0x494949, "text": 0xE2E2E2, "textMuted": 0x818181, "accent": 0xD6C99A,
            "font": "Iosevka NF", "fontSize": 13, "square": True,
        })
        custom = {"Mine": {"base": "dustveil", "colors": {"accent": "#00ff7f"}}}
        self.settings.change("look", json.dumps({"customThemes": custom, "theme": "Mine", "font": "Consolas", "fontSize": 16}))
        QTest.qWait(50)
        changed = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(changed, saved | {"accent": 0x00FF7F, "font": "Consolas", "fontSize": 16})
        writes = self.shell.host.writes.count(path)
        self.assertTrue(self.settings.change("look", '{"timeFormat": "HH:mm"}'))
        QTest.qWait(50)
        self.assertEqual(self.shell.host.writes.count(path), writes)


class WallpaperTests(InstalledShellTests):
    """Wallpaper and lock screen requests, answered by the test in place of the agent."""

    def setUp(self):
        super().setUp()
        self.wallpaper = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                readonly property string message: WallpaperChoice.message
                readonly property bool busy: WallpaperChoice.busy
                readonly property bool offersLockScreenSettings: WallpaperChoice.offersLockScreenSettings
                property var themeSync: ThemeSync
                function apply(path: string): void { WallpaperChoice.apply(path); }
            }
        """)
        app.processEvents()
        self.answered = 0
        self.settle()

    def settle(self):
        """Answers theme color requests, so only wallpaper requests stay waiting."""
        app.processEvents()
        for process, command in self.started():
            if process.property("running") and command[0] == "theme":
                process.finish('{"ok": true}', 0)
        app.processEvents()

    def started(self):
        return [(p, c[1:-1]) for p, c in zip(self.shell.host.processes, self.shell.host.commands)]

    def requests(self):
        return [command for _, command in self.started() if command[0] not in ("theme", "square-corners")]

    def answer(self, **reply):
        process = [process for process, command in self.started() if command == self.requests()[-1]][-1]
        self.assertTrue(process.property("running"))
        process.finish(json.dumps(reply), 0 if reply["ok"] else 1)
        app.processEvents()

    def test_confirms_only_after_windows_shows_the_wallpaper(self):
        self.wallpaper.apply("C:/new.png")
        self.answer(ok=True, current="C:\\old.png")
        QTest.qWait(400)
        self.assertEqual(self.requests(), [["prepare-wallpaper", "C:/new.png"]])
        self.assertTrue(self.wallpaper.property("busy"))
        self.shell.host.shown_wallpaper = "C:\\new.png"
        QTest.qWait(300)
        self.assertEqual(self.requests()[1:], [["confirm-wallpaper"]])
        self.answer(ok=True)
        self.assertEqual(self.wallpaper.property("message"), "Wallpaper applied.")
        self.assertFalse(self.wallpaper.property("busy"))

    def test_only_failures_use_the_error_color(self):
        self.shell.install_wallpapers(json.loads(logic.builtInThemes()))
        page = self.shell.create("""
            import QtQuick
            import Aeos.Theme
            import Aeos.Overlays
            WallpaperPage {
                width: 800
                readonly property color error: Colors.error
                readonly property color normal: Colors.text
            }
        """)
        for ok, message, color in ((False, "Windows did not apply the wallpaper", "error"), (True, "Wallpaper applied.", "normal")):
            self.shell.host.shown_wallpaper = "C:/new.png"
            self.wallpaper.apply("C:/new.png")
            self.answer(ok=True, current="C:/new.png")
            self.answer(ok=ok, error=message)
            self.assertEqual(find_item(page, "text", message).property("color"), page.property(color))

    def test_applies_over_a_wallpaper_waku_and_the_agent_see_differently(self):
        self.shell.host.shown_wallpaper = "C:/mine.png"
        self.wallpaper.apply("C:/new.png")
        self.answer(ok=True, current="C:/other.png")
        # It waits for Windows only after setting the wallpaper.
        self.assertEqual(len(self.requests()), 1)
        self.shell.host.shown_wallpaper = "C:/new.png"
        QTest.qWait(300)
        self.assertEqual(self.requests()[1:], [["confirm-wallpaper"]])

    def test_applies_over_a_solid_color(self):
        self.shell.host.shown_wallpaper = ""
        self.wallpaper.apply("C:/new.png")
        self.answer(ok=True, current="")
        self.assertTrue(self.wallpaper.property("busy"))
        self.shell.host.shown_wallpaper = "C:/new.png"
        QTest.qWait(300)
        self.assertEqual(self.requests()[1:], [["confirm-wallpaper"]])

    def test_confirms_after_waku_stops_waiting_for_windows(self):
        self.wallpaper.apply("C:/new.png")
        self.answer(ok=True, current="C:\\old.png")
        QTest.qWait(3000)
        self.assertEqual(len(self.requests()), 1)
        QTest.qWait(900)
        self.assertEqual(self.requests()[1:], [["confirm-wallpaper"]])

    def test_a_refused_wallpaper_changes_no_desktop_unless_the_agent_set_the_only_one(self):
        self.shell.host.wallpaper_accepted = False
        for shown, expected in (("C:/old.png", []), ("C:/new.png", ["C:/new.png"])):
            self.shell.host.shown_wallpaper = shown
            self.wallpaper.apply("C:/new.png")
            self.answer(ok=True, current=shown)
            self.assertEqual(self.shell.host.current_desktop_sets, expected)
            self.assertEqual(self.requests()[-1], ["confirm-wallpaper"])
            self.answer(ok=True)

    def test_the_wallpaper_applies_without_a_lock_screen_to_restore(self):
        self.settings.change("look", '{"lockScreenSync": true}')
        app.processEvents()
        self.shell.host.shown_wallpaper = "C:/new.png"
        for error in "Not found", None:
            self.wallpaper.apply("C:/new.png")
            self.answer(ok=True, current="C:/new.png", lockScreenError=error)
            self.answer(ok=True)
            self.assertEqual("unchanged: Not found" in self.wallpaper.property("message"), error is not None)
            self.assertTrue(self.wallpaper.property("offersLockScreenSettings"))

    def test_lock_screen_sync_asks_to_check_the_lock_screen(self):
        self.settings.change("look", '{"lockScreenSync": true}')
        app.processEvents()
        self.wallpaper.apply("C:/new.png")
        self.assertEqual(self.requests(), [["prepare-wallpaper", "C:/new.png", "--lock-screen"]])
        self.shell.host.shown_wallpaper = "C:/new.png"
        self.answer(ok=True, current="C:/new.png")
        self.answer(ok=True)
        self.assertEqual(self.wallpaper.property("message"), "Wallpaper applied. Check the lock screen in Windows Settings.")
        self.assertTrue(self.wallpaper.property("offersLockScreenSettings"))
        self.settings.change("look", '{"lockScreenSync": false}')
        app.processEvents()
        self.answer(ok=True)
        self.assertFalse(self.wallpaper.property("offersLockScreenSettings"))

    def test_setup_turns_on_both_sync_options_with_one_request(self):
        self.shell.host.shown_wallpaper = "C:/old.png"
        self.settings.change("look", '{"lockScreenSync": true}')
        self.settle()
        self.assertEqual(self.requests(), [])
        self.settings.change("look", '{"wallpaperSync": true}')
        self.settle()
        self.assertEqual([(request[0], request[2:]) for request in self.requests()], [("prepare-wallpaper", ["--lock-screen"])])

    def test_a_lock_screen_without_a_picture_offers_its_settings(self):
        self.settings.change("look", '{"lockScreenSync": true}')
        app.processEvents()
        self.wallpaper.apply("C:/new.png")
        self.answer(ok=False, error="Choose a picture in Settings > Lock screen first")
        self.assertTrue(self.wallpaper.property("offersLockScreenSettings"))

    def test_a_theme_switch_changes_the_wallpaper_once(self):
        colors = {"accent": "#111111", "border": "#222222", "bar": "#333333", "text": "#444444"}
        custom = {"One": {"base": "dustveil", "colors": colors}, "Two": {"base": "dracula", "colors": colors}}
        self.shell.host.shown_wallpaper = "C:/Programs/aeos/wallpapers"
        self.settings.change("look", json.dumps({"customThemes": custom, "theme": "One"}))
        self.settle()
        self.settings.change("look", '{"wallpaperSync": true}')
        self.settle()
        for theme, image in (("Two", "dracula.png"), ("gruvbox-dark", "gruvbox-dark.png")):
            self.answer(ok=False, error="")
            before = len(self.requests())
            self.settings.change("look", json.dumps({"theme": theme}))
            self.settle()
            self.assertEqual([request[1].split("/")[-1] for request in self.requests()[before:]], [image])

    def test_startup_only_replaces_a_wallpaper_from_before_the_last_sync(self):
        theme_sync = self.wallpaper.property("themeSync")

        def start():
            before = len(self.requests())
            theme_sync.setProperty("sentTheme", "")
            theme_sync.sync()
            self.settle()
            return [request[1].split("/")[-1] for request in self.requests()[before:]]

        self.shell.host.shown_wallpaper = "C:/original.png"
        self.settings.change("look", '{"wallpaperSync": true, "theme": "dracula"}')
        self.settle()
        while self.wallpaper.property("busy"):
            self.answer(ok=False, error="")
        self.assertEqual(self.current()["look"]["syncedTheme"], "")
        self.assertEqual(start(), ["dracula.png"])
        self.shell.host.shown_wallpaper = self.requests()[-1][1]
        self.answer(ok=True, current="C:/original.png")
        self.answer(ok=True)
        self.assertEqual(self.current()["look"]["syncedTheme"], "dracula")

        self.shell.host.shown_wallpaper = "C:/mine.png"
        self.assertEqual(start(), [])
        self.settings.change("look", '{"syncedTheme": ""}')
        self.shell.host.shown_wallpaper = str(self.shell.config_home / "wallpapers/dracula/dracula.png")
        self.assertEqual(start(), [])
        self.assertEqual(self.current()["look"]["syncedTheme"], "dracula")

    def test_the_original_wallpaper_is_restored_only_once_sync_is_off(self):
        self.shell.install_wallpapers(json.loads(logic.builtInThemes()))
        self.settings.change("look", '{"wallpaperSync": true}')
        self.settle()
        self.answer(ok=False, error="")
        page = self.shell.create("import Aeos.Overlays\nWallpaperPage { width: 800 }")
        for writable, expected in (False, []), (True, [["revert", "lock-screen"]]):
            self.shell.host.writable = writable
            before = len(self.requests())
            find_item(page, "text", "Restore original").clicked.emit()
            app.processEvents()
            self.assertEqual(self.requests()[before:], expected)
            self.assertEqual(self.current()["look"]["wallpaperSync"], not writable)
            self.assertEqual(find_item(page, "text", "Can't save settings. Check folder permissions.") is None, writable)

    def test_a_failed_lock_screen_restore_is_reported_and_tried_again(self):
        self.shell.install_wallpapers(json.loads(logic.builtInThemes()))
        self.settings.change("look", '{"wallpaperSync": true, "lockScreenSync": true}')
        self.settle()
        while self.wallpaper.property("busy"):
            self.answer(ok=False, error="")
        page = self.shell.create("import Aeos.Overlays\nWallpaperPage { width: 800 }")
        for ok, message in (False, "Access denied"), (True, "Original wallpaper restored."):
            before = len(self.requests())
            find_item(page, "text", "Restore original").clicked.emit()
            app.processEvents()
            self.answer(ok=ok, error="" if ok else message)
            self.answer(ok=True)
            self.answer(ok=True)
            self.assertEqual([request[1] for request in self.requests()[before:]], ["lock-screen", "all-desktops-wallpaper", "wallpaper"])
            self.assertEqual(self.wallpaper.property("message"), message)
            self.assertEqual(self.wallpaper.property("offersLockScreenSettings"), not ok)
            self.assertFalse(self.wallpaper.property("busy"))

    def test_revert_all_stops_wallpaper_sync_only_if_the_agent_reverted(self):
        page = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                function revertAll(): void { status.run(["revert-all"]); }
                WindowsStatus { id: status }
            }
        """)
        failed = {"change": "recall", "error": "Access denied"}
        for reply, stops in (
            (None, False),
            ({"ok": False, "error": "Agent unavailable"}, False),
            ({"ok": True, "failed": []}, True),
            ({"ok": False, "error": "x", "failed": [failed]}, True),
        ):
            with self.subTest(reply=reply):
                self.settings.change("look", '{"wallpaperSync": true, "lockScreenSync": true}')
                self.settle()
                page.revertAll()
                process = [process for process, command in self.started() if command == ["revert-all"]][-1]
                process.finish(json.dumps(reply) if reply else "", 0 if reply and reply["ok"] else 1)
                app.processEvents()
                look = self.current()["look"]
                self.assertEqual([look["wallpaperSync"], look["lockScreenSync"]], [not stops] * 2)
                for other in self.shell.host.processes:
                    if other.property("running"):
                        other.finish('{"ok": false, "error": "x"}', 1)
                app.processEvents()

    def test_a_change_repeats_after_turning_on_system_protection(self):
        page = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                readonly property bool offered: status.needsProtection !== null
                function applyChange(): void { status.run(["apply", "--group", "ai"]); }
                function turnOn(): void { status.enableProtection(); }
                WindowsStatus { id: status }
            }
        """)
        off = '{"ok": false, "error": "paint-ai: System Protection is off. Turn it on and try again.", "failed": []}'

        def finish(command, reply):
            process = [process for process, started in self.started() if started == command and process.property("running")][-1]
            process.finish(reply, 0 if json.loads(reply)["ok"] else 1)
            app.processEvents()

        for answer in '{"ok": true}', '{"ok": false, "error": "Could not turn on System Protection"}':
            with self.subTest(answer=answer):
                page.applyChange()
                finish(["apply", "--group", "ai"], off)
                self.assertTrue(page.property("offered"))
                finish(["config"], '{"ok": true, "changes": [], "diagnosticDataOff": true}')
                self.assertTrue(page.property("offered"))
                before = len(self.started())
                page.turnOn()
                finish(["enable-system-protection"], answer)
                commands = [command for _, command in self.started()[before:]]
                self.assertFalse(page.property("offered"))
                if json.loads(answer)["ok"]:
                    self.assertEqual(commands, [["enable-system-protection"], ["apply", "--group", "ai"]])
                    finish(["apply", "--group", "ai"], '{"ok": true}')
                    finish(["config"], '{"ok": true, "changes": [], "diagnosticDataOff": true}')
                else:
                    self.assertEqual(commands, [["enable-system-protection"]])


class AgendaTests(unittest.TestCase):
    def test_a_day_lists_its_own_tasks_in_order(self):
        def task(id, date, time="", priority="", done=False):
            return dict(id=id, title=id, date=date, time=time, priority=priority, done=done)
        tasks = json.dumps([
            task("done", "2028-02-29", done=True), task("undated", ""), task("low", "2028-02-29", priority="Low"),
            task("other", "2028-03-01"), task("high", "2028-02-29", priority="High"), task("early", "2028-02-29", "08:00"),
        ])
        self.assertEqual(logic.dayTasks(tasks, "2028-02-29"), "early,high,low,done")
        self.assertEqual(logic.dayTasks(tasks, "2028-03-02"), "")
        self.assertEqual(logic.taskDates(tasks), "2028-02-29,2028-03-01")

    def test_due_order_and_filters(self):
        tasks = [dict(id=str(i), title="task", done=i == 3, priority=priority,
                      date="2028-02-29" if i else "", time="")
                 for i, priority in enumerate(["High", "Low", "High", ""])]
        self.assertEqual(logic.sortedTasks(json.dumps(tasks), "Active"), "2,1,0")
        self.assertEqual(logic.sortedTasks(json.dumps(tasks), "Done"), "3")
        for changes in {"date": "2027-02-29"}, {"id": "0"}:
            changed = [tasks[0], {**tasks[1], **changes}, *tasks[2:]]
            self.assertEqual(logic.sortedTasks(json.dumps(changed), "All"), "invalid", changes)


def weather_response():
    return dict(
        current=dict(temperature_2m=7, relative_humidity_2m=70, weather_code=0, is_day=0, wind_speed_10m=9, wind_direction_10m=315),
        daily=dict(time=["2026-12-31"] + [f"2027-01-0{i}" for i in range(1, 7)],
                   temperature_2m_max=[10, 8.6, 7, 6, 5, 4, 3],
                   temperature_2m_min=[2, -1.8, -2, -3, -4, -5, -6],
                   weather_code=[3, 61, 2, 1, 3, 71, 0]))


class WeatherTests(unittest.TestCase):
    def setUp(self):
        self.response = weather_response()

    def test_five_days_after_today_keep_the_city_dates_and_conditions(self):
        forecast = json.loads(logic.forecast(json.dumps(self.response)))
        self.assertEqual(forecast["high"], 10)
        days = forecast["days"]
        self.assertEqual([day["date"] for day in days], self.response["daily"]["time"][1:6])
        self.assertEqual((days[0]["high"], days[0]["low"], days[0]["summary"]), (9, -2, "Rain"))
        self.assertEqual(days[-1]["summary"], "Snow")

    def test_clear_icon_changes_at_night(self):
        night = json.loads(logic.forecast(json.dumps(self.response)))
        self.response["current"]["is_day"] = 1
        day = json.loads(logic.forecast(json.dumps(self.response)))
        self.assertNotEqual(day["glyph"], night["glyph"])

    def test_wind_direction_is_where_the_wind_blows(self):
        for source, speed, direction in ((0, 9, "S"), (270, 9, "E"), (315, 9, "SE"), (359, 9, "S"), (23, 9, "SW"), (270, 0.4, "")):
            self.response["current"].update(wind_direction_10m=source, wind_speed_10m=speed)
            forecast = json.loads(logic.forecast(json.dumps(self.response)))
            self.assertEqual(forecast["windDirection"], direction, source)

    def test_wind_speed_is_rounded(self):
        for speed, shown in (9.4, 9), (9.6, 10):
            self.response["current"]["wind_speed_10m"] = speed
            self.assertEqual(json.loads(logic.forecast(json.dumps(self.response)))["wind"], shown)

    def test_reject_incomplete_forecasts(self):
        self.response["daily"]["temperature_2m_min"][3] = None
        self.assertEqual(logic.forecast(json.dumps(self.response)), "invalid")


class TimerTests(unittest.TestCase):
    def test_recover_once_and_keep_stopwatch(self):
        state = dict(period="focus", session=4, deadline=100, paused=0, task="a", started=10, elapsed=40)
        self.assertEqual(json.loads(logic.recover(json.dumps(state), 99)), state)
        recovered = logic.recover(json.dumps(state), 1000)
        self.assertEqual(json.loads(recovered), dict(state, period="longBreak", deadline=0))
        self.assertEqual(logic.recover(recovered, 2000), recovered)
        # A period ends exactly at its deadline.
        self.assertEqual(logic.recover(json.dumps(state), 100), recovered)
        self.assertEqual(logic.recover(json.dumps(dict(state, paused=50)), 99), "invalid")


class UpdateScheduleTests(unittest.TestCase):
    def test_failed_requests_wait_twice_as_long_up_to_a_day(self):
        self.assertEqual([logic.retryHours(failures) for failures in (1, 2, 3, 7, 8, 20)], [0.25, 0.5, 1, 16, 24, 24])

    def test_a_check_is_due_after_a_day_or_if_the_clock_went_back(self):
        day = 86400
        for checked, due in (0, True), (1, False), (day, False), (day + 1, True):
            self.assertEqual(logic.isDue(checked, day), due, checked)


class CalendarTests(unittest.TestCase):
    def test_iso_week_at_year_edges(self):
        # 2026-01-01 is a Thursday, so it starts week 1. 2027-01-01 is a Friday in week 53.
        cases = [((2026, 0, 1), 1), ((2025, 11, 29), 1), ((2026, 11, 31), 53), ((2027, 0, 3), 53),
                 ((2027, 0, 4), 1), ((2026, 11, 12), 50)]
        for (year, month, day), week in cases:
            with self.subTest(date=(year, month, day)):
                self.assertEqual(logic.isoWeek(year, month, day), week)

    def test_month_grid_starts_on_the_first_day_of_the_week(self):
        monday = json.loads(logic.monthWeeks(2026, 11, 1))
        self.assertEqual(monday[0]["days"][0], {"year": 2026, "month": 10, "day": 30, "inMonth": False})
        self.assertEqual(monday[0]["days"][1]["day"], 1)
        self.assertEqual([row["week"] for row in monday], [49, 50, 51, 52, 53])
        sunday = json.loads(logic.monthWeeks(2026, 11, 0))
        self.assertEqual(sunday[0]["days"][0]["day"], 29)
        self.assertEqual(sunday[0]["days"][2]["day"], 1)

    def test_month_grid_has_only_the_rows_it_needs(self):
        # February 2027 starts on a Monday. August 2026 starts on a Saturday and has 31 days.
        self.assertEqual(len(json.loads(logic.monthWeeks(2027, 1, 1))), 4)
        self.assertEqual(len(json.loads(logic.monthWeeks(2026, 7, 1))), 6)

    def test_day_progress_and_greeting(self):
        self.assertEqual(logic.dayProgress(2026, 11, 12, 0, 0), 0)
        self.assertAlmostEqual(logic.dayProgress(2026, 11, 12, 18, 0), 0.75)
        self.assertEqual(logic.greeting(9, "Kieran"), "Good morning, Kieran")
        self.assertEqual(logic.greeting(23, ""), "Good evening")


class LayoutTests(unittest.TestCase):
    def test_layout_ids_get_readable_names(self):
        self.assertEqual(logic.layoutName("mainStack"), "Main + Stack")
        self.assertEqual(logic.layoutShortName("mainStack"), "M+S")
        self.assertEqual(logic.layoutShortName("bsp"), "BSP")
        self.assertEqual(logic.layoutName("monocle"), "Monocle")
        self.assertEqual(logic.layoutName("float"), "Float")
        self.assertEqual(logic.layoutName("spiral"), "spiral")


class LauncherTests(unittest.TestCase):
    def test_run_as_admin_requires_a_supported_app(self):
        self.assertTrue(logic.canRunAsAdmin(json.dumps({"id": "terminal", "actions": [{"id": "admin"}]})))
        self.assertTrue(logic.canRunAsAdmin(json.dumps({"target": r"C:\Start Menu\BCUninstaller.lnk"})))
        for entry in [None, {"id": "store", "actions": []}, {"target": "steam://rungameid/42"},
                      {"power": "shutdown"}, {"surface": "settings"}, {"result": 4}, {"name": "Run: dir"}]:
            self.assertFalse(logic.canRunAsAdmin(json.dumps(entry)), entry)

    def test_calculator(self):
        for query, result in {"(-2 + .5) * 4": "-6", "2^3^2": "512", "-2^2": "-4", "2^-2": "0.25",
                              "0.1 + 0.2": "0.3", "3*0": "0"}.items():
            self.assertEqual(logic.calculate(query), result, query)
        for query in ("123", "1/0", "1+", "2 3+1", "1..2+2", "(1+2", ">1+2", "Math.random()"):
            self.assertEqual(logic.calculate(query), "", query)

    def test_run_prefixes(self):
        self.assertEqual(json.loads(logic.parseRun(">>  git status ")), {"terminal": True, "command": "git status"})
        self.assertEqual(json.loads(logic.parseRun(">ipconfig /flushdns")), {"terminal": False, "command": "ipconfig /flushdns"})
        self.assertEqual(json.loads(logic.parseRun(">")), {"terminal": False, "command": ""})
        self.assertIsNone(json.loads(logic.parseRun("notepad >")))

    def test_actions_join_apps_by_word(self):
        self.assertEqual(logic.entryNames(["Steam"], ""), "Steam")
        self.assertEqual(logic.entryNames(["Steam"], "s"), "Steam,Aeos settings,Sleep,Sign out,Shut down")
        self.assertEqual(logic.entryNames(["Steam"], "  SH"), "Shut down,Steam")
        self.assertEqual(logic.entryNames(["Admin tools"], "aeos"), "Aeos settings,Admin tools")
        self.assertEqual(logic.entryNames([], "menu"), "Power menu")
        self.assertEqual(logic.entryNames([], "central command"), "Central Command")


class SteamTests(unittest.TestCase):
    def test_steam_shortcuts_become_games(self):
        text = "[InternetShortcut]\r\nIDList=\r\nURL=steam://rungameid/570\r\nIconFile=C:\\Steam\\games\\a.ico\r\n"
        self.assertEqual(json.loads(logic.steamGame("Path of Exile 2.url", text)),
                         {"name": "Path of Exile 2", "target": "steam://rungameid/570", "icon": "file:///C:/Steam/games/a.ico"})
        self.assertEqual(json.loads(logic.steamGame("Dota 2.url", "URL=steam://rungameid/570"))["icon"], "")
        for other in ("URL=https://example.com", "URL=steam://rungameid/570 & calc", ""):
            self.assertIsNone(json.loads(logic.steamGame("x.url", other)), other)

    def test_uninstaller_apps_come_back_but_uninstall_entries_stay_hidden(self):
        paths = ["C:\\Users\\a\\Programs\\Tools\\Revo Uninstaller.lnk\r",
                 "C:\\ProgramData\\Programs\\BCUninstaller\\BCUninstaller.lnk",
                 "C:\\ProgramData\\Programs\\BCUninstaller\\Uninstall BCUninstaller.lnk",
                 "C:\\ProgramData\\Programs\\Uninstaller-undo script changes.lnk",
                 "C:\\ProgramData\\Programs\\revo uninstaller.lnk", "File Not Found", ""]
        self.assertEqual(json.loads(logic.missedApps(paths)),
                         [["BCUninstaller", "C:\\ProgramData\\Programs\\BCUninstaller\\BCUninstaller.lnk"],
                          ["Revo Uninstaller", "C:\\Users\\a\\Programs\\Tools\\Revo Uninstaller.lnk"]])

    def test_extras_match_every_word_and_skip_listed_apps(self):
        games = ["Dota 2", "Path of Exile 2"]
        self.assertEqual(logic.extraMatches(games, [], ""), "Dota 2,Path of Exile 2")
        self.assertEqual(logic.extraMatches(games, [], "  exile PATH"), "Path of Exile 2")
        self.assertEqual(logic.extraMatches(games, ["dota 2", "PATH of exile 2"], ""), "")
        self.assertEqual(logic.extraMatches(games, ["dota 2"], "2"), "Path of Exile 2")


class SwitcherTests(unittest.TestCase):
    def test_recent_windows_come_first(self):
        self.assertEqual(logic.remember([3, 1, 2], 2), "2,3,1")
        self.assertEqual(logic.remember([], 5), "5")
        self.assertEqual(logic.switcherOrder([2, 9, 1], [1, 3, 2, 4]), "2,1,3,4")

    def test_selection_wraps(self):
        self.assertEqual(logic.switcherStep(0, 3, -1), 2)
        self.assertEqual(logic.switcherStep(2, 3, 1), 0)
        self.assertEqual(logic.switcherStep(0, 0, 1), -1)


class SwitcherClickTests(InstalledShellTests):
    def test_a_click_switches_and_releasing_alt_afterward_does_nothing(self):
        switcher = self.shell.create("""
            import waku.services as S
            import Aeos.Overlays
            WindowSwitcher {
                readonly property real activated: S.WindowControl.activated
                windows: [7, 8, 9].map(hwnd => ({ hwnd, title: "Window " + hwnd, icon: "" }))
                selected: 1
                visible: true
            }
        """)
        content = switcher.property("contentItem")
        content.setParentItem(self.shell.window.contentItem())
        self.shell.window.resize(int(content.width()), int(content.height()))
        self.shell.window.show()
        app.processEvents()
        title = find_item(content, "text", "Window 9")
        point = title.mapToScene(QPointF(5, 5)).toPoint()
        QTest.mouseClick(self.shell.window, Qt.MouseButton.LeftButton, Qt.KeyboardModifier.AltModifier, point)
        self.assertEqual((switcher.property("activated"), switcher.property("visible")), (9, False))
        switcher.step("commit")
        self.assertEqual(switcher.property("activated"), 9)

    def test_alt_tab_starts_on_the_latest_window_if_it_cannot_have_the_focus(self):
        switcher = self.shell.create("""
            import Aeos.Overlays
            import Aeos.Services
            WindowSwitcher {
                visible: false
                history: [7, 8]
                function use(active: int, minimized: bool): void {
                    const windows = [8, 7].map(hwnd => ({ hwnd, title: "", minimized: minimized && hwnd === 7 }));
                    WorkspaceState.monitors = [{ active, workspaces: [{ number: 1, windows }, { number: 2, windows: [] }] }];
                }
            }
        """)
        for active, minimized, step, expected in (
            (1, False, "next", 1), (2, False, "next", 0), (1, True, "next", 0), (2, False, "previous", 1),
        ):
            with self.subTest(active=active, minimized=minimized, step=step):
                switcher.use(active, minimized)
                switcher.step(step)
                self.assertEqual(switcher.property("selected"), expected)
                switcher.step("cancel")


class SelectedDayTests(InstalledShellTests):
    def test_the_calendar_follows_today_and_keeps_a_picked_day(self):
        agenda = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                readonly property string day: Agenda.selectedDay
                function sleepSince(date: string): void { Agenda.today = date; }
                function select(date: string): void { Agenda.select(date); }
                function follow(): void { Agenda.followDate(); }
            }
        """)
        today = agenda.property("day")
        yesterday = "2000-01-01"
        agenda.select(yesterday)
        agenda.follow()
        self.assertEqual(agenda.property("day"), yesterday)
        agenda.sleepSince(yesterday)
        agenda.follow()
        self.assertEqual(agenda.property("day"), today)


class CalendarPageTests(InstalledShellTests):
    def setUp(self):
        super().setUp()
        self.agenda = self.shell.create("""
            import QtQuick
            import Aeos.Services
            Item {
                readonly property string day: Agenda.selectedDay
                function select(date: string): void { Agenda.select(date); }
                function sleepSince(date: string): void { Agenda.today = date; }
            }
        """)
        self.today = self.agenda.property("day")
        self.page = self.shell.create("import Aeos.Overlays\nCalendarPage { width: 900; height: 640 }")
        self.month = next(item for item in self.items(self.page) if item.property("monthShift") is not None)

    def items(self, root):
        yield root
        for child in root.childItems():
            yield from self.items(child)

    def shown(self):
        return self.month.property("shown").toString("yyyy-MM")

    def leave_open_since(self, day, browsed):
        self.agenda.select(day)
        self.month.setProperty("now", QDateTime.fromString(day + "T12:00:00", Qt.DateFormat.ISODate))
        self.month.setProperty("monthShift", browsed)
        self.agenda.sleepSince(day)

    def test_midnight_moves_the_selection_and_keeps_the_month_on_screen(self):
        for browsed, expected in (0, "2020-01"), (1, "2020-02"), (2, "2020-03"):
            self.leave_open_since("2020-01-31", browsed)
            self.assertEqual(self.shown(), expected)
            self.month.followDate()
            self.assertEqual((self.shown(), self.agenda.property("day")), (expected, self.today))

    def test_reopening_and_picking_a_day_show_its_month(self):
        self.leave_open_since("2020-01-31", 0)
        self.page.setProperty("visible", False)
        self.page.setProperty("visible", True)
        self.assertEqual((self.shown(), self.agenda.property("day")), (self.today[:7], self.today))
        self.month.picked.emit("2020-03-01")
        self.assertEqual(self.shown(), "2020-03")


class TaskPageTests(InstalledShellTests):
    def test_completing_a_task_keeps_an_edit_made_in_the_file(self):
        path = self.shell.settings.parent / "tasks.json"
        path.parent.mkdir(exist_ok=True)
        task = {"id": "a", "title": "Old", "priority": "", "date": "", "time": "", "done": False}
        path.write_text(json.dumps([task]))
        page = self.shell.create("import Aeos.Overlays\nTaskPage { width: 900; height: 640; filter: 'All' }")
        self.shell.window.show()
        app.processEvents()
        for hint, done in ("Complete", True), ("Reopen", False):
            title = f"New before {hint}"
            path.write_text(json.dumps([{**json.loads(path.read_text())[0], "title": title}]))
            find_item(page, "hint", hint).clicked.emit()
            QTest.qWait(50)  # The list draws its rows with the next frame.
            self.assertEqual(json.loads(path.read_text()), [{**task, "title": title, "done": done}])


    def test_an_emptied_file_is_never_overwritten(self):
        path = self.shell.settings.parent / "tasks.json"
        store = self.shell.create("""
            import QtQml
            import Aeos.Services
            QtObject {
                readonly property bool ready: Agenda.tasks.ready
                function changed(): void { Agenda.tasks.fileChanged(); }
            }
        """)
        self.assertTrue(store.property("ready"))
        path.parent.mkdir(exist_ok=True)
        path.write_text("")
        store.changed()
        self.assertFalse(store.property("ready"))


class LaunchTests(unittest.TestCase):
    def test_a_focused_window_is_matched_to_the_app_that_owns_it(self):
        def shortcut(target):
            return {"isStoreApp": False, "aumid": "", "command": [target, "--flag"]}

        store = {"isStoreApp": True, "aumid": "Spotify_1!App", "command": ["explorer.exe", "shell:AppsFolder\\Spotify_1!App"]}
        firefox = {"exe": "firefox.exe", "uniqueId": "aumid:308046B0AF4A39CB"}
        explorer = {"exe": "explorer.exe", "uniqueId": "explorer:C:\\"}
        for window, entry, expected in (
            (firefox, shortcut("C:\\Program Files\\Mozilla Firefox\\Firefox.exe"), True),
            (firefox, shortcut("C:\\Windows\\notepad.exe"), False),
            ({"exe": "Spotify.exe", "uniqueId": "aumid:spotify_1!app"}, store, True),
            (explorer, store, False),
            ({"exe": "Discord.exe", "uniqueId": "path:c:\\discord.exe"}, shortcut("C:\\Discord\\Update.exe"), False),
            (None, store, False),
            (firefox, None, False),
        ):
            self.assertEqual(logic.belongsTo(json.dumps(window), json.dumps(entry)), expected, (window, entry))


class OverviewTests(unittest.TestCase):
    def test_a_refresh_keeps_the_entry_the_user_moved_to(self):
        lists = [[1, 2], [], [3]]
        for moved, focused, active, expected in (
            ([], 2, 3, 1), ([], 9, 3, 3), ([], 9, 7, -1),
            ([3, 3], 2, 1, 3), ([1, 3], 2, 1, 3), ([2, 0], 2, 1, 2), ([3, 8], 2, 1, 3), ([7, 8], 2, 1, 1),
        ):
            self.assertEqual(logic.selection(lists, moved, focused, active), expected, moved)

    def test_empty_workspaces_get_an_entry_and_windows_keep_the_taskbar_icon(self):
        self.assertEqual(logic.overviewEntries([[2, 9], [], [1]], [1, 2, 3]), "1:2w2,1:9t9,2:-,3:1w1")

    def test_up_and_down_jump_to_a_workspace(self):
        lists = [[1, 2], [], [3]]
        self.assertEqual(logic.workspaceStep(lists, 1, 1), 2)
        self.assertEqual(logic.workspaceStep(lists, 3, 1), 0)
        self.assertEqual(logic.workspaceStep(lists, 0, -1), 3)
        self.assertEqual(logic.workspaceStep(lists, 9, 1), -1)

    def test_alt_tab_adds_windows_of_hidden_workspaces(self):
        self.assertEqual(logic.merged([1, 2], [2, 5]), "1i,2i,5")


class WorkspaceTests(unittest.TestCase):
    def test_pills_hide_empty_workspaces_except_the_shown_one(self):
        lists = [[1], [], [], [2], [], [], [], [], []]
        self.assertEqual(logic.pills(lists, 3), "1,3*,4")
        self.assertEqual(logic.pills(lists, 1), "1*,4")

    def test_the_wheel_steps_through_pills_and_wraps(self):
        lists = [[1], [], [], [2], [], [], [], [], []]
        self.assertEqual(logic.wheelTarget(lists, 1, 1), 4)
        self.assertEqual(logic.wheelTarget(lists, 4, 1), 1)
        self.assertEqual(logic.wheelTarget(lists, 1, -1), 4)
        self.assertEqual(logic.wheelTarget([[]] * 9, 1, 1), -1)


class KeysTests(unittest.TestCase):
    def test_categories_and_search(self):
        self.assertEqual(logic.shortcutRows("windows", ""), "close")
        self.assertEqual(logic.shortcutRows("apps", ""), "notes")
        self.assertEqual(logic.shortcutRows("windows", "notes"), "notes")
        self.assertEqual(logic.shortcutRows("windows", "WIN+2"), "workspace-2")
        self.assertEqual(logic.shortcutRows("apps", "workspaces"), "workspace-2")
        self.assertEqual(logic.shortcutRows("apps", "  "), "notes")

    def test_the_overview_lists_only_shortcuts_in_use_under_their_category(self):
        panel = "Aeos Panels|Toggle keyboard shortcuts Win Shift /"
        notes = "Apps and Commands|Notes Alt ["
        self.assertEqual(logic.shortcutOverview(""),
                         f"Workspaces|Go to workspace 2 Win 2|{panel}|send Escape Caps Lock|{notes}")
        for query in "win+shift+/", "WIN+SHIFT+SLASH", "keyboard":
            self.assertEqual(logic.shortcutOverview(query), panel)
        self.assertEqual(logic.shortcutOverview("notes"), notes)
        self.assertEqual(logic.shortcutOverview("close"), "")

    def test_overrides_drop_defaults_and_keep_disabled_actions(self):
        self.assertEqual(json.loads(logic.withShortcut("{}", "Win+Shift+Q")), {"close": "Win+Shift+Q"})
        self.assertEqual(json.loads(logic.withShortcut('{"close":"Win+Shift+Q"}', "Win+Q")), {})
        self.assertEqual(json.loads(logic.withShortcut("{}", None)), {"close": None})

    def test_bindings_and_shell_actions_load(self):
        overrides = {"keys": {"bindings": {"close": None, "notes": "Win+Shift+N"}},
                     "shellActions": {"notes": {"name": "Notes", "type": "app", "target": "Microsoft.WindowsNotepad"}}}
        actual = json.loads(logic.resolve(defaults, json.dumps(overrides)))
        self.assertEqual(actual["keys"], {"modifier": "win", "bindings": {"close": None, "notes": "Win+Shift+N"}})
        self.assertEqual(actual["shellActions"]["notes"]["type"], "app")
        for bad in ('{"keys":{"bindings":{"Close":"Win+Q"}}}', '{"keys":{"bindings":{"close":3}}}',
                    '{"shellActions":{"x":{"name":"X","type":"script","target":"a"}}}',
                    '{"shellActions":{"x":{"name":" ","type":"command","target":"a"}}}',
                    '{"shellActions":{"x":{"name":"X","type":"command","target":"a","extra":1}}}'):
            self.assertIn("Error", logic.resolve(defaults, bad), bad)

    def test_shell_action_ids_come_from_names(self):
        self.assertEqual(logic.shellActionId("Open Notes!", []), "custom-open-notes")
        self.assertEqual(logic.shellActionId("Open Notes", ["custom-open-notes"]), "custom-open-notes-2")
        self.assertEqual(logic.shellActionId("***", []), "custom-action")
        self.assertEqual(logic.shellActionId("Terminal", []), "custom-terminal")

    def test_reset_finds_the_action_using_the_default(self):
        self.assertEqual(logic.usedBy("Win+Q", "close"), "Notes")
        self.assertEqual(logic.usedBy("Win+X", "close"), "opens the power user menu")
        self.assertEqual(logic.usedBy("Win+Shift+Q", "close"), "")
        self.assertEqual(logic.usedBy(None, "close"), "")


class TilingTests(unittest.TestCase):
    def test_retired_layouts_load_and_are_named(self):
        actual = json.loads(logic.resolve(defaults, '{"tiling":{"layout":"grid"}}'))
        self.assertEqual(actual["tiling"]["layout"], "grid")
        self.assertEqual(logic.retiredLayout("grid"), "grid")
        self.assertEqual(logic.retiredLayout("monocle"), "")
        self.assertIn("Error", logic.resolve(defaults, '{"tiling":{"layout":"spiral"}}'))
        self.assertIn("Error", logic.resolve(defaults, '{"tiling":{"gap":201}}'))

    def test_workspace_rules(self):
        rule = {"process": "slack.exe", "action": "workspace", "workspace": 3}
        actual = json.loads(logic.resolve(defaults, json.dumps({"tiling": {"rules": [rule]}})))
        self.assertEqual(actual["tiling"]["rules"], [rule])
        for bad in ({"process": "a", "action": "workspace"}, {"process": "a", "action": "workspace", "workspace": 10},
                    {"process": "a", "action": "float", "workspace": 2}, {"process": " ", "action": "float"},
                    {"process": "a", "action": "float", "match": "x"}):
            self.assertIn("Error", logic.resolve(defaults, json.dumps({"tiling": {"rules": [bad]}})), bad)

    def test_rule_edits(self):
        rules = '[{"process":"a","action":"float"}]'
        added = json.loads(logic.withRule(rules, -1, '{"class":"b","action":"ignore"}'))
        self.assertEqual([r.get("process", r.get("class")) for r in added], ["a", "b"])
        self.assertEqual(json.loads(logic.withRule(rules, 0, '{"title":"c","action":"ignore"}')), [{"title": "c", "action": "ignore"}])
        self.assertEqual(json.loads(logic.withRule(rules, 0, "null")), [])


class SearchTests(unittest.TestCase):
    def test_every_word_must_match_ignoring_case(self):
        self.assertTrue(logic.matchesSearch("snap BAR", ["No Snap bar"]))
        self.assertFalse(logic.matchesSearch("snap mouse", ["No Snap bar"]))
        self.assertTrue(logic.matchesSearch("", ["anything"]))


def test_names(suite):
    for test in suite:
        if isinstance(test, unittest.TestSuite):
            yield from test_names(test)
        else:
            yield test.id().removeprefix("__main__.")


def run_in_parallel():
    """Splits the tests between processes, because many of them wait for real timers."""
    names = list(test_names(unittest.defaultTestLoader.loadTestsFromModule(sys.modules["__main__"])))
    count = min(os.cpu_count() or 1, 8)

    def run(part):
        return subprocess.run([sys.executable, __file__, *part], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              encoding="utf-8", errors="replace")

    with ThreadPoolExecutor(count) as pool:
        failed = [result for result in pool.map(run, (names[start::count] for start in range(count))) if result.returncode]
    for result in failed:
        print(f"{result.stdout}\nTest process failed (exit code {result.returncode})\n")
    if failed:
        return 1
    print(f"Ran {len(names)} tests in {count} processes: OK")
    return 0


if __name__ == "__main__":
    if len(sys.argv) > 1:
        unittest.main()
    sys.exit(run_in_parallel())
