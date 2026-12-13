"""Run the settings and shortcut logic in Qt without starting waku."""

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

QtObject {
    function resolve(base: string, overrides: string): string {
        try {
            return JSON.stringify(Settings.resolve(JSON.parse(base), JSON.parse(overrides)));
        } catch (error) {
            return String(error);
        }
    }
    function selected(): string {
        return Settings.widgets(["clock", "missing", "tasks", "apps", "toString"],
            ["apps"], {clock: true, tasks: null, apps: true}).join(",");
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
