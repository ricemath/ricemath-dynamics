"""Check that an exact number in the files of tools/exact_scope.txt is not rounded decimal text.

Rule: a fraction is two integers and one division (`1.0 / 3.0`), never `0.3333333333333333`.
A decimal literal passes when its value is an integer or has a power of two as denominator, or
when a mark covers it. Marks (a `//` comment that starts with the mark, with text after the colon):
  // cited: <source>                  a measured, fitted or chosen number, as the source prints it
  // cited-begin: <source> ... // cited-end     the same for the lines between
  // exact-ok: <reason>               a tolerance or limit of an algorithm, never a formula number
  // exact-ok-begin: <reason> ... // exact-ok-end   a table of constants of rule e; the reason
      gives the formula or the generator
The code is read up to a line that is `#[cfg(test)]`. Comments, strings and characters are not read.

Usage (standard library only, paths relative to the top folder):
  python3 -I tools/check_exact_numbers.py
  python3 -I tools/check_exact_numbers.py --self-test
"""
import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
RAW_START = re.compile(r"b?r(#*)\"")
DIGITS = re.compile(r"[0-9_]+")
EXPONENT = re.compile(r"[eE][+-]?[0-9][0-9_]*")
SUFFIX = re.compile(r"(?:[iu](?:8|16|32|64|128|size)|f32|f64)")
MARKS = ("cited-begin", "cited-end", "cited", "exact-ok-begin", "exact-ok-end", "exact-ok")
NEED_TEXT = ("cited-begin", "cited", "exact-ok-begin", "exact-ok")


class Scanner:
    """Split Rust text into code (strings and comments blanked) and line comment, per line."""

    def __init__(self, text: str) -> None:
        """Keep the text and start with one empty line."""
        self.text = text
        self.code: list[list[str]] = [[]]
        self.comment: list[list[str]] = [[]]
        self.i = 0

    def put(self, ch: str, *, as_comment: bool = False) -> None:
        """Add one character to the current line, or start a new line."""
        if ch == "\n":
            self.code.append([])
            self.comment.append([])
        elif as_comment:
            self.comment[-1].append(ch)
            self.code[-1].append(" ")
        else:
            self.code[-1].append(ch)

    def blank(self, end: int) -> None:
        """Replace the text up to `end` by spaces, and keep the line breaks."""
        while self.i < end:
            self.put(" " if self.text[self.i] != "\n" else "\n")
            self.i += 1

    def line_comment(self) -> None:
        """Read a `//` comment up to the end of the line."""
        end = self.text.find("\n", self.i)
        end = len(self.text) if end < 0 else end
        while self.i < end:
            self.put(self.text[self.i], as_comment=True)
            self.i += 1

    def block_comment(self) -> None:
        """Skip a block comment; block comments can be nested."""
        depth, j = 0, self.i
        while j < len(self.text):
            pair = self.text[j:j + 2]
            if pair == "/*":
                depth, j = depth + 1, j + 2
            elif pair == "*/":
                depth, j = depth - 1, j + 2
                if depth == 0:
                    break
            else:
                j += 1
        self.blank(j)

    def string(self) -> None:
        """Skip a string with escapes."""
        j = self.i + 1
        while j < len(self.text) and self.text[j] != '"':
            j += 2 if self.text[j] == "\\" else 1
        self.blank(min(j + 1, len(self.text)))

    def raw_string(self, match: re.Match[str]) -> None:
        """Skip a raw string."""
        close = '"' + match.group(1)
        end = self.text.find(close, self.i + match.end())
        self.blank(len(self.text) if end < 0 else end + len(close))

    def quote(self) -> None:
        """Skip a character literal; a lifetime stays as code."""
        t, i = self.text, self.i
        if t[i + 1:i + 2] == "\\":
            end = t.find("'", i + 2)
            self.blank(len(t) if end < 0 else end + 1)
        elif t[i + 2:i + 3] == "'":
            self.blank(i + 3)
        else:
            self.put("'")
            self.i += 1

    def step(self) -> None:
        """Read one item at the position."""
        t, i = self.text, self.i
        prev = t[i - 1] if i else " "
        raw = None if prev.isalnum() or prev == "_" else RAW_START.match(t, i)
        if t.startswith("//", i):
            self.line_comment()
        elif t.startswith("/*", i):
            self.block_comment()
        elif t[i] == '"':
            self.string()
        elif raw:
            self.raw_string(raw)
        elif t[i] == "'":
            self.quote()
        else:
            self.put(t[i])
            self.i += 1

    def run(self) -> list[tuple[str, str]]:
        """Return (code, comment) for each line."""
        while self.i < len(self.text):
            self.step()
        return [("".join(c), "".join(m)) for c, m in zip(self.code, self.comment, strict=True)]


def literal_at(code: str, i: int) -> tuple[int, str | None]:
    """Read the number at `i`; return its end and the decimal literal text or None."""
    j = i
    if code[i] == "0" and code[i + 1:i + 2] in {"x", "o", "b"}:
        while j < len(code) and (code[j].isalnum() or code[j] == "_"):
            j += 1
        return j, None
    head = DIGITS.match(code, i)
    j = head.end() if head else i
    decimal = False
    if code[j:j + 1] == "." and code[j + 1:j + 2] != "." and not (
            code[j + 1:j + 2].isalpha() or code[j + 1:j + 2] == "_"):
        frac = DIGITS.match(code, j + 1)
        decimal, j = True, frac.end() if frac else j + 1
    exp = EXPONENT.match(code, j)
    if exp:
        decimal, j = True, exp.end()
    suf = SUFFIX.match(code, j)
    if suf:
        decimal = decimal or suf.group().startswith("f")
        j = suf.end()
    return j, code[i:j] if decimal else None


