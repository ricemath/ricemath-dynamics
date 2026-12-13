#!/usr/bin/env python3
"""Check the user pages of the repository. Standard library only. `--self-test` tests the checker."""
import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-dynamics/blob/main/"
UC = B + "docs/pages/under-construction.md#"
_LANGS = [
    ("Rust", B + "README.md"), ("Go", B + "go/README.md"), ("Python", B + "python/README.md"),
    ("JavaScript and TypeScript", B + "wasm/js/README.md"), ("C", B + "docs/c-api.md"),
    ("R (under construction)", UC + "r"), ("Perl", B + "docs/perl.md"),
    ("Java (under construction)", UC + "java"), ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"), ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave (under construction)", UC + "matlab"),
    ("C# and .NET (under construction)", UC + "csharp"), ("Excel (under construction)", UC + "excel"),
    ("PHP (under construction)", UC + "php"), ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in _LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option."
)
MARKER = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PLAIN = "**In plain words:**"
NO_RELEASE = ("functions.md", "under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def same(a, b):
    return a == b or (a.startswith("new") and a[3:] == b)


def ws(text):
    return " ".join(text.split())


def public_functions(root):
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = []
    for m in re.finditer(r"^pub use \w+::(\{[^}]*\}|\w+);", text, re.M):
        names += [n.strip() for n in m.group(1).strip("{}").split(",") if n.strip()]
    return [n for n in names if n[0].islower()]


def sections(text):
    """Map a header text to the text under it, up to the next header."""
    out, head, buf = {}, None, []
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


def plain_words(section):
    m = re.search(re.escape(PLAIN) + r"\s*(.*?)(?:\n\s*\n|\n\*\*|\Z)", section, re.S)
    return ws(m.group(1)) if m else None


def check_functions_md(root, funcs):
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return {}, ["docs/pages/functions.md: missing"]
    secs = sections(path.read_text(encoding="utf-8"))
    plain, errors = {}, []
    for f in funcs:
        sec = next((s for h, s in secs.items() if h.strip("`") == f), None)
        if sec is None:
            errors.append(f"docs/pages/functions.md: no ### header for {f}")
        elif plain_words(sec) is None:
            errors.append(f"docs/pages/functions.md: {f} has no In plain words paragraph")
        else:
            plain[f] = plain_words(sec)
    return plain, errors


def check_page(root, rel, funcs, plain):
    text = (root / rel).read_text(encoding="utf-8")
    if MARKER not in text:
        return []
    name, errors = Path(rel).name, []
    if LANGUAGES not in text:
        errors.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{rel}: the footer text is missing or changed")
    if name not in NO_RELEASE and not re.search(r"^## Release notes\s*$", text, re.M):
        errors.append(f"{rel}: no ## Release notes section")
    body = re.split(r"^## Technical notes\s*$", text, flags=re.M)[0]
    for word in BANNED:
        if word.lower() in body.lower():
            errors.append(f"{rel}: banned text {word!r} outside ## Technical notes")
    if name == "under-construction.md":
        return errors
    secs = sections(body)
    skip = {norm(n) for line in re.findall(r"^Not in this language:(.*)$", body, re.M)
            for n in re.split(r"[,\s]+", line.replace("`", "")) if n}
    for f in funcs:
        hit = [s for h, s in secs.items() if same(norm(re.sub(r"\(.*", "", h).strip("` ")), norm(f))]
        if not hit:
            if not any(same(s, norm(f)) for s in skip):
                errors.append(f"{rel}: function {f} has no section and no 'Not in this language' line")
        elif f in plain and plain[f] not in ws(" ".join(hit)):
            errors.append(f"{rel}: the In plain words text of {f} differs from functions.md")
    return errors


def run(root):
    funcs = public_functions(root)
    plain, errors = check_functions_md(root, funcs)
    rels = PAGES + sorted(str(p.relative_to(root)) for pat in ("docs/*.md", "docs/pages/*.md")
                          for p in root.glob(pat))
    for rel in dict.fromkeys(rels):
        if (root / rel).is_file():
            errors += check_page(root, rel, funcs, plain)
    return errors


def self_test():
    funcs_md = "# x\n" + "".join(f"## G\n### {f}\n{PLAIN} Says {f}.\n\n" for f in ("one_fn", "two_fn"))
    page = f"# P\n## Release notes\n- ok\n### OneFn\n{PLAIN} Says one_fn.\n\n### two_fn\n{PLAIN} Says two_fn.\n\n"
    tail = f"\n{LANGUAGES}\n\n{FOOTER}\n\n{MARKER}\n"
    cases = {
        "good": (funcs_md, page + tail, None),
        "missing function section": (funcs_md, page.replace("### two_fn", "### other"), "two_fn"),
        "not in this language": (funcs_md, page.replace("### two_fn", "### other") + "Not in this language: TwoFn\n", None),
        "changed plain words": (funcs_md, page.replace("Says two_fn.", "Says more."), "differs"),
        "missing footer": (funcs_md, page + f"\n{LANGUAGES}\n{MARKER}\n", "footer"),
        "missing languages": (funcs_md, page + f"\n{FOOTER}\n{MARKER}\n", "Languages"),
        "banned text": (funcs_md, page + "The fixture here.\n", "banned"),
        "banned in technical notes": (funcs_md, page + "## Technical notes\nThe fixture here.\n", None),
        "no release notes": (funcs_md, page.replace("## Release notes", "## Other"), "Release notes"),
        "no plain words": (funcs_md.replace(PLAIN + " Says two_fn.", "text"), page, "two_fn"),
    }
    bad = 0
    for label, (fmd, body, want) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            (root / "src/lib.rs").write_text("pub use a::{one_fn, two_fn};\npub use b::Thing;\n")
            (root / "docs/pages/functions.md").write_text(fmd + "\n" + LANGUAGES + "\n\n" + FOOTER + "\n" + MARKER + "\n")
            (root / "README.md").write_text(body if body.endswith("\n") else body + "\n")
            if label != "good" and want is None and "Technical" not in label and "language" not in label:
                pass
            if label in ("good", "not in this language", "banned in technical notes", "missing footer",
                         "missing languages", "banned text", "changed plain words", "missing function section",
                         "no release notes"):
                (root / "README.md").write_text(body if MARKER in body else body + tail)
            errs = [e for e in run(root) if not e.startswith("docs/pages/functions.md: no ### header")
                    or want == "two_fn"]
            errs = [e for e in errs if "docs/pages/functions.md" not in e or want == "two_fn"]
            ok = (not errs) if want is None else any(want in e for e in errs)
            if not ok:
                bad += 1
                print(f"self-test FAILED: {label}: {errs}")
    print("self-test failed" if bad else "self-test ok")
    return 1 if bad else 0


def main():
    if "--self-test" in sys.argv:
        return self_test()
    errors = run(Path(__file__).resolve().parent.parent)
    for e in errors:
        print(f"check_pages: {e}")
    print("check_pages: ok" if not errors else f"check_pages: {len(errors)} fault(s)")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
