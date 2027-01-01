"""Build-time source views for PhotoCraft's 0.17 file split.

Integration hooks still address the previous logical files. A view reads their
explicitly listed new sections together, then writes each section back in place.
The native module layout is retained; no facade files enter the Rust build.
"""
from pathlib import Path
import os
import functools
import hashlib
import subprocess


def preserve_unchanged_files(prepare):
    """Keep generated source timestamps stable so Cargo rechecks only changes."""
    @functools.wraps(prepare)
    def run(source):
        root = Path(source).resolve()
        before = {}
        if (root / '.git').exists():
            names = subprocess.check_output(['git', '-C', str(root), 'ls-files', '-m', '-o', '--exclude-standard', '-z'])
            paths = {root / name for name in names.decode('utf-8').split('\0') if name}
            # Local framework and translation overlays can be git-ignored.
            overlay = root / '.gengate-build'
            if overlay.is_dir():
                paths.update(path for path in overlay.rglob('*') if path.is_file())
            for path in paths:
                if path.is_file():
                    stat = path.stat()
                    before[path] = (hashlib.sha256(path.read_bytes()).digest(), stat.st_atime_ns, stat.st_mtime_ns)
        try:
            result = prepare(source)
            if os.environ.get('GENGATE_FORMAT_PREPARED') == '1':
                packages = ['photocraft-engine', 'photocraft-ui-egui', 'photocraft', 'photocraft-cli']
                if (root / 'crates/engine-core/Cargo.toml').is_file():
                    packages += ['photocraft-engine-core', 'photocraft-engine-paint']
                args = ['cargo', 'fmt']
                for package in packages:
                    args += ['-p', package]
                subprocess.run(args, cwd=root, check=True)
            return result
        finally:
            for path, (digest, atime, mtime) in before.items():
                if path.is_file() and path.stat().st_mtime_ns != mtime and hashlib.sha256(path.read_bytes()).digest() == digest:
                    os.utime(path, ns=(atime, mtime))
    return run


GROUPS = {
    'apps/photocraft/src/gpu_startup.rs': ['apps/photocraft/src/gpu_startup.rs', 'apps/photocraft/src/gpu_startup/tests.rs'],
    'crates/engine/src/commands.rs': ['crates/engine/src/cmd.rs'],
    'crates/engine/src/prefs.rs': ['crates/engine/src/prefs.rs', 'crates/engine/src/prefs/validate.rs', 'crates/engine/src/prefs/cmds.rs'],
    'crates/ui-egui/src/lib.rs': ['crates/ui-egui/src/lib.rs', 'crates/ui-egui/src/app.rs', 'crates/ui-egui/src/app/frame.rs'],
    'crates/ui-egui/src/state.rs': ['crates/ui-egui/src/state.rs', 'crates/ui-egui/src/state/tool_options.rs'],
    'crates/ui-egui/src/menus.rs': ['crates/ui-egui/src/menus.rs', 'crates/ui-egui/src/menus/state.rs', 'crates/ui-egui/src/menus/invoke.rs'],
    'crates/ui-egui/src/control.rs': ['crates/ui-egui/src/control.rs', 'crates/ui-egui/src/control/inspect.rs', 'crates/ui-egui/src/control/params.rs', 'crates/ui-egui/src/control/dispatch.rs'],
    'crates/ui-egui/src/prefs_ui.rs': ['crates/ui-egui/src/prefs/prefs_ui.rs', 'crates/ui-egui/src/prefs/prefs_ui/fields.rs', 'crates/ui-egui/src/prefs/prefs_ui/dialogs.rs'],
    'crates/ui-egui/src/panels.rs': ['crates/ui-egui/src/panels.rs', 'crates/ui-egui/src/panels/properties.rs'],
}
MOVED = {
    'retouch_ui.rs': 'tools/retouch_ui.rs',
    'tool_reset.rs': 'tools/tool_reset.rs',
    'shortcuts.rs': 'input/shortcuts.rs',
    'shortcut_dispatch.rs': 'input/shortcut_dispatch.rs',
    'layer_transfer.rs': 'panels/layer_transfer.rs',
}
END = '\0GENGATE-END\0'


