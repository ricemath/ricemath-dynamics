"""Source register of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail, with the name and what to write, on a fault
python3 -I tools/bibliography.py --write   write the generated files
python3 -I tools/bibliography.py --list    print the public function names of src/

--root DIR runs on another tree (the tests use a small sample). The form is in
docs/bibliography/README.md.
"""

import re
import sys
import tomllib
from pathlib import Path
from typing import Any

Table = dict[str, Any]

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL_RE = re.compile(r"^impl(?:<[^{]*?>)?\s+([A-Z]\w*)(?:<[^{]*?>)?\s*\{")
BIB_FIELDS = (
    "title",
    "year",
    "container",
    "volume",
    "issue",
    "pages",
    "publisher",
    "edition",
    "doi",
    "url",
)
MADE = ("docs/bibliography/works.bib", "docs/pages/bibliography.md")


def read_toml(path: Path) -> Table:
    """Read a TOML file, or return an empty table when it is missing."""
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def load(root: Path) -> tuple[Table, Table, dict[str, str], set[str]]:
    """Read the register; return works, functions, gaps (name -> reason), first gaps."""
    bib = root / "docs/bibliography"
    works = read_toml(bib / "works.toml")
    funcs = read_toml(bib / "functions.toml")
    gaps = {}
    gp = root / "docs/missing-citations.txt"
    if gp.exists():
        for line in gp.read_text(encoding="utf-8").splitlines():
            if line.strip() and not line.startswith("#"):
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    fg = bib / "first-gaps.txt"
    first = set(fg.read_text(encoding="utf-8").split()) if fg.exists() else set()
    return works, funcs, gaps, first


def scan(root: Path) -> dict[str, tuple[Path, int, str]]:
    """Public functions of src/*.rs: name -> (file, line index, module)."""
    found = {}
    for path in sorted((root / "src").glob("*.rs")):
        impl = None
        for i, line in enumerate(path.read_text(encoding="utf-8").split("\n")):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith("}"):
                impl = None
            m = IMPL_RE.match(line)
            if m and " for " not in line:
                impl = m.group(1)
            m = FN_RE.match(line)
            if m and (m.group(1) == "" or (impl and m.group(1) == "    ")):
                name = f"{impl}::{m.group(2)}" if m.group(1) else m.group(2)
                found[name] = (path, i, path.stem)
    return found


def entry_of(funcs: Table, name: str) -> Table | None:
    """Return the entry of a function, or of its `Type::*` table."""
    if name in funcs:
        return funcs[name]
    if "::" in name:
        return funcs.get(name.partition("::")[0] + "::*")
    return None


def need_entry(funcs: Table, name: str) -> Table:
    """Return the entry of a function that is known to have one."""
    e = entry_of(funcs, name)
    if e is None:
        raise KeyError(name)
    return e


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^a-z0-9 _-]", "", heading.lower()).replace(" ", "-")


def section(root: Path, method: str) -> str | None:
    """Return the text of the method section, or None."""
    path, _, anchor = method.partition("#")
    if not path.startswith("docs/methods/") or not (root / path).exists():
        return None
    parts = re.split(r"^## (.*)$", (root / path).read_text(encoding="utf-8"), flags=re.MULTILINE)
    for head, body in zip(parts[1::2], parts[2::2], strict=False):
        if slug(head) == anchor:
            return body
    return None


def complete(root: Path, funcs: Table, name: str, seen: tuple[str, ...] = ()) -> bool:
    """Return True when the function is complete by the rule of the README."""
    e = entry_of(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(root, funcs, e.get("of", ""), (*seen, name))
    body = section(root, e.get("method", ""))
    if kind in ("definition", "derived"):
        word = "Definition:" if kind == "definition" else "Derivation:"
        return body is not None and word in body
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") not in ("", "missing")
        for r in e.get("refs", [])
    )


def work_read(funcs: Table) -> dict[str, int]:
    """Best read state of each work over all refs of the register."""
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            w = r.get("work")
            best[w] = max(best.get(w, 0), READS.get(r.get("read"), 0))
    return best


