#!/usr/bin/env python3
"""Tests for packaging/nautilus/proziphl-nautilus.py without Nautilus.

Loads the extension against small stand-ins for the `gi` modules (both the
Nautilus 4.1, 4.0 and 3.0 APIs), checks which entries a selection gets, their
labels in English and Italian, and the exact argument list each entry starts.
Checks too that the archive types match packaging/proziphl.desktop.

Run with: python3 -I packaging/test-nautilus.py
"""

import configparser
import importlib.util
import os
import sys
import types
import unittest
from pathlib import Path

# Loading the extension must not leave __pycache__ in the source tree.
sys.dont_write_bytecode = True

ROOT = Path(__file__).resolve().parent.parent
EXTENSION = ROOT / "packaging" / "nautilus" / "proziphl-nautilus.py"


class FakeMenuItem:
    def __init__(self, name, label, tip, icon):
        self.name, self.label, self.tip, self.icon = name, label, tip, icon
        self.handlers = []

    def connect(self, signal, handler):
        assert signal == "activate"
        self.handlers.append(handler)

    def activate(self):
        for handler in self.handlers:
            handler(self)


class FakeLocation:
    def __init__(self, path):
        self.path = path

    def get_path(self):
        return self.path


class FakeFile:
    def __init__(self, path, mime="text/plain", directory=False, scheme="file"):
        self.path, self.mime, self.directory, self.scheme = path, mime, directory, scheme

    def get_uri_scheme(self):
        return self.scheme

    def get_location(self):
        return FakeLocation(self.path if self.scheme == "file" else None)

    def get_mime_type(self):
        return self.mime

    def is_directory(self):
        return self.directory


def load_extension(api):
    """Imports the extension with stand-in gi modules offering `api`."""
    spawned = []
    gi = types.ModuleType("gi")

    def require_version(namespace, version):
        if namespace == "Nautilus" and version != api:
            raise ValueError(f"Namespace Nautilus not available for version {version}")

    gi.require_version = require_version
    gi.get_required_version = lambda namespace: None
    repository = types.ModuleType("gi.repository")
    repository.GObject = types.SimpleNamespace(GObject=type("GObject", (), {}))
    repository.Nautilus = types.SimpleNamespace(
        MenuProvider=type("MenuProvider", (), {}), MenuItem=FakeMenuItem
    )

    def spawn_async(argv, flags):
        assert flags == "SEARCH_PATH"
        spawned.append(list(argv))

    repository.GLib = types.SimpleNamespace(
        spawn_async=spawn_async, SpawnFlags=types.SimpleNamespace(SEARCH_PATH="SEARCH_PATH")
    )
    gi.repository = repository
    saved = {name: sys.modules.get(name) for name in ("gi", "gi.repository")}
    sys.modules["gi"], sys.modules["gi.repository"] = gi, repository
    try:
        spec = importlib.util.spec_from_file_location(f"proziphl_nautilus_{api}", EXTENSION)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
    finally:
        for name, value in saved.items():
            if value is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = value
    return module, spawned


ARCHIVE = "/home/anna/Scaricati/città è.zip"
ODD = "/home/anna/l'archivio \"$HOME\" `x`\\; rm -rf ~.7z"


class NautilusExtensionTest(unittest.TestCase):
    def setUp(self):
        self.saved_env = {
            name: os.environ.pop(name, None)
            for name in ("LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG")
        }
        os.environ["LANG"] = "en_US.UTF-8"

    def tearDown(self):
        for name, value in self.saved_env.items():
            os.environ.pop(name, None)
            if value is not None:
                os.environ[name] = value

    def items(self, files, api="4.0"):
        module, spawned = load_extension(api)
        provider = module.ProZipHLMenuProvider()
        if api != "3.0":
            items = provider.get_file_items(files)
        else:
            items = provider.get_file_items(object(), files)
        return items, spawned

    def run_all(self, items, spawned):
        result = {}
        for item in items:
            before = len(spawned)
            item.activate()
            self.assertEqual(len(spawned), before + 1, item.name)
            result[item.name] = spawned[-1]
        return result

    def test_archive_types_match_the_desktop_entry(self):
        module, _ = load_extension("4.0")
        entry = configparser.ConfigParser(interpolation=None)
        entry.optionxform = str
        entry.read(ROOT / "packaging" / "proziphl.desktop", encoding="utf-8")
        mime = entry["Desktop Entry"]["MimeType"]
        self.assertEqual(module.ARCHIVE_TYPES, set(filter(None, mime.split(";"))))

    def test_one_archive_gets_extract_and_compress_entries(self):
        for api in ("4.1", "4.0", "3.0"):
            for path, mime in ((ARCHIVE, "application/zip"), (ODD, "application/x-7z-compressed")):
                items, spawned = self.items([FakeFile(path, mime)], api)
                self.assertEqual(
                    self.run_all(items, spawned),
                    {
                        "ProZipHL::extract-here": ["proziphl", "--extract-here", path],
                        "ProZipHL::extract-to": ["proziphl", "--extract-to", path],
                        "ProZipHL::compress": ["proziphl", "--compress", path],
                        "ProZipHL::compress-zip": ["proziphl", "--compress-zip", path],
                    },
                )

    def test_other_selections_only_get_the_compress_entries(self):
        selections = [
            [FakeFile("/home/anna/uno.txt")],
            [FakeFile("/home/anna/Foto 2026", "inode/directory", directory=True)],
            # Two archives: extraction works on one archive at a time.
            [FakeFile(ARCHIVE, "application/zip"), FakeFile(ODD, "application/x-7z-compressed")],
        ]
        for files in selections:
            items, spawned = self.items(files)
            self.assertEqual(
                self.run_all(items, spawned),
                {
                    "ProZipHL::compress": ["proziphl", "--compress", *(f.path for f in files)],
                    "ProZipHL::compress-zip": [
                        "proziphl",
                        "--compress-zip",
                        *(f.path for f in files),
                    ],
                },
            )

    def test_non_local_items_get_no_entries(self):
        for files in (
            [],
            [FakeFile("trash:///città.zip", "application/zip", scheme="trash")],
            [FakeFile("/home/anna/uno.txt"), FakeFile(None, scheme="sftp")],
        ):
            items, spawned = self.items(files)
            self.assertEqual(items, [])
            self.assertEqual(spawned, [])

    def test_no_entries_on_the_folder_background(self):
        module, _ = load_extension("4.0")
        self.assertEqual(module.ProZipHLMenuProvider().get_background_items(object()), [])

    def test_labels_follow_the_language(self):
        for env, word in (
            ({"LANG": "it_IT.UTF-8"}, "Estrai qui"),
            ({"LANG": "en_US.UTF-8", "LC_MESSAGES": "it_IT.UTF-8"}, "Estrai qui"),
            ({"LANG": "it_IT.UTF-8", "LANGUAGE": "en_GB:it"}, "Extract here"),
            ({"LANG": "C"}, "Extract here"),
        ):
            for name in ("LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"):
                os.environ.pop(name, None)
            os.environ.update(env)
            items, _ = self.items([FakeFile(ARCHIVE, "application/zip")])
            self.assertTrue(items[0].label.startswith(word), (env, items[0].label))
            for item in items:
                self.assertIn("ProZipHL", item.label)
                self.assertEqual(item.icon, "proziphl")
                self.assertTrue(item.tip)


if __name__ == "__main__":
    unittest.main(verbosity=2)
