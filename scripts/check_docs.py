"""The documents: every relative link names a file and a heading that exist, every khanij name is one the library has, and every ```cyrius
block builds without a warning, runs and returns 0.

    python3 -I -B scripts/check_docs.py

A block is the body of a function. A line that ends in `# 172.164` after a fmt_float must print that number. A block that uses a bridge gets
the bridge's bundle and its library's. rust-old/ and lib/ are not read.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / "build" / "docs"
CHEMISTRY = ("lib/hisab.cyr", "lib/kimiya.cyr", "dist/khanij.cyr", "dist/khanij-chemistry.cyr")
FLUIDS = ("lib/pravash.cyr", "dist/khanij.cyr", "dist/khanij-fluids.cyr")
SHOWN = re.compile(r"(?m)^\s*fmt_float\(.*;\s+# (-?[\d.]+)\s*$")


def slugs(text):
    """The anchors GitHub gives the headings of a Markdown text."""
    text = re.sub(r"(?ms)^```.*?^```", "", text)
    return {re.sub(r"[^\w\- ]", "", re.sub(r"\[(.+?)\]\(.*?\)", r"\1", h).lower()).replace(" ", "-") for h in re.findall(r"(?m)^#+ +(.+?) *$", text)}


def links(path, text):
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        if re.match(r"[a-z]+:", link):
            continue
        name, _, heading = link.partition("#")
        to = path.parent / name if name else path
        if not to.exists():
            yield "no file %s" % link
        elif heading and heading not in slugs(to.read_text()):
            yield "no heading %s" % link


def run(name, block):
    """What is wrong with a block, or None."""
    needs = CHEMISTRY if re.search(r"\bKhanijSpecies\b|khanij_reaction_", block) else FLUIDS if "Pv" in block else ("dist/khanij.cyr",)
    source = WORK / (name + ".cyr")
    body = "".join("    " + l + "\n" for l in block.splitlines())
    source.write_text("".join('include "%s"\n' % n for n in needs) + "\nfn main() {\n    alloc_init();\n" + body + "    return 0;\n}\n\nvar r = main();\nsys_exit_group(r);\n")
    built = subprocess.run(["cyrius", "build", str(source), str(WORK / name)], cwd=ROOT, capture_output=True, text=True)
    said = built.stdout + built.stderr
    if built.returncode or re.search(r"(?m)^warning:(?!.*large static data)", said):
        return "does not build:\n" + "\n".join(re.findall(r"(?m)^.*(?:error|warning).*$", said)[:4])
    ran = subprocess.run([str(WORK / name)], capture_output=True, text=True)
    if ran.returncode:
        return "returns %d" % ran.returncode
    missing = [n for n in SHOWN.findall(block) if n not in ran.stdout]
    return "does not print %s" % ", ".join(missing) if missing else None


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    files = sorted([*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md")])
    source = "\n".join(p.read_text() for p in (ROOT / "src").glob("*.cyr"))
    has = set(re.findall(r"\b\w+\b", source)) | {"KHANIJ_LOGGING", "KHANIJ_LOG"}
    wrong, blocks = [], 0
    for path in files:
        text = path.read_text()
        where = path.relative_to(ROOT)
        wrong += ["%s: %s" % (where, w) for w in links(path, text)]
        if path.name != "CHANGELOG.md":
            names = set(re.findall(r"\b(?:khanij_[a-z]\w*|Khanij[A-Z]\w*|KHANIJ_[A-Z]\w*)\b(?!\*|_)", text))
            wrong += ["%s: the library has no %s" % (where, n) for n in sorted(names - has) if not n.endswith("_") and n != "KhanijError"]
        for block in re.findall(r"(?ms)^```cyrius\n(.*?)^```$", text):
            blocks += 1
            e = run("%s-%d" % (path.stem, blocks), block)
            wrong += ["%s: block %d %s" % (where, blocks, e)] if e else []
    print("\n".join(wrong))
    print("documents: %d files, %d blocks of code, %d wrong" % (len(files), blocks, len(wrong)))
    return 1 if wrong or not blocks else 0


if __name__ == "__main__":
    sys.exit(main())
