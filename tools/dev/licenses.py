#!/usr/bin/env python3
"""Collects the license texts of what is in the machine and the remote, for their Licenses pages.

    python3 tools/dev/licenses.py          # writes three files in crates/platform/km-licenses/texts
    python3 tools/dev/licenses.py --check  # fails when one of them is not up to date

`licenses.txt` is for the machine and the remote with web pages, `remote-android.txt` and
`remote-apple.txt` are for the native remote apps.

It asks cargo which libraries each program links on each platform, and takes the license files from
their packages. NATIVE and OTHERS name what cargo does not know about. A library that offers a choice of licenses is used under the first of CHOICE that
it offers. Most packages without a license file get the standard text with their authors.

The native Android app also holds libraries from Maven. Its Gradle build lists them with their
licenses in `ports/remote-native/android/libraries.txt`, and fails when that list is old. A license
without a text here is an error. The native Apple app links no package but the Rust library.

A file is a list of parts, each a line of names, an empty line, and a text, with SEPARATOR
between the parts. It names no versions, so most dependency updates leave it as it is.
It needs Python 3.8 and cargo, and downloads the packages of all platforms.
"""

import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TEXTS = ROOT / "crates/platform/km-licenses/texts"
OUTPUT = TEXTS / "licenses.txt"
SEPARATOR = "\n\n%%\n\n"
WINDOWED = ["aarch64-apple-darwin", "x86_64-pc-windows-msvc"]
DESKTOP = WINDOWED + ["x86_64-unknown-linux-gnu"]
ANDROID = ["aarch64-linux-android", "armv7-linux-androideabi"]
APPS = [
    *[("karaokemachine", target) for target in DESKTOP + ANDROID],
    ("km-machine-ios", "aarch64-apple-ios"),
    *[("km-remote", target) for target in DESKTOP],
    *[("km-remote-android", target) for target in ANDROID],
    ("km-remote-ios", "aarch64-apple-ios"),
]
NATIVE_REMOTE = "km-remote-native"
# The feature that each build script of the native apps turns on, by target.
NATIVE_ANDROID = {target: "mdns" for target in ANDROID}
NATIVE_APPLE = {"aarch64-apple-ios": "sweep", "aarch64-apple-darwin": "mdns"}
APPLE_PROJECT = ROOT / "ports/remote-native/apple/project.yml"
LIBRARIES = ROOT / "ports/remote-native/android/libraries.txt"
# What people call a library from Maven, by the start of its name. Another one keeps its own name.
LIBRARY_NAMES = {
    "androidx.compose.material3:": "Material 3",
    "androidx.compose.": "Jetpack Compose",
    "androidx.camera": "CameraX",
    "androidx.": "AndroidX",
    "org.jetbrains.kotlin:": "Kotlin",
    "org.jetbrains.kotlinx:kotlinx-coroutines": "Kotlin coroutines",
    "org.jetbrains.kotlinx:kotlinx-serialization": "Kotlin serialization",
    "org.jetbrains.kotlinx:atomicfu": "AtomicFU",
    "com.google.zxing:": "ZXing",
    "com.google.guava:": "Guava",
    "com.google.dagger:": "Dagger",
    "net.java.dev.jna:": "JNA",
}
# The licenses that a library from Maven names and that have one text for everybody.
LIBRARY_LICENSES = {
    "The Apache Software License, Version 2.0": "Apache-2.0",
    "The Apache License, Version 2.0": "Apache-2.0",
    "Apache License, Version 2.0": "Apache-2.0",
    "Apache 2.0": "Apache-2.0",
    "Apache-2.0": "Apache-2.0",
}
# JNA offers two licenses, and is used under the other one.
LIBRARY_DECLINED = {("net.java.dev.jna:jna", "LGPL-2.1-or-later")}
VIDEO = "karaokemachine/video"
# The tray icon and the remote's window, which only the Windows and macOS programs have.
WINDOWS = "karaokemachine/tray,km-remote/desktop"
# C libraries that a package builds from source, by package: the name people know, and the file.
# Cargo calls these packages build dependencies, but their code is in the programs.
NATIVE = {
    "sdl3-src": {"SDL": "SDL/LICENSE.txt"},
    "sdl3-ttf-src": {
        "SDL_ttf": "SDL_ttf/LICENSE.txt",
        "FreeType": "SDL_ttf/external/freetype/docs/FTL.TXT",
        "HarfBuzz": "SDL_ttf/external/harfbuzz/COPYING",
        "PlutoSVG": "SDL_ttf/external/plutosvg/LICENSE",
        "PlutoVG": "SDL_ttf/external/plutovg/LICENSE",
    },
    "zstd-sys": {"Zstandard": "zstd/LICENSE"},
}
# What the programs carry and cargo does not see, with the file in this repository.
OTHERS = {
    "FFmpeg": "crates/platform/km-licenses/texts/ffmpeg-LGPL-2.1.txt",
    "OpenH264": "crates/platform/km-licenses/texts/openh264-LICENSE.txt",
    "DejaVu Sans (font)": "crates/platform/km-licenses/texts/DejaVuSans-LICENSE.txt",
    "GeneralUser GS (sound bank)": "assets/soundfont/LICENSE.txt",
    "htmx": "crates/remote/km-remote-pages/static/htmx-LICENSE.txt",
    "jsQR": "crates/remote/km-remote-pages/static/jsqr-LICENSE.txt",
    "hls.js": "crates/machine/km-api/static/hls-LICENSE.txt",
}
# What the license asks to be said with the text.
NOTES = {
    "FreeType": "Portions of this software are copyright © The FreeType Project (www.freetype.org). "
                "All rights reserved.",
    "FFmpeg": "This software uses the libraries of the FFmpeg project under the LGPL version 2.1 or later. "
              "They are not modified. The source of the version in the phone apps is at {url}",
}
UNIFFI = "The source of this library, which is not modified, is at https://github.com/mozilla/uniffi-rs"
NOTES.update({name: UNIFFI for name in ("uniffi", "uniffi_core", "uniffi_pipeline")})
CHOICE = ["MIT", "MIT-0", "ISC", "Zlib", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0", "Apache-2.0"]
# Words that only the text of that license has. A file is recognized by them.
WORDS = {
    "MIT": "Permission is hereby granted, free of charge, to any person obtaining a copy",
    "ISC": "Permission to use, copy, modify, and/or distribute this software for any purpose",
    "Zlib": "This software is provided 'as-is', without any express or implied",
    "BSL-1.0": "Boost Software License - Version 1.0",
    "Apache-2.0": "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION",
    "Unlicense": "This is free and unencumbered software released into the public domain",
    "BSD": "Redistribution and use in source and binary forms, with or without",
    "CC0-1.0": "CC0 1.0 Universal",
    "GPL": "GNU GENERAL PUBLIC LICENSE",
}
MIT = """MIT License

Copyright (c) {authors}

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


WTFPL = """DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
Version 2, December 2004

Copyright (C) 2004 Sam Hocevar <sam@hocevar.net>

Everyone is permitted to copy and distribute verbatim or modified copies of this license document,
and changing it is allowed as long as the name is changed.

DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

0. You just DO WHAT THE FUCK YOU WANT TO."""


# A license whose text names its holder: what the text is for, and the text.
LIBRARY_TEXTS = {
    ("androidx.camera:camera-core", "BSD-3-Clause"): ("libyuv", TEXTS / "libyuv-LICENSE.txt"),
    ("org.checkerframework:checker-qual", "The MIT License"):
        ("checker-qual", MIT.format(authors="2004-present by the Checker Framework developers")),
}
# What a library from Maven has inside and does not name: JNA holds the code of libffi.
LIBRARY_PARTS = {"net.java.dev.jna:jna": ("libffi", TEXTS / "libffi-LICENSE.txt")}


def ffmpeg_url():
    pin = (ROOT / "tools/setup/ffmpeg-pin.sh").read_text(encoding="utf-8")
    version = re.search(r'^FF_SRC_VER="(.+)"', pin, re.MULTILINE).group(1)
    return f"https://ffmpeg.org/releases/ffmpeg-{version}.tar.xz"


def flat(text):
    return re.sub(r"\s+", " ", text).strip()


def read(path):
    """A text without needless spaces, so that the same text from two packages is one part."""
    lines = path.read_text(encoding="utf-8", errors="replace").replace("\f", "").splitlines()
    return re.sub(r"\n{3,}", "\n\n", "\n".join(line.rstrip().expandtabs() for line in lines)).strip("\n")


def linked():
    """The packages of others that the apps link, without those that only build or test."""
    found, native = {}, {}
    for app, target in APPS:
        data = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--format-version", "1", "--locked", "--features",
             f"{VIDEO},{WINDOWS}" if target in WINDOWED else VIDEO, "--filter-platform", target], cwd=ROOT))
        packages = {p["id"]: p for p in data["packages"]}
        nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
        waiting, seen = [p["id"] for p in data["packages"] if p["name"] == app], set()
        while waiting:
            at = waiting.pop()
            if at in seen or "proc-macro" in packages[at]["targets"][0]["kind"]:
                continue
            seen.add(at)
            waiting += [d["pkg"] for d in nodes[at]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
        found.update({at: packages[at] for at in seen if packages[at]["source"]})
        native.update({p["name"]: p for p in data["packages"] if p["name"] in NATIVE})
    if set(native) != set(NATIVE):
        raise SystemExit(f"cargo does not know {sorted(set(NATIVE) - set(native))}: update NATIVE")
    return sorted(found.values(), key=lambda p: (p["name"], p["version"])), native


def linked_by_native_remote(targets):
    """The packages of others that a native remote app links.

    `cargo tree` gives the features of this program alone. `cargo metadata` joins those of the whole
    workspace, and the pages of the other remote would be in the answer.
    """
    data = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=ROOT))
    packages = {(p["name"], p["version"]): p for p in data["packages"]}
    found = {}
    for target, feature in targets.items():
        tree = subprocess.check_output(
            ["cargo", "tree", "--locked", "-p", NATIVE_REMOTE, "--target", target, "--features", feature,
             "--edges", "normal,no-proc-macro", "--prefix", "none", "--format", "{p}"], cwd=ROOT)
        for line in tree.decode().splitlines():
            name, version = line.split()[:2]
            package = packages[name, version[1:]]
            if package["source"]:
                found[name, version] = package
    carried = {name for name, _ in found} & set(NATIVE)
    if carried:
        raise SystemExit(f"the native remote links {sorted(carried)}, whose C libraries are not in its list")
    return [found[key] for key in sorted(found)]


def android_libraries(spare):
    """A name and a text for each library in `libraries.txt`."""
    for line in LIBRARIES.read_text(encoding="utf-8").splitlines():
        module, licenses = line.split(" | ")
        name = next((name for start, name in LIBRARY_NAMES.items() if module.startswith(start)), module.split(":")[1])
        for license in licenses.split("; "):
            if (module, license) in LIBRARY_DECLINED:
                continue
            if (module, license) in LIBRARY_TEXTS:
                name, text = LIBRARY_TEXTS[module, license]
                yield name, read(text) if isinstance(text, Path) else text
            elif license in LIBRARY_LICENSES:
                yield name, spare[LIBRARY_LICENSES[license]]
            else:
                raise SystemExit(f"{module} has the license {license!r}, and there is no text for it")
        if module in LIBRARY_PARTS:
            name, path = LIBRARY_PARTS[module]
            yield name, read(path)


def files_of(package):
    folder = Path(package["manifest_path"]).parent
    names = re.compile(r"(un)?licen[sc]e|copying|copyright|notice", re.IGNORECASE)
    found = []
    while not found:
        found = [read(p) for p in sorted(folder.iterdir()) if p.is_file() and names.match(p.name) and p.suffix != ".rs"]
        # A package from a git repository of several has the license at the top of the repository.
        if not package["source"].startswith("git+") or (folder / ".git").exists() or folder == folder.parent:
            break
        folder = folder.parent
    return found


def texts_of(package, spare):
    """The texts that go with this package. `spare` has texts of other packages, by license."""
    expression = (package["license"] or "").replace("/", " OR ")
    files = files_of(package)
    if "AND" in expression:
        if not files:
            raise SystemExit(f"{package['name']} has several licenses, but no license file")
        return files
    offered = [name.strip(" ()").split(" WITH ")[0] for name in expression.split(" OR ")]
    chosen = next((name for name in CHOICE if name in offered), offered[0])
    if not files:
        return [standard(package, chosen, spare)]
    if chosen in WORDS:
        matching = [text for text in files if WORDS[chosen] in flat(text)]
        # A file for each license: take the chosen one, with any notice.
        if matching and len(offered) > 1:
            return matching + [t for t in files if not any(words in flat(t) for words in WORDS.values())
                               and "copyright" in t.lower()]
        if chosen == "MIT" and not matching:
            return files + [standard(package, chosen, spare)]
    return files


def standard(package, name, spare):
    if name == "MIT":
        # Such as "the objc2 authors", for all packages of that repository.
        project = re.match(r"https://[^/]+/[^/]+/([^/]+?)(\.git)?(/|$)", package["repository"] or "")
        authors = ", ".join(re.sub(r"\s*<.*?>", "", a) for a in package["authors"])
        return MIT.format(authors=authors or f"the {project.group(1) if project else package['name']} authors")
    if name not in spare:
        raise SystemExit(f"{package['name']} has no license file, and there is no text for {name!r}")
    return spare[name]


def spare_texts(packages):
    spare = {"WTFPL": WTFPL, "MPL-2.0": read(TEXTS / "MPL-2.0.txt")}
    for package in packages:
        for text in files_of(package):
            for name, words in WORDS.items():
                # Only a text that names no one in particular fits another package.
                if words in flat(text) and name in ("Apache-2.0", "Unlicense", "BSL-1.0") and name not in spare:
                    spare[name] = text
    return spare


def joined(others, packages, spare):
    """The file: what `others` names, the standard library, and the packages."""
    names, texts = defaultdict(list), {}
    def add(name, text):
        if name in NOTES:
            text = NOTES[name].format(url=ffmpeg_url()) + "\n\n" + text
        texts.setdefault(flat(text), text)
        if name not in names[flat(text)]:
            names[flat(text)].append(name)
    for name, text in others:
        add(name, text)
    add("Rust standard library", MIT.format(authors="The Rust Project Contributors"))
    for package in packages:
        for text in texts_of(package, spare):
            add(package["name"], text)
    parts = sorted(names, key=lambda key: [name.lower() for name in names[key]])
    return SEPARATOR.join(", ".join(names[key]) + "\n\n" + texts[key] for key in parts) + "\n"


def generate():
    """Each file with its text."""
    packages, native = linked()
    others = [(name, read(ROOT / path)) for name, path in OTHERS.items()]
    for package, files in NATIVE.items():
        folder = Path(native[package]["manifest_path"]).parent
        others += [(name, read(folder / path)) for name, path in files.items()]
    yield OUTPUT, joined(others, packages, spare_texts(packages))

    packages = linked_by_native_remote(NATIVE_ANDROID)
    spare = spare_texts(packages)
    yield TEXTS / "remote-android.txt", joined(android_libraries(spare), packages, spare)

    if re.search(r"^[\s-]*(packages|package|carthage):|\.xcframework\b(?<!KmRemoteNative\.xcframework)",
                 APPLE_PROJECT.read_text(encoding="utf-8"), re.MULTILINE):
        raise SystemExit(f"{APPLE_PROJECT.relative_to(ROOT)} names a package: put its license in the Apple list")
    packages = linked_by_native_remote(NATIVE_APPLE)
    yield TEXTS / "remote-apple.txt", joined([], packages, spare_texts(packages))


def main():
    old = []
    for output, result in generate():
        name = output.relative_to(ROOT)
        if "--check" not in sys.argv[1:]:
            output.write_bytes(result.encode())
            print(f"{name}: {len(result.split(SEPARATOR))} texts, {len(result) // 1024} KB")
        elif not output.exists() or output.read_bytes() != result.encode():
            old.append(str(name))
    if old:
        raise SystemExit(f"not up to date: {', '.join(old)}. Run: python3 tools/dev/licenses.py")


if __name__ == "__main__":
    main()
