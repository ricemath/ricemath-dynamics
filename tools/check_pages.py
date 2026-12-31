"""Check the user pages of the repository. Standard library only. `--self-test` tests it."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-dynamics/blob/main/"
PREP = "<!-- package: in preparation -->"
_LANGS = [
    ("Rust", B + "README.md"),
    ("Go", B + "go/README.md"),
    ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"),
    ("C", B + "docs/c-api.md"),
    ("R", B + "r/README.md"),
    ("Perl", B + "docs/perl.md"),
    ("Java", B + "java/README.md"),
    ("Ada", B + "docs/ada.md"),
    ("Kotlin", B + "kotlin/README.md"),
    ("Fortran", B + "fortran/README.md"),
    ("MATLAB and Octave", B + "docs/matlab.md"),
    ("C# and .NET", B + "csharp/README.md"),
    ("Excel", B + "docs/excel.md"),
    ("PHP", B + "php/README.md"),
    ("Swift", B + "swift/README.md"),
    ("Visual Basic", B + "vb/README.md"),
    ("COBOL", B + "cobol/README.md"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + B
    + "LICENSE-MIT) "
    "or the [Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = [
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "go/README.md",
    "r/README.md",
    "cobol/README.md",
    "fortran/README.md",
    "java/README.md",
    "csharp/README.md",
    "kotlin/README.md",
    "php/README.md",
    "swift/README.md",
    "vb/README.md",
    "docs/guide/numbers-with-an-uncertainty.md",
]
STRICT = {"cobol/README.md"}  # pages that need every function of functions.md
PLAIN, NAMES = "**In plain words:**", ("one_fn", "two_fn")
NO_RELEASE = ("functions.md", "under-construction.md")


def norm(name: str) -> str:
    """Compare names without case, underscores or the C export prefix."""
    return name.removeprefix("rm_dynamics_").replace("_", "").lower()


def same(a: str, b: str) -> bool:
    """Two normal names match, with an optional New prefix (Go) on the first."""
    return a == b or (a.startswith("new") and a[3:] == b)


def ws(text: str) -> str:
    """Collapse white space."""
    return " ".join(text.split())


def public_functions(root: Path) -> list[str]:
    """Return the lower-case names that the crate root re-exports."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: list[str] = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", text, re.MULTILINE):
        names += [n.strip() for n in m.group(1).strip("{}").split(",") if n.strip()]
    # Generated forms inherit their plain function's section; language tasks add their ports.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    return [n for n in names if n[0].islower() and n not in generated]


def sections(text: str) -> dict[str, str]:
    """Map a header text to the text under it, up to the next header."""
    out: dict[str, str] = {}
    head, buf = None, []
    for line in text.splitlines():
        m = re.match(r"#{2,6} (.*)", line)
        if m:
            if head is not None:
                out[head] = "\n".join(buf)
            head, buf = m.group(1).strip(), []
        elif head is not None:
            buf.append(line)
    if head is not None:
        out[head] = "\n".join(buf)
    return out


