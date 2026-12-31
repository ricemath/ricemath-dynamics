"""Require Usage, Examples, See also and (for Result) Errors on public functions.

Check src/**/*.rs under the repository, or under the optional root argument.
Only unrestricted pub functions (including methods and const functions) count.
Comments and string literals are masked before finding declarations; trait methods
without pub and restricted pub(crate)/pub(super) helpers are outside this check.
"""

from __future__ import annotations

import pathlib
import re
import sys

LITERAL = re.compile(
    r'//[^\n]*|/\*|r(?P<hashes>\#*)"[\s\S]*?"(?P=hashes)'
    r'|"(?:\\[\s\S]|[^"\\])*"|\'(?:\\[^\n]|[^\'\\\n])\''
)
PUBLIC_FN = re.compile(
    r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(?P<name>[A-Za-z_]\w*)\b"
)
RESULT = re.compile(r"\s*->\s*(?:[A-Za-z_]\w*\s*::\s*)*Result\s*<")


def mask_literals(source: str) -> tuple[str, list[tuple[int, str]]]:
    """Blank comments and literals, preserving offsets and line numbers."""
    parts = []
    docs = []
    position = 0
    while match := LITERAL.search(source, position):
        parts.append(source[position:match.start()])
        end = match.end()
        if match.group().startswith("///") and not match.group().startswith("////"):
            docs.append((match.start(), match.group()[3:].strip()))
        if match.group() == "/*":
            depth = 1
            while depth and (delimiter := re.search(r"/\*|\*/", source[end:])):
                depth += 1 if delimiter.group() == "/*" else -1
                end += delimiter.end()
            if depth:
                end = len(source)
        parts.append(re.sub(r"[^\n]", " ", source[match.start():end]))
        position = end
    parts.append(source[position:])
    return "".join(parts), docs


def doc_sections(code: str, docs: list[tuple[int, str]], start: int) -> set[str]:
    """Read line rustdoc after the previous item, skipping attached attributes."""
    prefix = code[:start].rstrip()
    while prefix.endswith("]"):
        depth = 1
        index = len(prefix) - 2
        while index >= 0 and depth:
            depth += (prefix[index] == "]") - (prefix[index] == "[")
            index -= 1
        before = prefix[:index + 1].rstrip()
        if depth or not before.endswith("#"):
            break
        prefix = before[:-1].rstrip()
    sections: set[str] = set()
    fence = ""
    for offset, text in docs:
        if not len(prefix) <= offset < start:
            continue
        if text.startswith(("```", "~~~")):
            marker = text[:3]
            if not fence:
                fence = marker
            elif marker == fence:
                fence = ""
        elif not fence:
            sections.add(text)
    return sections


def returns_result(signature: str) -> bool:
    """Inspect the return after the balanced parameter list, excluding argument types."""
    opening = signature.find("(")
    depth = 0
    for index in range(opening, len(signature)):
        char = signature[index]
        depth += (char == "(") - (char == ")")
        if depth == 0:
            return RESULT.match(signature[index + 1:]) is not None
    return False


def check(root: pathlib.Path) -> list[str]:
    """Return file:line diagnostics for every missing public-function section."""
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated forms inherit the documentation and validation of their plain function.
        if "generated" in path.relative_to(root / "src").parts[:-1]:
            continue
        source = path.read_text(encoding="utf-8")
        code, docs = mask_literals(source)
        for match in PUBLIC_FN.finditer(code):
            end = re.search(r"[;{]", code[match.end():])
            stop = match.end() + end.start() if end else len(code)
            signature = code[match.start():stop]
            required = ["# Usage", "# Examples", "# See also"]
            if returns_result(signature):
                required.append("# Errors")
            sections = doc_sections(code, docs, match.start())
            missing = [heading for heading in required if heading not in sections]
            if missing:
                line = source.count("\n", 0, match.start()) + 1
                faults.append(
                    f"{path.relative_to(root)}:{line}: {match['name']}: "
                    f"missing {', '.join(missing)}"
                )
    return faults


def main() -> int:
    """Check a source tree and return nonzero if any sections are absent."""
    root = (pathlib.Path(sys.argv[1]) if len(sys.argv) > 1
            else pathlib.Path(__file__).resolve().parents[2])
    if not (root / "src").is_dir():
        print(f"{root}: missing src directory")
        return 1
    faults = check(root)
    for fault in faults:
        print(fault)
    if not faults:
        print("public function docs: OK")
    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