def spec_faults(root: Path, works: Table, funcs: Table) -> list[str]:
    """Return the faults of the `work:` and `read:` lines of the specs."""
    out = []
    best = work_read(funcs)
    for spec in sorted((root / "spec").glob("*.yaml")) if (root / "spec").exists() else []:
        key = None
        for line in spec.read_text(encoding="utf-8").splitlines():
            m = re.match(r"\s+work:\s*(\S+)", line)
            if m:
                key = m.group(1).strip("\"'")
                if key not in works:
                    out.append(f"{spec.name}: citation names work {key!r}, not in works.toml")
            m = re.match(r"\s+read:\s*(\w+)", line)
            if m and key:
                if READS.get(m.group(1), 0) > best.get(key, 0):
                    out.append(
                        f"{spec.name}: read {m.group(1)} for work {key!r} is more than "
                        "the register "
                        f"says; write read: none or fix functions.toml"
                    )
                key = None
    return out


def coverage_faults(
    root: Path,
    found: dict[str, tuple[Path, int, str]],
    funcs: Table,
    gaps: dict[str, str],
    first: set[str],
) -> list[str]:
    """Return the faults of the entries, the gap list and first-gaps.txt."""
    out = []
    reg = "docs/bibliography/functions.toml"
    for name in sorted(found):
        e = entry_of(funcs, name)
        done = complete(root, funcs, name)
        if e is None and name not in gaps:
            out.append(
                f'{name}: no entry. Write ["{name}"] in {reg}, '
                "or a line in docs/missing-citations.txt"
            )
        elif e is not None and done and name in gaps:
            out.append(f"{name}: complete but in docs/missing-citations.txt. Delete that line")
        elif e is not None and not done and name not in gaps:
            out.append(
                f"{name}: not complete. Add `{name}<TAB>reason` to docs/missing-citations.txt "
                "or finish its refs and method section"
            )
    for name in sorted(gaps):
        if name not in found:
            out.append(f"{name}: gap name does not exist in src/. Delete the line")
        if name not in first:
            out.append(f"{name}: gap name is not in first-gaps.txt. Write the entry instead")
    return out


def ref_faults(name: str, refs: list[Table], works: Table) -> list[str]:
    """Return the faults of the refs of one entry."""
    out = []
    for r in refs:
        w = r.get("work")
        read = r.get("read")
        if w not in works:
            out.append(f"{name}: ref names work {w!r}, which is not in works.toml")
        if read not in READS:
            out.append(f"{name}: read {read!r} must be direct, via or none")
        if r.get("role") not in ROLES:
            out.append(f"{name}: role {r.get('role')!r} must be one of {sorted(ROLES)}")
        if read == "via" and r.get("via") not in works:
            out.append(f"{name}: read via needs `via` = the key of the work that was read")
        if read in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
            out.append(f"{name}: a direct or via ref to {w!r} needs a locator")
    return out


