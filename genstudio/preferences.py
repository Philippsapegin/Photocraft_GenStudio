"""Read the editor's current profile and edit only GenGate's TOML section."""
from __future__ import annotations

import json
from pathlib import Path

LIMIT = 8 * 1024 * 1024


def _text(path):
    if path.stat().st_size > LIMIT:
        raise ValueError("PhotoCraft preferences exceed the allowed size: " + str(path))
    return path.read_text(encoding="utf-8-sig")


def _legacy(profile):
    path = profile / "preferences.json"
    value = json.loads(_text(path)) if path.exists() else {}
    if not isinstance(value, dict):
        raise ValueError("Saved PhotoCraft preferences must be an object: " + str(path))
    return value


def read(profile):
    profile = Path(profile)
    path = profile / "config.toml"
    if not path.exists():
        return _legacy(profile)
    import tomlkit
    contents = _text(path)
    try:
        value = tomlkit.parse(contents).unwrap()
    except (ValueError, tomlkit.exceptions.ParseError) as error:
        raise ValueError("PhotoCraft settings could not be read: " + str(path)) from error
    # A stock editor may have imported a profile while GenGate was absent.
    if "genStudio" not in value:
        previous = _legacy(profile).get("genStudio")
        if isinstance(previous, dict):
            value["genStudio"] = previous
    return value


def _without_nulls(value):
    if isinstance(value, dict):
        return {key: _without_nulls(item) for key, item in value.items() if item is not None}
    if isinstance(value, list):
        return [_without_nulls(item) for item in value if item is not None]
    return value


def changes(profile, settings, legacy_values=None):
    """Prepare bytes for the installer's existing atomic transaction; never write."""
    profile = Path(profile)
    path = profile / "config.toml"
    result = []
    if path.exists():
        import tomlkit
        document = tomlkit.parse(_text(path))
        if settings is None:
            document.pop("genStudio", None)
        else:
            document["genStudio"] = tomlkit.item(_without_nulls(settings))
        result.append((path, tomlkit.dumps(document).encode("utf-8")))
    legacy = profile / "preferences.json"
    if legacy.exists() or not path.exists():
        value = _legacy(profile) if path.exists() or legacy_values is None else dict(legacy_values)
        if settings is None:
            value.pop("genStudio", None)
        else:
            value["genStudio"] = settings
        result.append((legacy, (json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode("utf-8")))
    return result