class SourcePath(os.PathLike):
    def __init__(self, root, relative=''):
        self.root, self.relative = Path(root), Path(relative)

    def targets(self):
        relative = self.relative.as_posix()
        if relative == 'crates/ui-egui/src/menu_catalog.rs':
            shared = self.root / 'crates/ui-base/src/menu_catalog.rs'
            if shared.is_file():
                return [shared]
        split_engine = (self.root / 'crates/engine-core/src/lib.rs').is_file()
        if split_engine and relative == 'crates/ui-egui/src/canvas.rs':
            return [self.root / relative, self.root / 'crates/ui-egui/src/canvas/document_display.rs']
        if split_engine and relative.startswith('crates/engine/'):
            suffix = relative[len('crates/engine/'):]
            if suffix == 'src/commands.rs':
                return [self.root / 'crates/engine-core/src/genstudio_commands.rs']
            if suffix.startswith('src/retouch_cmds'):
                suffix = 'src/cmd/' + suffix[len('src/'):]
                return [self.root / 'crates/engine-paint' / suffix]
            if suffix.startswith('src/') and suffix[len('src/'):].split('/')[0].split('.')[0].endswith('_cmds'):
                suffix = 'src/cmd/' + suffix[len('src/'):]
            if relative in GROUPS:
                paths = [self.root / p.replace('crates/engine/', 'crates/engine-core/') for p in GROUPS[relative]]
                if suffix == 'src/prefs.rs':
                    paths.append(self.root / 'crates/engine-core/src/prefs/saved.rs')
                return paths
            return [self.root / 'crates/engine-core' / suffix]
        prefix = 'crates/ui-egui/src/i18n/'
        if relative.startswith(prefix) and relative.endswith('.tsv'):
            from prepare_craft_i18n import catalog
            target = catalog(self.root, self.relative.stem)
            if target is not None:
                return [target]
        if relative in GROUPS:
            return [self.root / p for p in GROUPS[relative]]
        prefix = 'crates/engine/src/'
        if relative.startswith(prefix) and relative[len(prefix):].split('/')[0].split('.')[0].endswith('_cmds'):
            return [self.root / (prefix + 'cmd/' + relative[len(prefix):])]
        prefix = 'crates/ui-egui/src/'
        if relative.startswith(prefix) and relative[len(prefix):] in MOVED:
            return [self.root / prefix / MOVED[relative[len(prefix):]]]
        return [self.root / self.relative]

    def __truediv__(self, other):
        return SourcePath(self.root, self.relative / other)

    def __fspath__(self):
        return str(self.targets()[0])

    def __str__(self):
        return os.fspath(self)

    def glob(self, pattern):
        if self.relative.as_posix() == 'crates/ui-egui/src/i18n' and pattern == '*.tsv':
            from prepare_craft_i18n import catalogs
            paths = catalogs(self.root)
            if paths:
                return iter(SourcePath(self.root, self.relative / (p.parent.name + '.tsv')) for p in paths)
        return self.targets()[0].glob(pattern)

    def __getattr__(self, name):
        # Logical names/parents preserve the existing anchor and stamp helpers.
        if name in ('name', 'parent', 'parents'):
            return getattr(self.root / self.relative, name)
        return getattr(self.targets()[0], name)

    def read_text(self, encoding='utf-8', **kwargs):
        paths = self.targets()
        if len(paths) == 1:
            return paths[0].read_text(encoding=encoding, **kwargs)
        return ''.join(self.marker(p) + '\n' + p.read_text(encoding=encoding, **kwargs) + END + '\n' for p in paths)

    def marker(self, path):
        return '\0GENGATE-FILE:' + path.relative_to(self.root).as_posix() + '\0'

    def write_text(self, text, encoding='utf-8', **kwargs):
        paths = self.targets()
        if len(paths) == 1:
            return paths[0].write_text(text, encoding=encoding, **kwargs)
        sections = []
        cursor = 0
        for path in paths:
            marker = self.marker(path) + '\n'
            if text.count(marker) != 1:
                raise ValueError('Integration lost a source section: ' + str(path))
            begin = text.index(marker, cursor)
            if cursor and text[cursor:begin].strip():
                raise ValueError('Integration inserted text between source sections')
            start = begin + len(marker)
            end = text.index(END, start)
            sections.append(text[start:end])
            cursor = end + len(END)
        prefix = text[:text.index(self.marker(paths[0]))]
        suffix = text[cursor:]
        sections[0] = prefix + sections[0] + (suffix if suffix.strip() else '')
        for path, section in zip(paths, sections):
            path.write_text(section, encoding=encoding, **kwargs)
        return len(text)


def source_view(source):
    source = Path(source)
    return SourcePath(source) if any((source / p).is_file() for p in ('crates/engine/src/cmd.rs', 'crates/engine-core/src/cmd.rs')) else source
