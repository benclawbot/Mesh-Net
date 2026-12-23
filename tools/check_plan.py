"""Verify the v2.1 release packet and every in-repo Markdown link. Standard library, offline."""
import csv
import hashlib
import re
import unicodedata
from collections import Counter
from pathlib import Path, PurePosixPath
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
PACK = ROOT / "docs/plan/v2.1"
CARDS = ROOT / "docs/roadmap"


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_manifest(path):
    entries = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        m = re.fullmatch(r"([0-9a-f]{64})  (.+)", line)
        require(m is not None, f"Malformed digest line: {path.name}")
        key = m[2]
        parts = PurePosixPath(key).parts
        require(key not in entries and not key.startswith(("/", ".")) and ".." not in parts
                and key == str(PurePosixPath(key)), f"Unsafe or duplicate manifest path: {key}")
        entries[key] = m[1]
    return entries


public = read_manifest(PACK / "SHA256SUMS")
contents = {p.relative_to(PACK).as_posix() for p in PACK.rglob("*") if p.is_file()}
require(contents == set(public) | {"SHA256SUMS"}, "Missing or unmanifested file in v2.1 packet")
for name, h in public.items():
    require(digest(PACK / name) == h, f"Public packet hash mismatch: {name}")

require(digest(PACK / "Original-SHA256SUMS.txt") ==
        "51d2c798a4e74f1fd5b98fa9ec815c0c93ec6560ce1c43d2fe37529026a42db5",
        "Original v2.1 manifest differs from the reviewed archive")
original = read_manifest(PACK / "Original-SHA256SUMS.txt")
historical = {n for n in original if n.startswith("sources/")}
require(len(original) == 40 and len(historical) == 5, "Unexpected v2.1 source inventory")
require(all(not (PACK / n).exists() for n in historical), "Superseded source not for this packet")
adapted = {"README.md", "Sources.md"}
unchanged = set(original) - historical - adapted
for n in unchanged:
    require(public.get(n) == original[n], f"Reviewed original differs: {n}")
require(set(public) == set(original) - historical | {"Provenance.md", "Original-SHA256SUMS.txt"},
        "Unexpected public packet scope")
require(digest(PACK / "Resource-Mesh-Calculator-v2.1.html") ==
        "8ef57cf9a71fc04a8fb89227aa9d5993f2b2a2347608d6ceec650ba184171ed7", "Calculator changed")
require(digest(PACK / "Resource-Mesh-Review-v2.1.pdf") ==
        "d760d1464df3e2f6b47678165299e32b15107091c2c101cb3523bd8230bd7e6d", "Illustrated review changed")

accept = (PACK / "evidence/Acceptance.md").read_text(encoding="utf-8")
ordered = re.findall(r"^\| ([TV]\d{2}) \| ([^|]+?) · ([^|]+?) \|", accept, re.MULTILINE)
with (CARDS / "gate-ledger.csv").open(encoding="utf-8", newline="") as f:
    ledger = list(csv.DictReader(f))
expected = {f"{kind}{i:02d}" for kind in "TV" for i in range(1, 21)}
require({r[0] for r in ordered} == expected and len(ordered) == len(ledger) == 40,
        "All 40 unique live requirements must be represented")
require([(r["id"], r["applicable_stage"], r["responsible_role"]) for r in ledger] == ordered,
        "Gate mapping differs from reviewed acceptance matrix")
for r in ledger:
    require(r["live_status"] in {"PASS", "FAIL", "BLOCKED", "UNRUN", "EXCLUDED"}, f"Invalid status: {r['id']}")
    if r["live_status"] != "UNRUN":
        require(r["reviewed_build_or_scope"].strip() and r["redacted_evidence_reference"].strip(),
                f"Disposition needs scope and public-safe evidence: {r['id']}")
for name, pattern, count in [("Revision-2.1.md", r"^\| (\d{2}) \|", 19),
                             ("Challenge-Register.md", r"^\| R(\d{2}) ·", 21)]:
    found = re.findall(pattern, (PACK / name).read_text(encoding="utf-8"), re.MULTILINE)
    require(sorted(map(int, found)) == list(range(1, count + 1)), f"Incomplete register: {name}")
require(set(re.findall(r"^\| (P0-\d\d) ·", (CARDS / "p0-discovery.md").read_text(), re.MULTILINE))
        == {f"P0-{i:02d}" for i in range(1, 10)}, "Missing discovery work item")


def prose(path):
    # Do not interpret sample commands and code as documentation links/headings.
    fence = None
    for line in path.read_text(encoding="utf-8").splitlines():
        mark = re.match(r"^\s*(`{3,}|~{3,})", line)
        if mark and fence is None:
            fence = mark[1][0]
        elif mark and mark[1][0] == fence:
            fence = None
        elif fence is None:
            yield line


def anchors(path):
    ids = set()
    counts = Counter()
    for line in prose(path):
        head = re.match(r"^#{1,6}\s+(.+?)\s*#*\s*$", line)
        if head:
            text = head[1].lower()
            base = "".join(c for c in text if c in " -_" or unicodedata.category(c)[0] in "LN").replace(" ", "-")
            key = base if not counts[base] else f"{base}-{counts[base]}"
            counts[base] += 1
            ids.add(key)
        ids.update(re.findall(r'<a\s+(?:name|id)="([^"]+)"', line))
    return ids


def md_files():
    # Only declared source/doc trees; never scan target/, .git/ or runtime state.
    yield from ROOT.glob("*.md")
    for tree in ("docs", "crates", "examples", "tools", ".github"):
        yield from (ROOT / tree).rglob("*.md")


targets = {}
internal = 0
for page in md_files():
    for line in prose(page):
        for dest in re.findall(r"!?\[[^\]\n]*\]\(([^)\n]+)\)", line):
            url = urlsplit(dest.strip("<>"))
            if url.scheme:
                require(url.scheme in {"https", "http", "mailto"}, f"Unexpected URI in {page}: {dest}")
                continue  # Reference only, not a live external-site availability check.
            require(not url.netloc, f"Unexpected network destination in {page}: {dest}")
            out = (page.parent / unquote(url.path)).resolve() if url.path else page
            require(out.is_relative_to(ROOT) and out.exists(), f"Broken local link: {page.name} -> {dest}")
            if url.fragment and out.suffix.lower() == ".md":
                if out not in targets:
                    targets[out] = anchors(out)
                require(unquote(url.fragment) in targets[out], f"Missing anchor: {page.name} -> {dest}")
            internal += 1
print(f"Plan verified: {len(public)} packet digests; {len(unchanged)} unchanged originals; "
      f"{len(ledger)} live gates, 19 revisions, 21 findings, 9 P0 items; {internal} local links.")
