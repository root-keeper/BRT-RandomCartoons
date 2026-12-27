#!/usr/bin/env python3
"""Run the serial-specific Android shell protocol against a temporary tree."""
import os
from pathlib import Path
import sys

assert sys.argv[1:5] == ["-s", "fixture", "shell", "-T"] and len(sys.argv) == 6
os.chdir(Path(__file__).parent)
assert Path("media").is_dir() and Path("fake").is_symlink()
script = sys.argv[5].replace("/sdcard", os.getcwd() + "/remote")
script = script.replace("/storage/", os.getcwd() + "/storage/")
assert "rm -" not in script and "/sdcard" not in script

if Path("denied").exists():
    sys.exit("Permission denied")
if Path("offline").exists():
    sys.exit("device offline")
if "df -k" in script:
    if Path("low").exists():
        print("Filesystem 1K-blocks Used Available Use% Mounted on\ndisk 100 99 1 99% .")
        sys.exit(0)
    if Path("unknown").exists():
        script = script.replace("df -k .", ":")
for flag, token in [("disconnect", "cat >"), ("rename", "echo published"), ("unsupported", ".test")]:
    if Path(flag).exists() and token in script:
        sys.exit(1)
if Path("size").exists():
    script = script.replace("wc -c", "echo 1")
if Path("hash").exists():
    script = script.replace("sha256sum", "echo invalid")
os.execl("/bin/sh", "sh", "-c", script)
