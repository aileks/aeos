"""Run the settings, theme, calendar, and launcher logic in Qt without starting waku."""

import json
import unittest
from pathlib import Path

from PySide6.QtCore import QCoreApplication, QUrl
from PySide6.QtQml import QQmlComponent, QQmlEngine

ROOT = Path(__file__).resolve().parents[1]
app = QCoreApplication([])
engine = QQmlEngine()
component = QQmlComponent(engine)
component.setData(b"""
import QtQml
import "modules/Aeos/Settings/settings.js" as Settings
import "modules/Aeos/Theme/themes.js" as Themes
import "modules/Aeos/Bar/calendar.js" as Calendar
import "modules/Aeos/Overlays/launcher.js" as Launcher

QtObject {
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
    function edit(name: string, bar: string, id: string, argument: var): string {
        return JSON.stringify(Settings[name](JSON.parse(bar), id, argument));
    }
    function palette(id: string, custom: string): string {
        return JSON.stringify(Themes.palette(id, JSON.parse(custom)));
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
    function parseRun(text: string): string {
        return JSON.stringify(Launcher.parseRun(text));
    }
    function entryNames(apps: var, query: string): string {
        return Launcher.entries(apps.map(name => ({ name: name })), query).map(entry => entry.name).join(",");
    }
}
""", QUrl.fromLocalFile(str(ROOT / "Test.qml")))
if not component.isReady():
    raise RuntimeError(component.errorString())
logic = component.create()
defaults = (ROOT / "defaults.json").read_text(encoding="utf-8")


class SettingsTests(unittest.TestCase):
    def test_nested_overrides_replace_arrays_and_keep_defaults(self):
        changes = {"bar": {"start": ["clock"], "end": []}, "tiling": {"gap": 0}}
        actual = json.loads(logic.resolve(defaults, json.dumps(changes)))
        self.assertEqual(actual["bar"]["start"], ["clock"])
        self.assertEqual(actual["bar"]["end"], [])
        self.assertEqual(actual["bar"]["center"], ["apps"])
        self.assertEqual(actual["tiling"]["gap"], 0)
        self.assertEqual(json.loads(logic.resolve(defaults, "{}")), json.loads(defaults))

    def test_invalid_settings_are_rejected(self):
        for invalid in ('{', 'null', '{"bar":{"end":true}}', '{"keys":{"modifier":"win\\\\ncmd"}}',
                        '{"tiling":{"rules":[{"action":"ignore"}]}}'):
            with self.subTest(invalid=invalid):
                self.assertIn("Error", logic.resolve(defaults, invalid))

    def test_disabled_and_unknown_widgets_skip_but_planned_widgets_stay(self):
        self.assertEqual(logic.selected(), "clock,tasks")

    def test_look_settings(self):
        custom = {"look": {"theme": "mine", "customThemes": {"mine": {"base": "dracula", "colors": {"accent": "#123abc"}}}}}
        self.assertEqual(json.loads(logic.resolve(defaults, json.dumps(custom)))["look"]["theme"], "mine")
        for look in ({"theme": "missing"}, {"font": " "}, {"motion": "yes"},
                     {"customThemes": {"dracula": {"base": "dracula", "colors": {}}}},
                     {"customThemes": {"mine": {"base": "missing", "colors": {}}}},
                     {"customThemes": {"mine": {"base": "dracula", "colors": {"glow": "#123abc"}}}},
                     {"customThemes": {"mine": {"base": "dracula", "colors": {"accent": "red"}}}}):
            with self.subTest(look=look):
                self.assertIn("Error", logic.resolve(defaults, json.dumps({"look": look})))

    def test_bar_edits(self):
        bar = json.dumps({"start": ["a", "b"], "center": [], "end": ["c"], "disabled": ["b"]})
        self.assertEqual(json.loads(logic.edit("placeWidget", bar, "a", "end")),
                         {"disabled": ["b"], "start": ["b"], "center": [], "end": ["c", "a"]})
        self.assertEqual(json.loads(logic.edit("shiftWidget", bar, "b", -1)), {"start": ["b", "a"]})
        self.assertIsNone(json.loads(logic.edit("shiftWidget", bar, "a", -1)))
        self.assertEqual(json.loads(logic.edit("setWidgetEnabled", bar, "b", True)), {"disabled": []})
        self.assertEqual(json.loads(logic.edit("setWidgetEnabled", bar, "d", True))["end"], ["c", "d"])
        self.assertEqual(json.loads(logic.edit("setWidgetEnabled", bar, "c", False)), {"disabled": ["b", "c"]})

    def test_custom_theme_colors_lay_over_base(self):
        custom = json.dumps({"mine": {"base": "dracula", "colors": {"accent": "#123abc"}}})
        dracula = json.loads(logic.palette("dracula", "{}"))
        mine = json.loads(logic.palette("mine", custom))
        self.assertEqual(mine, {**dracula, "accent": "#123abc"})
        self.assertEqual(json.loads(logic.palette("missing", custom)), json.loads(logic.palette("dustveil", "{}")))

    def test_screens(self):
        self.assertEqual(logic.screens(["all"], "DISPLAY1"), "DISPLAY1")
        self.assertEqual(logic.screens(["DISPLAY1"], "DISPLAY2"), "DISPLAY1,DISPLAY2")
        self.assertEqual(logic.screens(["DISPLAY1"], "DISPLAY1"), "all")
        self.assertEqual(logic.screens(["DISPLAY1"], "primary"), "primary")


class CalendarTests(unittest.TestCase):
    def test_iso_week_at_year_edges(self):
        # 2026-01-01 is a Thursday, so it starts week 1; 2027-01-01 is a Friday in week 53.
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
        # February 2027 starts on a Monday; August 2026 starts on a Saturday and has 31 days.
        self.assertEqual(len(json.loads(logic.monthWeeks(2027, 1, 1))), 4)
        self.assertEqual(len(json.loads(logic.monthWeeks(2026, 7, 1))), 6)

    def test_day_progress_and_greeting(self):
        self.assertEqual(logic.dayProgress(2026, 11, 12, 0, 0), 0)
        self.assertAlmostEqual(logic.dayProgress(2026, 11, 12, 18, 0), 0.75)
        self.assertEqual(logic.greeting(9, "Kieran"), "Good morning, Kieran")
        self.assertEqual(logic.greeting(23, ""), "Good evening")


class LauncherTests(unittest.TestCase):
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


if __name__ == "__main__":
    unittest.main()
