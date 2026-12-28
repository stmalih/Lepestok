"""Read-only mirror of the latest verified Lepestok release. No upload endpoint."""
import hashlib
import json
import re
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.request import Request, urlopen

REPO = "stmalih/Lepestok"
latest = None


def get(url, limit):
    with urlopen(Request(url, headers={"User-Agent": "Lepestok-Mirror"}), timeout=30) as resp:
        data = resp.read(limit+1)
        if len(data) > limit:
            raise ValueError("size limit")
        return data


def refresh():
    global latest
    while True:
        try:
            r = json.loads(get(f"https://api.github.com/repos/{REPO}/releases/latest", 1048576))
            tag = r["tag_name"]
            if r["draft"] or r["prerelease"] or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
                raise ValueError("invalid tag")
            name = f"Lepestok-Setup-{tag[1:]}.exe"
            asset = next(a for a in r["assets"] if a["name"] == name)
            url = f"https://github.com/{REPO}/releases/download/{tag}/{name}"
            if asset["browser_download_url"] != url or not 0 < asset["size"] <= 67108864:
                raise ValueError("invalid asset")
            if not latest or latest[0]["digest"] != asset["digest"]:
                data = get(url, asset["size"])
                digest = "sha256:" + hashlib.sha256(data).hexdigest()
                if len(data) != asset["size"] or digest != asset["digest"]:
                    raise ValueError("checksum mismatch")
                latest = (dict(tag=tag, name=name, digest=digest, source=url), data)
                print("Verified", tag, flush=True)
        except Exception as error:
            print("Refresh failed:", type(error).__name__, flush=True)
        time.sleep(900 if latest else 120)


class Mirror(BaseHTTPRequestHandler):
    def do_GET(self):
        item = latest
        if not item:
            self.send_error(503, "Release not ready")
            return
        meta, data = item
        if self.path in ("/", "/latest.json"):
            body, mime = json.dumps(meta).encode(), "application/json"
        elif self.path in ("/Lepestok-Setup.exe", "/" + meta["name"]):
            body, mime = data, "application/octet-stream"
        else:
            self.send_error(404)
            return
        self.send_response(200)
        if body is data:
            self.send_header("Content-Disposition", 'attachment; filename="'+meta["name"]+'"')
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


if __name__ == "__main__":
    threading.Thread(target=refresh, daemon=True).start()
    ThreadingHTTPServer(("0.0.0.0", 8080), Mirror).serve_forever()

