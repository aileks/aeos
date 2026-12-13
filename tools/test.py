"""Run the settings, theme and shortcut logic in Qt without starting waku."""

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
import "modules/Aeos/Settings/keys.js" as Keys
import "modules/Aeos/Theme/themes.js" as Themes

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
    function bindings(modifier: string): string {
        return Keys.generate(modifier, ["win + d"]);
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

    def test_shortcuts(self):
        keys = logic.bindings("win").splitlines()[2:]
        combinations = [line.split(" : ")[0] for line in keys]
        self.assertEqual(len(combinations), len(set(combinations)))
        self.assertNotIn("win + l", combinations)
        self.assertNotIn("win + d", combinations)
        self.assertIn("win + q : wakuc tile close", keys)
        self.assertIn("win + shift + 9 : wakuc desktop move 9", keys)
        self.assertIn("alt + l : wakuc tile focus right", logic.bindings("alt"))
        self.assertIn("alt + d : waku:surface toggle launcher", logic.bindings("alt"))


if __name__ == "__main__":
    unittest.main()
