import importlib.util
from pathlib import Path
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("prepare_012", ROOT / "scripts/prepare_photocraft_012.py")
compat = importlib.util.module_from_spec(spec)
spec.loader.exec_module(compat)


class Prepare012Tests(unittest.TestCase):
    def test_shared_shell_catalog_keeps_native_commands_and_repeated_preparation_is_stable(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            engine, ui = root / "crates/engine/src", root / "crates/ui-egui/src"
            engine.mkdir(parents=True)
            ui.mkdir(parents=True)
            table = 'pub const SHELL_COMMANDS: &[(&str, &str, &[&str], Option<&str>)] = &[\n    ("file.save", "Save", &["File"], None),\n];'
            (engine / "shell_commands.rs").write_text(table)
            menu = ui / "menus.rs"
            menu.write_text(compat.ALIAS)
            (ui / "tool_reset.rs").write_text('Tool::ObjectSelection => reset!(enhance_edge, object_finder),')
            (ui / "retouch_ui.rs").write_text('if (w < 2.0 || h < 2.0) && app.ui.tool_options.object_finder {')
            (ui / "genstudio_ui.rs").write_text('app.ui.tool_options.sample_all_layers = true;')
            (ui / "prefs_ui.rs").write_text('// Section list.\n        ui.vertical(|ui| {\n            ui.set_width(170.0);\n        });\n        // The settings fill')
            (ui / "i18n").mkdir()
            (ui / "i18n/sr.tsv").write_text('')
            remove = engine / "retouch_cmds/remove"
            remove.mkdir(parents=True)
            (remove / "qwen.rs").write_text('let hole = hole(plan, None);')
            compat.before(root)
            text = menu.read_text()
            menu.write_text(text.replace('\n];', '\n    ("genstudio.open", "GenGate", &[], None),\n];'))
            compat.after(root)
            self.assertEqual(menu.read_text(), compat.ALIAS)
            self.assertIn('"file.save"', (engine / "shell_commands.rs").read_text())
            self.assertIn('"genstudio.open"', (engine / "shell_commands.rs").read_text())
            self.assertIn('!ai_select', (ui / "retouch_ui.rs").read_text())
            self.assertIn('object_ai_select', (ui / "tool_reset.rs").read_text())
            self.assertIn('sample_all.remove', (ui / "genstudio_ui.rs").read_text())
            self.assertIn('None)?;', (remove / "qwen.rs").read_text())
            self.assertIn('id_salt("prefs-sections")', (ui / "prefs_ui.rs").read_text())
            self.assertIn('\tAi Fill\tAI popuna', (ui / "i18n/sr.tsv").read_text(encoding='utf-8'))
            before = {p.relative_to(root): p.read_bytes() for p in root.rglob('*') if p.is_file()}
            compat.before(root)
            compat.after(root)
            self.assertEqual(before, {p.relative_to(root): p.read_bytes() for p in root.rglob('*') if p.is_file()})

    def test_preferences_plugins_label_does_not_rename_the_native_filter_submenu(self):
        path = Path("menus.rs")
        text = '"Plugins" "Plugins…"'
        old = 'pub const UI_COMMANDS: &[(&str, &str, &[&str], Option<&str>)] = &['
        new = old + '\n    ("genstudio.open", "GenGate…", &["Filter", "Plug-ins"], None),'
        _, actual = compat.anchors(path, text, old, new)
        self.assertIn('&["Filter", "Plug-ins"]', actual)
        prefs = '    (&["Edit", "Preferences"], "Plug-ins…", None, "edit.preferences.plugIns"),'
        translated, _ = compat.anchors(Path("menu_catalog.rs"), text, prefs, prefs)
        self.assertIn('"Plugins…"', translated)
        broken = new.replace('"Plug-ins"', '"Plugins"') + '\n    ("other", "Other", &["Filter", "Plugins"], None),'
        corrected = compat.plugin_menu(broken)
        self.assertIn('("genstudio.open", "GenGate…", &["Filter", "Plug-ins"]', corrected)
        self.assertIn('("other", "Other", &["Filter", "Plugins"]', corrected)
        self.assertEqual(compat.plugin_menu(corrected), corrected)

    def test_older_host_without_shared_catalog_is_untouched(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            menu = root / "crates/ui-egui/src/menus.rs"
            menu.parent.mkdir(parents=True)
            menu.write_text('older native table')
            compat.before(root)
            compat.after(root)
            self.assertEqual(menu.read_text(), 'older native table')

    def test_windows_input_fix_is_repeatable_and_rejects_an_unknown_host(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            gpu = root / 'apps/photocraft/src/gpu_startup.rs'
            gpu.parent.mkdir(parents=True)
            gpu.write_text('different upstream implementation', encoding='utf-8')
            with self.assertRaisesRegex(RuntimeError, 'needs review'):
                compat.prepare_windows_input(root)
            self.assertEqual(gpu.read_text(), 'different upstream implementation')
            gpu.write_text('''pub fn windows_auto_backends() {
    let auto = plan.env.is_none() && plan.backend == GpuBackend::Auto && os == Os::Windows;
    (auto && dx12_vendors().contains(&INTEL)).then_some(wgpu::Backends::DX12 | wgpu::Backends::GL)
}
    #[test]
    fn cpu_prefers_software_adapters() {}
''', encoding='utf-8')
            compat.prepare_windows_input(root)
            patched = gpu.read_bytes()
            compat.prepare_windows_input(root)
            self.assertEqual(gpu.read_bytes(), patched)
            self.assertIn('windows_native_adapters_do_not_create_an_unused_wgl_input_language_deadlock', gpu.read_text())
