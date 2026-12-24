"""Runs hub's smoke test on this repo's release archives, before the title is
in the public catalog (a private repo's release cannot be downloaded without
a token): writes a catalog.json holding only this title, serves it and the
archives on 127.0.0.1, and points av there.

    python3 smoke-local.py MANIFEST.toml DIST_DIR SMOKE.py

DIST_DIR holds <id>-<target>.tar.gz and .zip; SMOKE.py is
hub/tools/smoke.py. Needs av on PATH and Python 3.11.
"""
import functools
import hashlib
import http.server
import json
import os
import pathlib
import re
import subprocess
import sys
import threading
import tomllib

manifest, dist, smoke = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
title = tomllib.loads(pathlib.Path(manifest).read_text(encoding="utf-8"))
name = title["id"]


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


server = http.server.ThreadingHTTPServer(
    ("127.0.0.1", 0), functools.partial(Quiet, directory=str(dist)))
base = f"http://127.0.0.1:{server.server_address[1]}/"

platforms = {}
for archive in sorted(dist.iterdir()):
    if m := re.fullmatch(re.escape(name) + r"-(.+)\.(?:tar\.gz|zip)", archive.name):
        data = archive.read_bytes()
        platforms[m[1]] = {"url": base + archive.name, "size": len(data),
                           "sha256": hashlib.sha256(data).hexdigest()}
title.setdefault("requires", {})
title.update(version="smoke", page="", news=[], platforms=platforms,
             system_deps=title["requires"].pop("system_deps", []))
(dist / "catalog.json").write_text(json.dumps(
    {"schema_version": 1, "catalog_generated_at": "2026-01-01T00:00:00Z",
     "collections": {}, "titles": {name: title}}), encoding="utf-8")

threading.Thread(target=server.serve_forever, daemon=True).start()
env = dict(os.environ, AV_CATALOG_URL=base + "catalog.json")
sys.exit(subprocess.run([sys.executable, smoke, name], env=env).returncode)
