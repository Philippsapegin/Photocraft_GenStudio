"""Pin the ArtCraft AI client and apply the Gemini changes prepared for upstream."""

import json
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
REVISION = "145a4f1c9c6bdee4dc08fea5b7f8396ca11940f3"


def prepare(source):
    checkout = ROOT / ".runtime" / f"craft-ai-integrations-{REVISION[:12]}"
    if not checkout.exists():
        subprocess.run(["git", "init", str(checkout)], check=True)
        subprocess.run(["git", "-C", str(checkout), "fetch", "--depth", "1",
                        "https://github.com/storytold/craft-ai-integrations.git", REVISION], check=True)
        subprocess.run(["git", "-C", str(checkout), "checkout", "--detach", "FETCH_HEAD"], check=True)
    git = ["git", "-C", str(checkout)]
    if subprocess.check_output(git + ["rev-parse", "HEAD"], text=True).strip() != REVISION:
        raise RuntimeError("Wrong ArtCraft AI client revision")
    patch = ROOT / "photocraft/craft-ai-gemini.patch"
    if subprocess.run(git + ["apply", "--reverse", "--check", str(patch)], capture_output=True).returncode:
        subprocess.run(git + ["apply", str(patch)], check=True)
    core = source / "crates/engine-core"
    manifest = core / "Cargo.toml"
    text = manifest.read_text(encoding="utf-8")
    if '\ncraft-ai-client = ' not in text:
        deps = '\n[target.\'cfg(not(target_arch = "wasm32"))\'.dependencies]\n'
        rows = {
            "craft-ai-client": "app/ai-client",
            "craft-ai-core": "foundation/ai-core",
            "craft-ai-native": "foundation/ai-native",
        }
        bindings = ''.join(f'{name} = {{ path = {json.dumps((checkout / "crates" / folder).as_posix())} }}\n'
                           for name, folder in rows.items())
        if deps in text:
            text = text.replace(deps, deps + bindings, 1)
        else:
            text += deps + bindings
        manifest.write_text(text, encoding="utf-8")
    library = core / "src/lib.rs"
    text = library.read_text(encoding="utf-8")
    if 'pub mod genstudio_cloud;' not in text:
        library.write_text(text + '\n#[cfg(not(target_arch = "wasm32"))]\npub mod genstudio_cloud;\n', encoding="utf-8")
    shutil.copyfile(ROOT / "photocraft/genstudio_cloud.rs", core / "src/genstudio_cloud.rs")
