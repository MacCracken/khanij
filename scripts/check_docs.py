"""The documents: every relative link names a file and a heading that exist, every khanij name is one the library
defines, every ```cyrius block builds without a warning, runs and returns 0, and every version is the current one.

    python3 -I -B scripts/check_docs.py

A block is the body of a function. A line that ends in `# 172.164` after a fmt_float must print that text and no other.
A block that uses a bridge gets the bridge's bundle and its library's. In a ```toml block, khanij's tag is VERSION and
its dependencies' are cyrius.cyml's; docs/development/state.md names them too, and CHANGELOG.md has a section for
VERSION. That section is held to all of this, except that it may name what its `### Removed` lists. CHANGELOG.md's other
sections are about their own versions, so only their links are checked. rust-old/ and lib/ are not read.
"""
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / "build" / "docs"
# What a block includes for the first of these patterns that it has: its bridge's libraries, the core and the bridge.
BRIDGES = (
    (r"\bKhanijSpecies\b|khanij_reaction_", ("lib/hisab.cyr", "lib/kimiya.cyr", "dist/khanij.cyr", "dist/khanij-chemistry.cyr")),
    (r"\bPv[A-Z]", ("lib/pravash.cyr", "dist/khanij.cyr", "dist/khanij-fluids.cyr")),
    (r"\bDravya[A-Z]", ("lib/dravya.cyr", "dist/khanij.cyr", "dist/khanij-mechanics.cyr")),
    (r"\bBadal[A-Z]", ("lib/hisab.cyr", "lib/badal.cyr", "dist/khanij.cyr", "dist/khanij-weather.cyr")),
    (r"", ("dist/khanij.cyr",)),
)
SHOWN = re.compile(r"(?m)^( *fmt_float\(.*;) +# (-?\d.*?) *$")
NAME = re.compile(r"\b(?:khanij_[a-z]\w*|Khanij[A-Z]\w*|KHANIJ_[A-Z]\w*)\b(?!\*|_)")
VERSION = (ROOT / "VERSION").read_text().strip()
MANIFEST = tomllib.loads((ROOT / "cyrius.cyml").read_text())
TAGS = {"khanij": VERSION, **{name: d["tag"] for name, d in MANIFEST["deps"].items() if isinstance(d, dict)}}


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


def manifests(text):
    """What is wrong with the tags in a text's ```toml blocks."""
    for block in re.findall(r"(?ms)^```toml\n(.*?)^```$", text):
        try:
            deps = tomllib.loads(block).get("deps", {})
        except tomllib.TOMLDecodeError as e:
            yield "a manifest does not read: %s" % e
            continue
        for name, want in TAGS.items():
            if name in deps and deps[name].get("tag") != want:
                yield "the manifest's %s is %s, not %s" % (name, deps[name].get("tag"), want)


def section(changelog):
    """What a changelog says about this version."""
    found = re.search(r"(?ms)^## \[%s\][^\n]*\n(.*?)(?=^## \[|\Z)" % re.escape(VERSION), changelog)
    return found[1] if found else ""


def removed(text):
    """The names under the `### Removed` of a changelog's section."""
    return set(NAME.findall(" ".join(re.findall(r"(?ms)^### Removed\b(.*?)(?=^### |\Z)", text))))


def names(source):
    """Every name that Cyrius source defines: functions, types, variables and enum values."""
    values = " ".join(re.findall(r"(?s)\benum +\w+ *\{(.*?)\}", source))
    return {*re.findall(r"\b(?:fn|struct|enum|const|var) +(\w+)", source), *re.findall(r"\bKHANIJ_\w+", values)}


def current():
    """What docs/development/state.md and CHANGELOG.md do not say about this version."""
    state = (ROOT / "docs" / "development" / "state.md").read_text()
    wanted = ["**Version**: " + VERSION, "Cyrius " + MANIFEST["package"]["cyrius"]]
    for want in wanted + ["%s %s" % t for t in TAGS.items() if t[0] != "khanij"]:
        if not re.search(re.escape(want) + r"(?!\.?\d)", state):
            yield "docs/development/state.md: does not say %s" % want
    if not section((ROOT / "CHANGELOG.md").read_text()).strip():
        yield "CHANGELOG.md: has nothing for %s" % VERSION


def run(name, block):
    """What is wrong with a block, or None. What each shown number's line prints is between two control characters."""
    needs = next(bundles for pattern, bundles in BRIDGES if re.search(pattern, block))
    source = WORK / (name + ".cyr")
    marked = SHOWN.sub(r'print("\\x02", 1); \1 print("\\x03", 1);', block)
    body = "".join("    " + l + "\n" for l in marked.splitlines())
    source.write_text("".join('include "%s"\n' % n for n in needs) + "\nfn main() {\n    alloc_init();\n" + body + "    return 0;\n}\n\nvar r = main();\nsys_exit_group(r);\n")
    built = subprocess.run(["cyrius", "build", str(source), str(WORK / name)], cwd=ROOT, capture_output=True, text=True)
    said = built.stdout + built.stderr
    if built.returncode or re.search(r"(?m)^warning:(?!.*large static data)", said):
        return "does not build:\n" + "\n".join(re.findall(r"(?m)^.*(?:error|warning).*$", said)[:4])
    ran = subprocess.run([str(WORK / name)], capture_output=True, text=True)
    if ran.returncode:
        return "returns %d" % ran.returncode
    shown, printed = [n for _, n in SHOWN.findall(block)], re.findall("(?s)\x02(.*?)\x03", ran.stdout)
    return "prints %s, not %s" % (", ".join(printed), ", ".join(shown)) if printed != shown else None


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    files = sorted([*ROOT.glob("*.md"), *(ROOT / "docs").rglob("*.md")])
    source = re.sub(r"(?m)#.*$", "", "\n".join(p.read_text() for p in (ROOT / "src").glob("*.cyr")))
    # And a build's define, a variable of the environment and a type of the Rust crate.
    has = names(source) | {"KHANIJ_LOGGING", "KHANIJ_LOG", "KhanijError"}
    wrong, blocks = list(current()), 0
    # The sources compile, so a name in them that `has` lacks is one that `names` does not read.
    wrong += ["src/: `names` does not read %s" % n for n in sorted(set(NAME.findall(source)) - has)]
    for path in files:
        text = path.read_text()
        where = path.relative_to(ROOT)
        wrong += ["%s: %s" % (where, w) for w in links(path, text)]
        known = has
        if path.name == "CHANGELOG.md":
            text = section(text)
            known = has | removed(text)
        gone = sorted(set(NAME.findall(text)) - known)
        wrong += ["%s: the library has no %s" % (where, n) for n in gone if not n.endswith("_")]
        wrong += ["%s: %s" % (where, w) for w in manifests(text)]
        for block in re.findall(r"(?ms)^```cyrius\n(.*?)^```$", text):
            blocks += 1
            e = run("%s-%d" % (path.stem, blocks), block)
            wrong += ["%s: block %d %s" % (where, blocks, e)] if e else []
    print("\n".join(wrong))
    print("documents: %d files, %d blocks of code, %d wrong" % (len(files), blocks, len(wrong)))
    return 1 if wrong or not blocks else 0


if __name__ == "__main__":
    sys.exit(main())
