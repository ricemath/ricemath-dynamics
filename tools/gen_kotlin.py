"""Write the Kotlin wrapper files and the function table of the Kotlin page.

Standard library only. Run it with no argument to write the files, or with `--check` to
find a difference without a write.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/dynamics/Dynamics.java"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/dynamics/kotlin/Dynamics.kt"
PAGE = ROOT / "kotlin/README.md"
MISSING = ROOT / "kotlin/not-in-this-package.tsv"
FUNCTIONS = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- begin generated: function table (tools/gen_kotlin.py) -->"
END = "<!-- end generated: function table -->"
PACKAGE = "com.ricemath.dynamics"
ALIASES = {
    "Sdof": "A single degree of freedom system, in double precision.",
    "SdofF32": "A single degree of freedom system, in single precision.",
    "Modes": "Result of `modes`, in double precision.",
    "ModesF32": "Result of `modes`, in single precision.",
    "Measured": "A measured number: a value and its standard deviation.",
    "MeasuredSdof": "A single degree of freedom system with measured parameters.",
    "Uncertain": "A result with its standard deviation, gradient and warnings.",
    "ErrorKind": "The kind of an error of the library.",
    "DynamicsException": "The error that a call throws when the library rejects an input.",
}
SCALARS = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "long": "Long",
    "String": "String",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>",
}
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*?)\*/\s*(?:@\w+\([^)]*\)\s*)?public static (\S+) (\w+)\(([^)]*)\) \{",
    re.DOTALL,
)


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java in SCALARS:
        return SCALARS[java]
    if java.endswith("[]"):
        return "Array<" + kotlin_type(java[:-2]) + ">"
    return java


def parse_params(text: str) -> list[tuple[str, str]]:
    """Split a Java parameter list into pairs of type and name."""
    pairs = []
    for part in text.split(","):
        words = part.split()
        if words:
            pairs.append((words[0], words[1]))
    return pairs


def parse_methods(source: str) -> list[Method]:
    """Read the public static methods of the Java source with their Javadoc."""
    found = []
    for m in METHOD.finditer(source):
        doc = "\n".join(line.strip().lstrip("*").strip() for line in m.group(1).splitlines())
        found.append(Method(m.group(3), m.group(2), parse_params(m.group(4)), doc.strip()))
    return found


def kdoc_text(text: str) -> str:
    """Turn Javadoc markup into KDoc markup."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link ([^}]*)\}", r"[\1]", text)
    return re.sub(r"</?p>", "", text)


def kdoc(text: str, indent: str = "") -> str:
    """Format a KDoc comment."""
    lines = kdoc_text(text).splitlines()
    body = [f"{indent} * {line}".rstrip() for line in lines]
    return "\n".join([f"{indent}/**", *body, f"{indent} */"])


def default_for(name: str, java: str) -> str:
    """Return the default text of a parameter, or an empty text."""
    if name == "corr" and java == "double[][]":
        return " = null"
    return ""


def param_text(java: str, name: str) -> str:
    """Return one Kotlin parameter with its default."""
    default = default_for(name, java)
    nullable = "?" if default else ""
    return f"{name}: {kotlin_type(java)}{nullable}{default}"


def wrapper(method: Method) -> str:
    """Return the Kotlin source of one wrapper function."""
    params = ", ".join(param_text(t, n) for t, n in method.params)
    args = ", ".join(n for _, n in method.params)
    ret = "" if method.ret == "void" else f": {kotlin_type(method.ret)}"
    head = f"public fun {method.name}({params}){ret} ="
    call = f"JavaDynamics.{method.name}({args})"
    return f"{kdoc(method.doc)}\n{head}\n    {call}\n"


def kotlin_source(methods: list[Method]) -> str:
    """Return the whole generated Kotlin file."""
    head = [
        "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.",
        '@file:Suppress("unused")',
        "",
        f"package {PACKAGE}.kotlin",
        "",
        f"import {PACKAGE}.Dynamics as JavaDynamics",
        "",
    ]
    for name, text in ALIASES.items():
        head += [kdoc(text), f"public typealias {name} = {PACKAGE}.{name}", ""]
    return "\n".join(head) + "\n" + "\n".join(wrapper(m) for m in methods)


def snake(name: str) -> str:
    """Return the snake case of a camel case name."""
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).lower()


def plain_snake(header: str) -> str:
    """Return the snake case name of a header of functions.md."""
    return header.replace("::", "_").strip("`")


def camel(name: str) -> str:
    """Return the camel case of a snake case name."""
    head, *rest = name.split("_")
    return head + "".join(p.capitalize() for p in rest)


def doc_sections(text: str) -> dict[str, list[str]]:
    """Map each lower case header of functions.md to its lines."""
    found: dict[str, list[str]] = {}
    current = None
    for line in text.splitlines():
        m = re.match(r"(#{2,3}) (.*)", line)
        if m:
            current = plain_snake(m.group(2)).lower() if m.group(1) == "###" else None
            if current is not None:
                found[current] = []
        elif current is not None:
            found[current].append(line)
    return found