def literals(code: str) -> list[str]:
    """Return the decimal literals of one code line."""
    found, i = [], 0
    while i < len(code):
        ch = code[i]
        before = code[:i].rstrip()
        if ch.isalpha() or ch == "_":
            while i < len(code) and (code[i].isalnum() or code[i] == "_"):
                i += 1
        elif ch.isdigit() and before.endswith(".") and not before.endswith(".."):
            i = DIGITS.match(code, i).end()  # type: ignore[union-attr]
        elif ch.isdigit():
            i, lit = literal_at(code, i)
            if lit:
                found.append(lit)
        else:
            i += 1
    return found


def value_of(lit: str) -> Fraction:
    """Return the exact decimal value of a literal."""
    body = SUFFIX.sub("", lit.replace("_", "")) if not lit.lower().endswith("e") else lit
    if body.endswith("."):
        body += "0"
    return Fraction(body.replace(".e", ".0e").replace(".E", ".0E"))


def is_exact(lit: str) -> bool:
    """Return True when the value is an integer or has a power of two as denominator."""
    den = value_of(lit).denominator
    return den & (den - 1) == 0


def mark_of(comment: str) -> tuple[str, str] | None:
    """Return (mark, text) when the comment starts with a mark."""
    body = comment[2:].lstrip("/").strip() if comment.startswith("//") else ""
    for mark in MARKS:
        if body == mark or body.startswith(mark + ":"):
            return mark, body[len(mark) + 1:].strip()
    return None


def check_text(name: str, text: str) -> list[str]:
    """Return the faults of one file text."""
    lines = text.split("\n")
    for n, line in enumerate(lines):
        if line.strip() == "#[cfg(test)]":
            text = "\n".join(lines[:n])
            break
    faults, cited, okay = [], False, False
    for n, (code, comment) in enumerate(Scanner(text).run(), 1):
        mark = mark_of(comment)
        if mark and mark[0] in NEED_TEXT and not mark[1]:
            faults.append(f"{name}:{n}: mark {mark[0]} has no text")
        kind = mark[0] if mark else ""
        cited = {"cited-begin": True, "cited-end": False}.get(kind, cited)
        okay = {"exact-ok-begin": True, "exact-ok-end": False}.get(kind, okay)
        covered = cited or okay or kind in {"cited", "exact-ok"}
        faults += [f"{name}:{n}: literal {lit} is not exact; use a fraction or mark"
                   for lit in literals(code) if not covered and not is_exact(lit)]
    return faults


def check_scope(root: Path) -> list[str]:
    """Return the faults of all files of the scope."""
    faults = []
    for raw in (root / SCOPE).read_text(encoding="utf-8").splitlines():
        rel = raw.strip()
        if not rel:
            continue
        path = root / rel
        if not path.is_file():
            return [f"{SCOPE}: {rel} is not a file"]
        faults += check_text(rel, path.read_text(encoding="utf-8"))
    return faults


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nlet a = 0.3;\n// exact-ok-end",
    "let a = 7 + 0xFF + 0b1 + 0o7 + 1_000;",
    "let a = pair.0 + pair.1.0; let r = 1..2; let m = 1.max(2); let u = 3u8;",
    'let s = "0.1";',
    "let a = 1; // 0.1",
    "/* a /* 0.1 */ 0.1 */ let a = 1;",
    'let s = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "let a = 1;\n#[cfg(test)]\nlet b = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
]
FAIL_CASES = [
    ("let a = 0.3333333333333333;",
     "t.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"),
    ("let a = 0.1_f64;", ""), ("let a = 0.1f32;", ""), ("let a = 1e-7;", ""),
    ("let a = 2.5e-3;", ""), ("let a = 3.1_41;", ""), ("let a = 1_000.1;", ""),
    ("let a = 1.1e0;", ""),
    ("let a = 0.1; // cited:", ""), ("let a = 0.1; // exact-ok:", ""),
    ("// cited-begin:\nlet a = 1;", ""),
    ("// cited-end\nlet a = 0.1;", ""),
    ("let a = 0.1; // note: cited: x", ""),
]


def self_test() -> list[str]:
    """Check the cases in memory; return the faults of the check itself."""
    bad = [f"pass case fails: {c!r}" for c in PASS_CASES if check_text("t.rs", c)]
    for case, message in FAIL_CASES:
        got = check_text("t.rs", case)
        if not got or (message and got[0] != message):
            bad.append(f"fail case passes or has a wrong message: {case!r} -> {got}")
    return bad


def main(argv: list[str]) -> int:
    """Run the self-test or the check of the scope."""
    test = "--self-test" in argv
    faults = self_test() if test else check_scope(Path.cwd())
    for fault in faults:
        print(fault)
    if faults:
        return 1
    print("check_exact_numbers self-test: ok" if test else "check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
