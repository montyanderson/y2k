#!/usr/bin/env python3
"""Load a skin through the installed ARM player's control socket on a clean temporary session."""
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

root = Path(sys.argv[1])
skin = sys.argv[2]
qemu = ["chroot", str(root), "/tmp/qemu-arm-static", "-cpu", "cortex-a7", "-E", "LD_BIND_NOW=1"]
fixtures = "/usr/share/reborn/fixtures"
with tempfile.TemporaryDirectory(dir=root / "tmp") as tmp:
    work = "/" + str(Path(tmp).relative_to(root))
    socket = work + "/control.sock"
    proc = subprocess.Popen(qemu + ["-E", "REBORN_SKINS=/tmp/stock-skins", "/usr/bin/reborn",
                            "--headless", "--data-dir", work + "/data", "--socket", socket,
                            "--music-dir", fixtures, "--fixtures", fixtures])
    def control(*args):
        return json.loads(subprocess.check_output(qemu + ["/usr/bin/rebornctl", *args, "--json",
                                                         "--socket", socket], timeout=60))
    try:
        for _ in range(300):
            if (Path(tmp) / "control.sock").is_socket():
                break
            if proc.poll() is not None:
                raise RuntimeError(f"player exited with {proc.returncode}")
            time.sleep(0.1)
        selected = control("theme", skin) if skin != "classic" else control("theme")
        active = selected["active"]
        if selected["theme"] != skin or active["id"] != skin or active["name"] != "y2k" or active["warnings"]:
            raise RuntimeError(f"skin failed to load cleanly: {selected}")
        if len(sys.argv) == 4:
            if control("status")["build_id"] != sys.argv[3]:
                raise RuntimeError("installed player does not match this release commit")
            control("test", "decoder")
            control("test", "database")
        print(f"ARM player loaded {active['name']} ({skin}) with {len(active['layouts'])} layouts.")
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            proc.kill()
            proc.wait()