def field(lines: list[str], label: str) -> str:
    """Return the text of a bold label in the lines of a section."""
    key = f"**{label}**"
    for line in lines:
        if line.startswith(key):
            return " ".join(line[len(key):].split())
    return ""


def bullets(lines: list[str]) -> list[str]:
    """Return the bullets of the Inputs list."""
    out = []
    active = False
    for line in lines:
        if line.startswith("**Inputs:**"):
            active = True
        elif active and line.startswith("- "):
            out.append(line[2:].strip())
        elif active and line.strip():
            break
    return out


def short_input(item: str) -> str:
    """Keep the name and the first sentence of an input bullet."""
    first = item.split(". ", maxsplit=1)[0].rstrip(".")
    return first.replace("|", "/")


def table_cells(name: str, group: list[Method], docs: dict[str, list[str]]) -> tuple[str, str]:
    """Return the Inputs and Result cells of a function."""
    lines = docs.get(snake(name))
    if lines is None and name.endswith("Propagate"):
        text = "`value`, `stdDev` (each in the unit of the plain input), `corr` (optional)"
        return text, "one `Uncertain` for each output, in the unit of the plain result"
    if lines is None:
        plain = next((m for m in group if m.ret != "void"), group[0])
        pars = [ln for ln in plain.doc.splitlines() if ln.startswith("@param")]
        ret = [ln for ln in plain.doc.splitlines() if ln.startswith("@return")]
        ins = "; ".join(p.replace("@param ", "`", 1).replace(" ", "`: ", 1) for p in pars)
        return ins or "none", ret[0][8:] if ret else "none"
    ins = "; ".join(short_input(b) for b in bullets(lines))
    return ins or "none", field(lines, "Result:").replace("|", "/") or "none"


def forms(group: list[Method]) -> str:
    """Return the forms that a function has."""
    out = []
    for m in group:
        types = " ".join(t for t, _ in m.params) + " " + m.ret
        if "Measured" in types or "Uncertain" in types:
            out.append("uncertain")
        elif "float" in types or "F32" in types:
            out.append("float")
        else:
            out.append("double")
    return ", ".join(dict.fromkeys(out))


def table(methods: list[Method], docs: dict[str, list[str]]) -> str:
    """Return the function table of the page."""
    groups: dict[str, list[Method]] = {}
    for m in methods:
        groups.setdefault(m.name, []).append(m)
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|"]
    for name, group in groups.items():
        ins, res = table_cells(name, group, docs)
        rows.append(f"| `{name}` | {forms(group)} | {ins} | {res} |")
    return "\n".join(rows)


def sections(methods: list[Method], docs: dict[str, list[str]]) -> str:
    """Return one section for each function that functions.md describes."""
    names = {m.name for m in methods}
    out = []
    for key, lines in docs.items():
        name = camel(key)
        if name not in names or not field(lines, "In plain words:"):
            continue
        keep = ("**In plain words:**", "**Result:**", "**It fails when:**")
        block = [ln for ln in lines if ln.startswith(keep)]
        ins = bullets(lines)
        text = [f"### {name}", "", block[0], ""]
        if ins:
            text += ["**Inputs:**", *[f"- {b}" for b in ins], ""]
        text += [ln + "\n" for ln in block[1:]]
        out.append("\n".join(text))
    return "\n".join(out)


def missing_list() -> str:
    """Return the list of C functions that this package does not have."""
    lines = ["### Not in this package", ""]
    for row in MISSING.read_text(encoding="utf-8").splitlines():
        name, _, reason = row.partition("\t")
        if name:
            lines.append(f"- `{name}`: {reason}.")
    return "\n".join(lines)


def page_block(methods: list[Method]) -> str:
    """Return the text between the two marker comments of the page."""
    docs = doc_sections(FUNCTIONS.read_text(encoding="utf-8"))
    return f"{table(methods, docs)}\n\n{sections(methods, docs)}\n{missing_list()}"


def replace_block(page: str, block: str) -> str:
    """Put the block between the markers of the page."""
    pattern = re.compile(re.escape(BEGIN) + r".*?" + re.escape(END), re.DOTALL)
    return pattern.sub(lambda _: f"{BEGIN}\n\n{block.rstrip()}\n\n{END}", page)


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with `--check`."""
    methods = parse_methods(JAVA.read_text(encoding="utf-8"))
    wanted = {
        OUT: kotlin_source(methods),
        PAGE: replace_block(PAGE.read_text(encoding="utf-8"), page_block(methods)),
    }
    bad = 0
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.is_file() else ""
        if have == text:
            continue
        if "--check" in argv:
            text_out = f"gen_kotlin: {path.relative_to(ROOT)} differs; run tools/gen_kotlin.py\n"
            sys.stderr.write(text_out)
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