def plain_words(section: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    m = re.search(
        re.escape(PLAIN) + r"\s*(.*?)(?:\n\s*\n|\n\*\*|\Z)", section, re.DOTALL
    )
    return ws(m.group(1)) if m else None


def listed_functions(root: Path) -> list[str]:
    """Return the function names that have a header in functions.md."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    return re.findall(r"^### `?([a-z][a-z0-9_]*)`?\s*$", text, re.MULTILINE)


def check_functions_md(
    root: Path, funcs: list[str]
) -> tuple[dict[str, str], list[str]]:
    """Check functions.md; return the plain words of each function and the faults."""
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return {}, ["docs/pages/functions.md: missing"]
    secs = sections(path.read_text(encoding="utf-8"))
    plain: dict[str, str] = {}
    errors: list[str] = []
    for f in funcs:
        sec = next((s for h, s in secs.items() if h.strip("`") == f), None)
        if sec is None:
            errors.append(f"docs/pages/functions.md: no ### header for {f}")
        elif plain_words(sec) is None:
            errors.append(
                f"docs/pages/functions.md: {f} has no In plain words paragraph"
            )
        else:
            plain[f] = plain_words(sec) or ""
    return plain, errors


def check_frame(rel: str, text: str) -> tuple[str, list[str]]:
    """Check the Languages line, footer, release notes and banned text."""
    name, errors = Path(rel).name, []
    languages = LANGUAGES
    if languages not in text:
        errors.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{rel}: the footer text is missing or changed")
    if name not in NO_RELEASE and not re.search(
        r"^## Release notes\s*$", text, re.MULTILINE
    ):
        errors.append(f"{rel}: no ## Release notes section")
    body = re.split(r"^## Technical notes\s*$", text, flags=re.MULTILINE)[0]
    errors += [
        f"{rel}: banned text {w!r} outside ## Technical notes"
        for w in BANNED
        if w.lower() in body.lower()
    ]
    return body, errors


def check_page(
    root: Path, rel: str, funcs: list[str], plain: dict[str, str]
) -> list[str]:
    """Check one page that has the user-page line."""
    text = (root / rel).read_text(encoding="utf-8")
    if MARKER not in text:
        return []
    body, errors = check_frame(rel, text)
    if Path(rel).name == "under-construction.md" or PREP in text:
        return errors
    if rel.startswith("docs/guide/"):
        return errors
    secs = sections(body)
    skip = {
        norm(n)
        for line in re.findall(r"^Not in this language:(.*)$", body, re.MULTILINE)
        for n in re.split(r"[,\s]+", line.replace("`", "").strip().rstrip("."))
        if n
    }
    for f in funcs:
        hit = [
            s
            for h, s in secs.items()
            if same(norm(re.sub(r"\(.*", "", h).strip("` ")), norm(f))
        ]
        if not hit:
            if not any(same(s, norm(f)) for s in skip):
                errors.append(
                    f"{rel}: function {f} has no section and no 'Not in this language'"
                )
        elif f in plain and plain[f] not in ws(" ".join(hit)):
            errors.append(
                f"{rel}: the In plain words text of {f} differs from functions.md"
            )
    return errors


def run(root: Path, strict: frozenset[str] | set[str] = STRICT) -> list[str]:
    """Run all checks on the repository at root; return the faults."""
    funcs = public_functions(root)
    all_funcs = (
        funcs + [f for f in listed_functions(root) if f not in funcs]
        if (root / "docs/pages/functions.md").is_file()
        else funcs
    )
    plain, errors = check_functions_md(root, all_funcs)
    rels = PAGES + sorted(
        str(p.relative_to(root))
        for pat in ("docs/*.md", "docs/pages/*.md")
        for p in root.glob(pat)
    )
    for rel in dict.fromkeys(rels):
        if (root / rel).is_file():
            errors += check_page(
                root, rel, all_funcs if rel in strict else funcs, plain
            )
    return errors


def strict_self_test() -> int:
    """Check that a strict page needs every function of functions.md."""
    names = (*NAMES, "three_fn")
    fmd = "# x\n" + "".join(f"## G\n### {f}\n{PLAIN} Says {f}.\n\n" for f in names)
    page = "# P\n## Release notes\n- ok\n" + "".join(
        f"### {f}\n{PLAIN} Says {f}.\n\n" for f in NAMES
    )
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    cases = {
        "strict missing": (page + tail, "three_fn"),
        "strict listed": (page + "Not in this language: `three_fn`.\n" + tail, None),
        "strict section": (
            page + f"### three_fn\n{PLAIN} Says three_fn.\n" + tail,
            None,
        ),
    }
    bad = 0
    for label, (body, want) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs/pages").mkdir(parents=True)
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text("pub use a::{one_fn, two_fn};\n")
            (root / "docs/pages/functions.md").write_text(
                fmd + f"\n{LANGUAGES}\n\n{FOOTER}\n{MARKER}\n"
            )
            (root / "README.md").write_text(body)
            errs = run(root, {"README.md"})
            if not ((not errs) if want is None else any(want in e for e in errs)):
                bad += 1
                print(f"self-test FAILED: {label}: {errs}")
    return bad


def prep_self_test() -> int:
    """Check that a language page needs function text unless it says it is in preparation."""
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    base = (
        "# Kotlin\n\nThe Kotlin package is in preparation.\n\n"
        "## Release notes\nNo release yet.\n"
    )
    cases = {
        "prep page": (PREP + "\n" + base + tail, False),
        "full check": (base + tail, True),
    }
    bad = 0
    for label, (body, fault) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "kotlin").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            (root / "docs/pages/functions.md").write_text(
                f"# x\n## G\n### one_fn\n{PLAIN} Says.\n\n### two_fn\n{PLAIN} Says.\n\n"
                f"{LANGUAGES}\n\n{FOOTER}\n{MARKER}\n"
            )
            (root / "src/lib.rs").write_text("pub use a::{one_fn, two_fn};\n")
            (root / "kotlin/README.md").write_text(body)
            if bool(run(root)) != fault:
                bad += 1
                print(f"self-test FAILED: {label}")
    return bad


def self_test() -> int:
    """Run the cases of the checker on temporary trees; return 1 on a fault."""
    funcs_md = "# x\n" + "".join(f"## G\n### {f}\n{PLAIN} Says {f}.\n\n" for f in NAMES)
    page = (
        f"# P\n## Release notes\n- ok\n### OneFn\n{PLAIN} Says one_fn.\n\n"
        f"### two_fn\n{PLAIN} Says two_fn.\n\n"
    )
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    other = page.replace("### two_fn", "### other")
    cases = {
        "good": (funcs_md, page + tail, None),
        "C export names": (
            funcs_md,
            page.replace("OneFn", "rm_dynamics_one_fn").replace(
                "### two_fn", "### rm_dynamics_two_fn"
            )
            + tail,
            None,
        ),
        "missing function section": (funcs_md, other + tail, "two_fn"),
        "not in this language": (
            funcs_md,
            other + "Not in this language: TwoFn\n" + tail,
            None,
        ),
        "changed plain words": (
            funcs_md,
            (page + tail).replace("Says two_fn.", "X."),
            "differs",
        ),
        "missing footer": (funcs_md, page + f"\n{LANGUAGES}\n{MARKER}\n", "footer"),
        "banned text": (funcs_md, page + "The fixture here.\n" + tail, "banned"),
        "banned in notes": (
            funcs_md,
            page + tail + "## Technical notes\nfixture.\n",
            None,
        ),
        "no plain words": (
            funcs_md.replace(PLAIN + " Says two_fn.", "t"),
            page + tail,
            "two_fn",
        ),
    }
    bad = 0
    for label, (fmd, body, want) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "docs/pages").mkdir(parents=True)
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text(
                "pub use a::{one_fn, two_fn};\npub use b::Thing;\n"
            )
            fpage = fmd + f"\n{LANGUAGES}\n\n{FOOTER}\n{MARKER}\n"
            (root / "docs/pages/functions.md").write_text(fpage)
            (root / "README.md").write_text(body)
            errs = run(root)
            ok = (not errs) if want is None else any(want in e for e in errs)
            if not ok:
                bad += 1
                print(f"self-test FAILED: {label}: {errs}")
    bad += strict_self_test()
    bad += prep_self_test()
    print("self-test failed" if bad else "self-test ok")
    return 1 if bad else 0


def main() -> int:
    """Run the self-test or the checks on this repository."""
    if "--self-test" in sys.argv:
        return self_test()
    errors = run(Path(__file__).resolve().parent.parent)
    print("\n".join(f"check_pages: {e}" for e in errors))
    print("check_pages: ok" if not errors else f"check_pages: {len(errors)} fault(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
