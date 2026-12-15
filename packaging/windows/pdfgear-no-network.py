#!/usr/bin/env python3
"""PDFgear: take the internet out of the build.

Run after `cargo fetch` and before `cargo build`, from the repository root:

    python packaging/windows/pdfgear-no-network.py

1. Patches the `ureq` HTTP client (the only HTTP client the app contains; the update checker and the
   font downloader use it) so that every request fails before any DNS lookup or socket is opened.
2. Audits the app's dependency tree and FAILS if any other known HTTP client, or a Windows HTTP API
   binding, has appeared (for example after an upstream update), so a new way online can never slip in.

Writes `.pdfgear-nonet` containing the number of ureq copies patched, for the check after the build.
"""
import json
import pathlib
import subprocess
import sys

MARK = "PDFgear: network access is removed in this build"
STUB = (
    '    if true { return Err(Error::Io(std::io::Error::new('
    'std::io::ErrorKind::PermissionDenied, "%s"))); }\n' % MARK
)
# file -> (start of the function, end of its signature)
EDITS = {
    "src/run.rs": ("pub(crate) fn run(", ") -> Result<Response<Body>, Error> {\n"),
    "src/pool.rs": ("pub fn run_connector(", "{\n"),
}
BANNED_CRATES = {
    "reqwest", "hyper", "hyper-util", "attohttpc", "minreq", "isahc", "surf", "curl", "curl-sys",
    "tungstenite", "tokio-tungstenite", "http-client", "awc", "actix-web", "tiny_http", "self_update",
}
BANNED_FEATURES = ("Win32_Networking_WinHttp", "Win32_Networking_WinInet")
TARGET = "x86_64-pc-windows-msvc"


def fail(msg):
    print("NO-NETWORK FAILED: " + msg, file=sys.stderr)
    sys.exit(1)


def run(*cmd):
    r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode != 0:
        fail("%s\n%s" % (" ".join(cmd), (r.stderr or "")[-2000:]))
    return r.stdout


def patch_file(path, anchor, closer):
    text = path.read_text(encoding="utf-8")
    if MARK in text:
        return False
    i = text.find(anchor)
    if i < 0:
        fail("%s: cannot find `%s`. ureq changed; the patch needs updating." % (path, anchor))
    j = text.find(closer, i)
    if j < 0:
        fail("%s: cannot find the end of `%s`. ureq changed; the patch needs updating." % (path, anchor))
    k = j + len(closer)
    path.write_text(text[:k] + STUB + text[k:], encoding="utf-8", newline="")
    return True


def main():
    meta = json.loads(run("cargo", "metadata", "--format-version", "1", "--locked"))
    ureqs = [pathlib.Path(p["manifest_path"]).parent for p in meta["packages"] if p["name"] == "ureq"]
    for root in ureqs:
        for rel, (anchor, closer) in EDITS.items():
            f = root / rel
            if not f.is_file():
                fail("%s is missing; is `cargo fetch` done?" % f)
            if patch_file(f, anchor, closer):
                print("patched", f)
            if MARK not in f.read_text(encoding="utf-8"):
                fail("patch did not stick in %s" % f)
    pathlib.Path(".pdfgear-nonet").write_text(str(len(ureqs)))
    print("ureq copies made offline: %d" % len(ureqs))

    tree = run("cargo", "tree", "-p", "pdfcraft", "--target", TARGET, "-e", "normal",
               "--prefix", "none", "--locked", "-f", "{p} [{f}]")
    names = set()
    for line in tree.splitlines():
        line = line.strip()
        if not line:
            continue
        name = line.split()[0]
        names.add(name)
        for feat in BANNED_FEATURES:
            if feat in line:
                fail("%s enables %s (a Windows HTTP API)" % (name, feat))
    bad = sorted(names & BANNED_CRATES)
    if bad:
        fail("the app now contains other network crates: %s. The patch needs extending." % ", ".join(bad))
    print("audit passed: no other HTTP client in the app")


if __name__ == "__main__":
    main()