def entry_faults(
    root: Path,
    found: dict[str, tuple[Path, int, str]],
    works: Table,
    funcs: Table,
) -> list[str]:
    """Return the faults of each entry of functions.toml."""
    out = []
    types = {n.partition("::")[0] for n in found if "::" in n}
    for name, e in sorted(funcs.items()):
        if name.endswith("::*"):
            if name[:-3] not in types:
                out.append(f"{name}: no type of this name in src/")
        elif name not in found:
            out.append(f"{name}: entry for a name that does not exist in src/")
        kind = e.get("kind")
        if kind not in KINDS:
            out.append(f"{name}: kind {kind!r} is not one of {sorted(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in funcs:
                out.append(f"{name}: same-as needs `of` = the key of the plain function")
            if e.get("refs"):
                out.append(f"{name}: a same-as entry has no refs")
        elif section(root, e.get("method", "")) is None:
            want = e.get("method") or "docs/methods/<module>.md#<heading>"
            out.append(f"{name}: method heading missing. Write the section {want}")
        out += ref_faults(name, e.get("refs", []), works)
    return out


def faults(root: Path) -> list[str]:
    """Return every fault of the register as one line each."""
    works, funcs, gaps, first = load(root)
    found = scan(root)
    out = coverage_faults(root, found, funcs, gaps, first)
    out += entry_faults(root, found, works, funcs)
    for key, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            out.append(
                f"works.toml [{key}]: kind {w.get('kind')!r} is not one of {sorted(WORK_KINDS)}"
            )
    out += spec_faults(root, works, funcs)
    for rel, text in sorted(generate(root).items()):
        p = root / rel
        if rel in MADE:
            continue
        if not p.exists() or p.read_text(encoding="utf-8") != text:
            out.append(
                f"{rel}: differs from the generated text. "
                "Run: python3 -I tools/bibliography.py --write"
            )
    return out


def short(w: Table) -> str:
    """Return the short author text of a work."""
    names = w.get("authors", [])
    first_name = names[0].split(",")[0] if names else "?"
    if len(names) > 2:
        return first_name + " et al."
    if len(names) == 2:
        return first_name + " and " + names[1].split(",")[0]
    return first_name


def cite(w: Table) -> str:
    """Return one line of text for a work."""
    s = f"{short(w)} ({w.get('year', 'n.d.')}), {w.get('title', '')}"
    if w.get("container"):
        s += f", {w['container']}"
        if w.get("volume"):
            s += f" {w['volume']}" + (f"({w['issue']})" if w.get("issue") else "")
        if w.get("pages"):
            s += f", {w['pages']}"
    if w.get("publisher"):
        s += f", {w['publisher']}"
    if w.get("doi"):
        s += f", doi:{w['doi']}"
    return s


def read_words(r: Table, works: Table) -> str:
    """Return the read state of a ref in plain words."""
    if r["read"] == "direct":
        return "read directly"
    if r["read"] == "via":
        v = works.get(str(r.get("via")), {})
        return f"read via {short(v)} ({v.get('year', 'n.d.')})"
    return "not read"


def source_lines(name: str, works: Table, funcs: Table, gaps: dict[str, str]) -> list[str]:
    """Return the lines of the References part of one function."""
    e = need_entry(funcs, name)
    if e["kind"] == "same-as":
        return [f"Same as `{e['of']}`; its sources and method apply."]
    lines = [f"Method: `{e['method']}`"]
    for r in e.get("refs", []):
        w = works.get(r["work"], {})
        loc = r.get("locator", "missing")
        lines.append(f"{cite(w)}; {r.get('role')}; locator: {loc}; {read_words(r, works)}.")
    if name in gaps:
        lines.append(f"Status: not complete ({gaps[name]}).")
    elif e["kind"] in ("definition", "derived"):
        lines.append(f"Status: complete ({e['kind']}; see the method section).")
    else:
        lines.append("Status: complete.")
    return lines


def bib_text(works: Table) -> str:
    """Return works.bib."""
    out = []
    for key in sorted(works):
        w = works[key]
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(w["kind"], "misc")
        out.extend((f"@{typ}{{{key},", "  author = {" + " and ".join(w.get("authors", [])) + "},"))
        for f in BIB_FIELDS:
            if w.get(f):
                tag = "journal" if f == "container" else ("number" if f == "issue" else f)
                out.append(f"  {tag} = {{{w[f]}}},")
        out.append("}\n")
    return "\n".join(out)


def pages_text(works: Table, funcs: Table, gaps: dict[str, str]) -> str:
    """Return docs/pages/bibliography.md."""
    out = [
        "# Bibliography",
        "",
        "Each work of the register, the functions that use it and what was read. Written by",
        "`tools/bibliography.py --write`; do not edit.",
        "",
    ]
    for key in sorted(works):
        w = works[key]
        out += [f"## {key}", "", cite(w) + ".", ""]
        checked = w.get("checked", "no")
        out.extend((f"Publication data checked: {checked}.", ""))
        for name in sorted(funcs):
            for r in funcs[name].get("refs", []):
                if r["work"] == key:
                    loc = r.get("locator", "missing")
                    out.append(
                        f"- `{name}`: {r.get('role')}, locator {loc}, {read_words(r, works)}."
                    )
        out.append("")
    out += ["## Functions that are not complete", ""]
    out += [f"- `{n}`: {gaps[n]}" for n in sorted(gaps)] or ["(none)"]
    return "\n".join(out) + "\n"


def doc_edits(
    root: Path,
    found: dict[str, tuple[Path, int, str]],
    works: Table,
    funcs: Table,
    gaps: dict[str, str],
) -> dict[str, str]:
    """Rewrite the `# References` part of the rustdoc of each function that has an entry."""
    texts = {}
    for name, (path, idx, _) in sorted(found.items(), key=lambda kv: -kv[1][1]):
        if entry_of(funcs, name) is None:
            continue
        lines = texts.setdefault(path, path.read_text(encoding="utf-8").split("\n"))
        ind = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
        top = idx
        while top > 0 and lines[top - 1].strip().startswith("#["):
            top -= 1
        doc = top
        while doc > 0 and lines[doc - 1].strip().startswith("///"):
            doc -= 1
        for j in range(doc, top):
            if lines[j].strip() == "/// # References":
                end = j + 1
                while end < top and (
                    lines[end].strip() == "///"
                    or lines[end].strip().startswith("/// - ")
                ):
                    end += 1
                if end < top and lines[end - 1].strip() == "///":
                    end -= 1
                # Only the generated reference list belongs to this tool.
                # Keep authored paragraphs and sections that follow it.
                del lines[j:end]
                top = j
                while top > doc and lines[top - 1].strip() == "///":
                    top -= 1
                    del lines[top]
                break
        block = [f"{ind}/// # References", f"{ind}///"]
        block += [f"{ind}/// - {t}" for t in source_lines(name, works, funcs, gaps)]
        if top > doc:
            block.insert(0, f"{ind}///")
        lines[top:top] = block
    return {str(p.relative_to(root)): "\n".join(v) for p, v in texts.items()}


def sources_page(text: str, works: Table, funcs: Table, gaps: dict[str, str]) -> str:
    """Write the Sources line of each function section of functions.md."""
    lines = text.split("\n")
    heads = [i for i, ln in enumerate(lines) if ln.startswith("#")]
    for k in range(len(heads) - 1, -1, -1):
        i = heads[k]
        m = re.match(r"### `?([\w:]+)`?\s*$", lines[i])
        if not m or entry_of(funcs, m.group(1)) is None:
            continue
        end = heads[k + 1] if k + 1 < len(heads) else len(lines)
        body = [ln for ln in lines[i:end] if not ln.startswith("**Sources:**")]
        while body and body[-1].strip() == "":
            body.pop()
        e = need_entry(funcs, m.group(1))
        names = sorted({works[r["work"]].get("title", r["work"]) for r in e.get("refs", [])})
        state = "gap" if m.group(1) in gaps else "complete"
        sentence = ", ".join(names) if names else "defined or derived in its method section"
        method = e.get("method", "the method section of " + e.get("of", ""))
        body += [
            "",
            (
                f"**Sources:** {sentence} ({state}). Method: {method}. "
                "[Bibliography](bibliography.md)."
            ),
            "",
        ]
        lines[i:end] = body
    return "\n".join(lines)


def generate(root: Path) -> dict[str, str]:
    """Return the generated text of each written file: relative path -> text."""
    works, funcs, gaps, _ = load(root)
    found = scan(root)
    out = {}
    if works:
        out["docs/bibliography/works.bib"] = bib_text(works)
        out["docs/pages/bibliography.md"] = pages_text(works, funcs, gaps)
    out.update(doc_edits(root, found, works, funcs, gaps))
    fp = root / "docs/pages/functions.md"
    if fp.exists():
        page = fp.read_text(encoding="utf-8")
        out["docs/pages/functions.md"] = sources_page(page, works, funcs, gaps)
    return out


def write_files(root: Path, files: dict[str, str]) -> None:
    """Write each file whose text is not up to date."""
    for rel, text in files.items():
        p = root / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        if not p.exists() or p.read_text(encoding="utf-8") != text:
            p.write_text(text, encoding="utf-8")


def write_made(root: Path) -> None:
    """Write the files that are not in git: a check does not compare them."""
    write_files(root, {k: v for k, v in generate(root).items() if k in MADE})


def main(argv: list[str]) -> int:
    """Run the tool; return the exit code."""
    root = Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--list" in argv:
        print("\n".join(sorted(scan(root))))
        return 0
    if "--write" in argv:
        write_files(root, generate(root))
        return 0
    if "--check" in argv:
        write_made(root)
        bad = faults(root)
        for line in bad:
            print(f"bibliography: {line}", file=sys.stderr)
        if not bad:
            print("bibliography: ok")
        return 1 if bad else 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
