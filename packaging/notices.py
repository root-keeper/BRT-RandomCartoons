"""Collect licenses for both target trees, including build dependencies."""
from pathlib import Path
import json
import os
import shutil
import subprocess
import re

def output(*args):
    return subprocess.check_output(args, text=True)

dest = Path("target/legal")
dest.mkdir(exist_ok=True)
packages = json.loads(output("cargo", "metadata", "--locked", "--format-version", "1"))["packages"]
targets = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-gnu"]
trees = [output("cargo", "tree", "--locked", "--target", t, "--prefix", "none", "--format", "{p}") for t in targets]
keys = [set(re.findall(r"^([\w-]+) v([^\s]+)", t, re.M)) for t in trees]
with open("docs/DEPENDENCIES.md", "w") as inventory, (dest / "crates.txt").open("w") as texts:
    print("# Locked crate inventory\n\nL and W cover Linux and Windows trees including build dependencies. A dash marks other locked packages.\n\n| Package | Target | Declared license |\n|---|---|---|",file=inventory)
    for p in packages:
        if not p["source"]:
            continue
        name, version = p["name"], p["version"]
        used = "".join(c for c, k in zip("LW", keys) if (name,version) in k)
        print(f"| [{name} {version}](https://crates.io/crates/{name}/{version}) | {used or '-'} | {p['license']} |",file=inventory)
        if not used:
            continue
        src = Path(p["manifest_path"]).parent
        print(f"\n=== {name} {version} · {p['license']} ===\n{p['repository'] or ''}",file=texts)
        files = [x for x in src.iterdir() if x.name.lower().startswith(("license","licence","copying","notice","copyright"))]
        if name == "epaint_default_fonts":
            files.extend((src/"fonts").glob("*.txt"))
        if name == "option-ext":
            shutil.copytree(src, dest/"option-ext-source",dirs_exist_ok=True)
        if not files:
            if "Apache-2.0" in p["license"]:
                files.append(Path("/usr/share/common-licenses/Apache-2.0"))
            elif p["license"] == "CC0-1.0":
                files.append(Path("/usr/share/common-licenses/CC0-1.0"))
            elif p["license"] == "BSL-1.0":
                files.append(Path("/usr/share/common-licenses/BSL-1.0"))
            else:
                raise ValueError(name)
        for f in sorted(files):
            for entry in sorted(f.rglob("*")) if f.is_dir() else [f]:
                if entry.is_file():
                    print(entry.name,entry.read_text(),sep="\n",file=texts)
rust = Path(output("rustc","--print","sysroot").strip())/"share/doc/rust"
shutil.copy(rust/"COPYRIGHT-library.html",dest)
shutil.copytree(rust/"licenses",dest/"rust-licenses",dirs_exist_ok=True)
for component in ["nsis","mingw-w64-common"]:
    shutil.copy(Path(os.getenv("DOC_ROOT","/usr/share/doc"))/component/"copyright",dest/(component+".txt"))
for file in ["LICENSE","THIRD_PARTY_NOTICES.md","docs/DEPENDENCIES.md"]:
    shutil.copy(file,dest)
