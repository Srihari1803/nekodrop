"""Collect resolved dependency license notices, preserving original license files."""
import json
import pathlib
import shutil
import subprocess
import sys

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
data = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1",
     "--filter-platform", "x86_64-pc-windows-msvc"], text=True
))
resolved = {node["id"] for node in data["resolve"]["nodes"]}
with (out / "ThirdPartyNotices.txt").open("w", encoding="utf-8") as index:
    index.write("Luft Drop dependency notices (resolved Windows build; may include test/build dependencies).\n")
    for package in sorted(data["packages"], key=lambda p: (p["name"], p["version"])):
        if package["id"] not in resolved or package["name"] == "luftdrop":
            continue
        name = f'{package["name"]}-{package["version"]}'
        index.write(f'\n{name}: {package.get("license") or "See license file"}\n{package.get("repository") or ""}\n')
        directory = pathlib.Path(package["manifest_path"]).parent
        files = {f for f in directory.iterdir() if f.is_file() and f.name.lower().startswith(("license", "licence", "copyright", "notice", "copying"))}
        if package.get("license_file"):
            files.add(directory / package["license_file"])
        for src in sorted(files):
            if src.is_file():
                dest = out / name / src.name
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(src, dest)
