# ProZipHL context-menu entries for GNOME Files (Nautilus).
#
# Installed by the Linux packages into /usr/share/nautilus-python/extensions/;
# Nautilus loads it when the nautilus-python extension is installed
# (python3-nautilus on Debian/Ubuntu, nautilus-python on Fedora and Arch).
# Works with the Nautilus 4.x API (Nautilus 43 and later; 4.1 from Nautilus
# 47) and the 3.0 API (Nautilus 3.x to 42). It only starts `proziphl` with an argument list (no
# shell) and does nothing else: no network, no files written.
#
# Keep ARCHIVE_TYPES in step with the MimeType key of
# packaging/proziphl.desktop (checked by packaging/test-nautilus.py).

import os

import gi

# Inside Nautilus the loader has already chosen the version; elsewhere (tests)
# take the newest one installed.
if gi.get_required_version("Nautilus") is None:
    for version in ("4.1", "4.0", "3.0"):
        try:
            gi.require_version("Nautilus", version)
            break
        except ValueError:
            continue
from gi.repository import GLib, GObject, Nautilus  # noqa: E402

ARCHIVE_TYPES = frozenset(
    (
        "application/zip",
        "application/x-7z-compressed",
        "application/vnd.rar",
        "application/x-rar",
        "application/x-tar",
        "application/gzip",
        "application/x-compressed-tar",
        "application/x-bzip2",
        "application/x-xz",
        "application/x-iso9660-image",
    )
)

LABELS = {
    "en": {
        "extract-here": (
            "Extract here into a new folder (ProZipHL)",
            "Extract the archive into a new folder next to it",
        ),
        "extract-to": ("Extract to… (ProZipHL)", "Choose where to extract the archive"),
        "compress": (
            "New archive with ProZipHL",
            "Create a ZIP or 7Z archive with the selected items",
        ),
        "compress-zip": (
            "Compress to ZIP (ProZipHL)",
            "Create a ZIP archive of the selected items in this folder",
        ),
    },
    "it": {
        "extract-here": (
            "Estrai qui in una nuova cartella (ProZipHL)",
            "Estrae l'archivio in una nuova cartella accanto",
        ),
        "extract-to": ("Estrai in… (ProZipHL)", "Scegli dove estrarre l'archivio"),
        "compress": (
            "Nuovo archivio con ProZipHL",
            "Crea un archivio ZIP o 7Z con gli elementi selezionati",
        ),
        "compress-zip": (
            "Comprimi in ZIP (ProZipHL)",
            "Crea un archivio ZIP degli elementi selezionati in questa cartella",
        ),
    },
}


def language():
    """The interface language, chosen like gettext: LANGUAGE, LC_ALL,
    LC_MESSAGES, then LANG."""
    for name in ("LANGUAGE", "LC_ALL", "LC_MESSAGES", "LANG"):
        value = os.environ.get(name, "")
        if value:
            first = value.split(":")[0]
            return "it" if first.startswith("it") else "en"
    return "en"


def local_paths(files):
    """The local paths of the selection, or None if any item is not a local
    file (trash, network locations, search results without a path...)."""
    paths = []
    for info in files:
        if info.get_uri_scheme() != "file":
            return None
        location = info.get_location()
        path = location.get_path() if location is not None else None
        if not path:
            return None
        paths.append(path)
    return paths


def actions(files):
    """The entries for a selection: a list of (action, argv) pairs."""
    paths = local_paths(files)
    if not paths:
        return []
    entries = []
    if (
        len(files) == 1
        and not files[0].is_directory()
        and files[0].get_mime_type() in ARCHIVE_TYPES
    ):
        entries.append(("extract-here", ["proziphl", "--extract-here", paths[0]]))
        entries.append(("extract-to", ["proziphl", "--extract-to", paths[0]]))
    entries.append(("compress", ["proziphl", "--compress", *paths]))
    entries.append(("compress-zip", ["proziphl", "--compress-zip", *paths]))
    return entries


def launch(argv):
    # Without DO_NOT_REAP_CHILD GLib reaps the child itself, so Nautilus is
    # not left with zombie processes. No shell is involved.
    GLib.spawn_async(argv, flags=GLib.SpawnFlags.SEARCH_PATH)


class ProZipHLMenuProvider(GObject.GObject, Nautilus.MenuProvider):
    def get_file_items(self, *args):
        # Nautilus 4.x passes (files); 3.0 passes (window, files).
        files = args[-1]
        labels = LABELS[language()]
        items = []
        for action, argv in actions(files):
            label, tip = labels[action]
            item = Nautilus.MenuItem(
                name="ProZipHL::" + action, label=label, tip=tip, icon="proziphl"
            )
            item.connect("activate", lambda _item, argv=argv: launch(argv))
            items.append(item)
        return items

    def get_background_items(self, *args):
        return []
