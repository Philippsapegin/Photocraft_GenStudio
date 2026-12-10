import json
from pathlib import Path
import tempfile
import unittest

from genstudio import preferences


class EditorPreferencesTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.profile = Path(self.temp.name)
        self.addCleanup(self.temp.cleanup)

    def write(self, name, text):
        (self.profile / name).write_text(text, encoding="utf-8")

    def test_toml_wins_over_stale_json_and_comments_survive_an_update(self):
        self.write("preferences.json", json.dumps({"genStudio": {"modelsDir": "old"}}))
        before = '# User notes\n[interface]\ntheme = "studio" # keep this\n\n[genStudio]\nmodelsDir = "new"\n'
        self.write("config.toml", before)
        self.assertEqual(preferences.read(self.profile)["genStudio"]["modelsDir"], "new")
        changes = dict(preferences.changes(self.profile, {"modelsDir": "new", "runtimeRoot": "updated", "fillEngine": None}))
        text = changes[self.profile / "config.toml"].decode()
        self.assertIn('# User notes\n[interface]\ntheme = "studio" # keep this', text)
        self.assertNotIn("fillEngine", text)
        self.assertIn('runtimeRoot = "updated"', text)
        self.assertEqual((self.profile / "config.toml").read_text(), before, "preparation never writes")

    def test_stock_toml_retains_the_existing_addon_choices_from_legacy_profile(self):
        self.write("config.toml", '[interface]\ntheme = "pro"\n')
        self.write("preferences.json", json.dumps({"interface": {"theme": "old"}, "genStudio": {"engine": "comfyPython"}}))
        value = preferences.read(self.profile)
        self.assertEqual(value["interface"]["theme"], "pro")
        self.assertEqual(value["genStudio"]["engine"], "comfyPython")

    def test_new_toml_profile_does_not_create_a_stale_legacy_settings_file(self):
        self.write("config.toml", '[interface]\ntheme = "studio"\n')
        changes = preferences.changes(self.profile, {"engine": "direct"})
        self.assertEqual([path.name for path, _ in changes], ["config.toml"])

    def test_removal_keeps_new_native_preferences_and_comments(self):
        self.write("config.toml", '# Keep\n[interface]\ntheme = "studioLight"\n[genStudio]\nengine = "direct"\n')
        changes = dict(preferences.changes(self.profile, None))
        text = changes[self.profile / "config.toml"].decode()
        self.assertIn('# Keep\n[interface]\ntheme = "studioLight"', text)
        self.assertNotIn("genStudio", text)

    def test_invalid_or_oversized_current_file_never_falls_back_to_old_settings(self):
        self.write("preferences.json", '{"genStudio":{"engine":"direct"}}')
        self.write("config.toml", '[broken')
        with self.assertRaises(ValueError):
            preferences.read(self.profile)
        self.write("config.toml", "#" * (preferences.LIMIT + 1))
        with self.assertRaisesRegex(ValueError, "allowed size"):
            preferences.read(self.profile)


if __name__ == "__main__":
    unittest.main()
