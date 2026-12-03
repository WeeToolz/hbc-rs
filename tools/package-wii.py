"""Package a built Wii DOL for launch through the Homebrew Channel."""

import argparse
import hashlib
from pathlib import Path
import xml.etree.ElementTree as ET
import zipfile
from dolphin_test_support import dol_entry_offset


def without_loader_arguments(data: bytes) -> bytes:
    _, entry_offset = dol_entry_offset(data)
    marker = entry_offset + 4
    if data[marker:marker + 28] != b"_arg" + bytes(24):
        raise ValueError("DOL entry has no valid loader argument marker")
    return data[:marker] + bytes(4) + data[marker + 4:]


def package(root: Path, diagnostics: bool, no_loader_arguments: bool = False) -> Path:
    suffix = "-diagnostic" if diagnostics else "-no-argv" if no_loader_arguments else ""
    name = f"hbc-rs{suffix}"
    dol = root / "target" / ("hbc-rs-startup.dol" if diagnostics else "hbc-rs.dol")
    data = dol.read_bytes()
    if no_loader_arguments:
        data = without_loader_arguments(data)
    stage = root / "target" / f"wii{suffix}-sd"
    app_dir = stage / "apps" / name
    app_dir.mkdir(parents=True, exist_ok=True)
    (app_dir / "boot.dol").write_bytes(data)
    app = ET.Element("app", version="1")
    fields = {
        "name": "HBC Rust" + {
            "-diagnostic": " Diagnostic", "-no-argv": " No Args", "": "",
        }[suffix],
        "version": "0.1.0",
        "short_description": "Wii startup fault diagnosis" if diagnostics else "Rust port of the Homebrew Channel",
        "long_description": "Local Wii test build. This application is not a channel installer.",
    }
    for key, value in fields.items():
        ET.SubElement(app, key).text = value
    # Match the launch policy of the working C reference app on CARROT.
    ET.SubElement(app, "no_ios_reload")
    ET.SubElement(app, "ahb_access")
    ET.indent(app)
    ET.ElementTree(app).write(app_dir / "meta.xml", encoding="UTF-8", xml_declaration=True)
    archive = root / "target" / f"hbc-rs-wii{suffix}.zip"
    with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as output:
        for filename in ("boot.dol", "meta.xml"):
            output.write(app_dir / filename, f"apps/{name}/{filename}")
    with zipfile.ZipFile(archive) as output:
        bad_entry = output.testzip()
        if bad_entry is not None or output.read(f"apps/{name}/boot.dol") != data:
            raise RuntimeError("Package verification failed")
        metadata = ET.fromstring(output.read(f"apps/{name}/meta.xml"))
        if metadata.find("no_ios_reload") is None or metadata.find("ahb_access") is None:
            raise RuntimeError("Package launch policy is missing")
    print(f"Verified {archive}")
    print(f"DOL SHA-256: {hashlib.sha256(data).hexdigest()}")
    return archive


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    variants = parser.add_mutually_exclusive_group()
    variants.add_argument("--diagnostics", action="store_true")
    variants.add_argument("--no-loader-arguments", action="store_true",
                          help="Package the normal DOL with only the loader argument marker cleared")
    args = parser.parse_args()
    package(Path(__file__).resolve().parents[1], args.diagnostics, args.no_loader_arguments)
