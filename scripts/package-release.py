"""Package and smoke-test the release binary built for the current host."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory


def copy_notices(metadata, destination):
    packages = {package["id"]: package for package in metadata["packages"]}
    deps = {node["id"]: node["deps"] for node in metadata["resolve"]["nodes"]}
    root = metadata["resolve"]["root"]
    seen = {root}
    pending = [root]
    while pending:
        package_id = pending.pop()
        for dependency in deps[package_id]:
            dependency_id = dependency["pkg"]
            if dependency_id not in seen and any(
                kind["kind"] is None for kind in dependency["dep_kinds"]
            ):
                seen.add(dependency_id)
                pending.append(dependency_id)

    for package_id in sorted(seen - {root}):
        package = packages[package_id]
        crate = Path(package["manifest_path"]).parent
        files = {
            file for file in crate.iterdir()
            if file.is_file() and file.name.lower().startswith(
                ("license", "licence", "copying", "copyright", "notice", "unlicense")
            )
        }
        if package["license_file"]:
            files.add(crate / package["license_file"])
        if package["name"] in {"lindera", "lindera-dictionary", "lindera-unidic"}:
            files.add(Path("licenses/Lindera.txt"))
        if not files:
            raise SystemExit(f"No license or notice files found for {package_id}")
        crate_destination = destination / f'{package["name"]}-{package["version"]}'
        crate_destination.mkdir(parents=True)
        for file in sorted(files):
            shutil.copyfile(file, crate_destination / file.name)

    sysroot = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    rust_docs = sysroot / "share" / "doc" / "rust"
    rust_destination = destination / "rust"
    shutil.copytree(rust_docs / "licenses", rust_destination / "licenses")
    shutil.copyfile(rust_docs / "COPYRIGHT-library.html", rust_destination / "COPYRIGHT-library.html")


def package_release(target):
    compiler = subprocess.check_output(["rustc", "-vV"], text=True)
    if f"host: {target}" not in compiler.splitlines():
        raise SystemExit(f"Expected a native build for {target}")

    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target,
    ]))
    root = next(package for package in metadata["packages"] if package["id"] == metadata["resolve"]["root"])
    version = root["version"]
    name = f"segzify-v{version}-{target}"
    executable = "segzify.exe" if os.name == "nt" else "segzify"
    archive_format = "zip" if os.name == "nt" else "gztar"
    binary = Path(metadata["target_directory"]) / "release" / executable
    output = Path("dist").resolve()
    output.mkdir(exist_ok=True)

    with TemporaryDirectory() as temporary:
        work = Path(temporary)
        package = work / name
        package.mkdir()
        shutil.copy2(binary, package / executable)
        for file in ("LICENSE", "README.md"):
            shutil.copyfile(file, package / file)
        copy_notices(metadata, package / "licenses")
        archive = shutil.make_archive(str(output / name), archive_format, work, name)
        unpacked = work / "unpacked"
        shutil.unpack_archive(archive, unpacked)
        binary = unpacked / name / executable
        reported_version = subprocess.check_output([binary, "--version"], text=True).strip()
        if reported_version != f"segzify {version}":
            raise SystemExit(f"Unexpected version: {reported_version}")
        converted = subprocess.check_output([binary], input="国語を学ぶ".encode())
        if converted.decode().strip() != "國語を學ぶ":
            raise SystemExit(f"Unexpected conversion: {converted!r}")
    print(archive)


if __name__ == "__main__":
    package_release(sys.argv[1])
