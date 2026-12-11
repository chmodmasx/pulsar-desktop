#!/usr/bin/env python3
"""Prepare a local, pinned core source for the modern Linux test build.

No upstream repositories or Cargo cache files are modified. Run from the
desktop workspace root with a clean checkout of the revision in Cargo.lock.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

PIN = "9a963742fb6b0aa89ac68d923e9d3ee84b0e8232"
CORE_URL = "https://github.com/PulsarDesk/pulsar-core"
core = Path(sys.argv[1]).resolve()
if subprocess.check_output(["git", "-C", str(core), "rev-parse", "HEAD"], text=True).strip() != PIN:
    raise SystemExit("Unexpected core revision")
lock = Path("Cargo.lock").read_text()
if f'git+{CORE_URL}#{PIN}' not in lock:
    raise SystemExit("Desktop lock no longer matches the audited core revision")
src = core / "crates/pulsar-core/src"

def replace_once(path, old, new):
    data = path.read_text()
    if data.count(old) != 1:
        raise SystemExit(f"Unexpected source in {path}: {old}")
    path.write_text(data.replace(old, new, 1))

# Older pipewiresrc requests at least eight buffers by default; recent KWin
# offers at most four. Do not override the compositor's upper limit.
for rel in ("capture/frames.rs", "pipeline/gst.rs"):
    replace_once(src / rel,
                 "pipewiresrc fd={fd} path={node_id} do-timestamp=true",
                 "pipewiresrc fd={fd} path={node_id} min-buffers=1 do-timestamp=true")
# Keep the assertion on the raw-frame source in sync.
replace_once(src / "capture/frames.rs",
             'assert!(d.starts_with("pipewiresrc fd=7 path=42 "));',
             'assert!(d.starts_with("pipewiresrc fd=7 path=42 min-buffers=1 "));')
# Modern GStreamer NVENC: the old preset is incompatible with R590+ drivers.
# Use the documented nvh26Xenc properties on the 1.28 build; the native SDK
# encoder remains unchanged. This overlay is intentionally not used by 1.20 CI.
replace_once(src / "pipeline/gst.rs",
             "preset=low-latency-hq rc-mode=cbr",
             "preset=p4 tune=ultra-low-latency rc-mode=cbr")
# Only the build checkout uses this local source; keep upstream manifests intact
# in Git and retain the other two pinned dependencies on the core repository.
replace_once(Path("Cargo.toml"),
             'pulsar-core = { git = "' + CORE_URL + '" }',
             'pulsar-core = { path = ' + json.dumps(str(core / "crates/pulsar-core")) + ' }')
print("Prepared audited PipeWire and NVENC changes against", PIN)
