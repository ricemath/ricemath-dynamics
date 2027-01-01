"""Write the Swift wrapper files of swift/ from the C headers of capi/include.

Run `python3 -I tools/gen_swift.py` to write the files and `--check` to find a difference.
The files are swift/Sources/RiceMathDynamics/Functions.swift and Uncertain.swift,
swift/not-in-this-package.tsv, and the two generated regions of swift/README.md.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_dynamics.h", "ricemath_dynamics_uncertain.h")
SRC = ROOT / "swift/Sources/RiceMathDynamics"
TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
FUNCTIONS_MD = ROOT / "docs/pages/functions.md"
BANNER = "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
REAL = {"double": "Double", "float": "Float"}
RESERVED = {"init": "initial"}

# Length of each buffer that the C library fills; {name} is a C name of the call.
OUT_SIZES: dict[tuple[str, str], str] = {
    ("newmark", "out"): "3*{n}",
    ("central_difference", "out"): "3*{n}",
    ("piecewise_exact", "out"): "3*{n}",
    ("response_spectrum", "out"): "3*{periods_len}",
    ("modes", "omega2"): "{n}",
    ("modes", "phi"): "{n}*{n}",
    ("modes", "work"): "rm_dynamics_modes_work_len({n})",
    ("rayleigh_damping_matrix", "c"): "{n}*{n}",
    ("modal_damping_matrix", "work"): "{n}*{n}",
    ("modal_damping_matrix", "c"): "{n}*{n}",
    ("modal_damping_ratios", "zeta"): "{n}",
    ("newmark_bilinear", "out"): "4*{samples}",
    ("newmark_mdof", "work"): "rm_dynamics_newmark_mdof_work_len({n})",
    ("newmark_mdof", "out"): "3*{p_len}",
    ("energy_history", "out"): "4*{samples}",
    ("input_energy_spectrum", "out"): "2*{periods_len}",
    ("modal_time_history", "work"): "3*{samples}",
    ("modal_time_history", "out"): "{samples}",
    ("modal_force_frf", "out"): "2*{n}",
    ("modal_ground_frf", "out"): "2*{n}",
    ("response_spectrum_total", "work"): "3*{samples}",
    ("response_spectrum_total", "out"): "2*{periods_len}",
    ("ductility_demand", "work"): "4*{samples}",
    ("yield_strength_for_ductility", "work"): "4*{samples}",
    ("constant_ductility_spectrum", "work"): "4*{samples}",
    ("constant_ductility_spectrum", "out"): "3*{periods_len}",
}

UNITS = {
    "omega": "rad/s",
    "omega_i": "rad/s",
    "omega_j": "rad/s",
    "w": "rad/s",
    "zeta": "no unit",
    "zeta_i": "no unit",
    "zeta_j": "no unit",
    "beta": "no unit",
    "period": "s",
    "dt": "s",
    "td": "s",
    "t": "s",
    "tr": "s",
    "periods": "s",
    "f1": "Hz",
    "f2": "Hz",
    "u0": "length",
    "v0": "length/s",
    "u_first": "length",
    "u_last": "length",
    "cycles": "count",
    "gamma": "no unit",
    "p": "load per unit mass",
    "ag": "acceleration",
    "yield_force": "load per unit mass",
    "hardening": "no unit",
    "mu": "no unit",
    "m": "mass",
    "k": "stiffness",
    "c": "damping",
    "a0": "1/s",
    "a1": "s",
    "omega2": "rad^2/s^2",
    "phi": "no unit",
    "iota": "no unit",
    "force": "force",
    "r": "response unit",
    "n": "count",
    "dof": "index",
    "samples": "count",
    "init": "length, length/s",
    "sys": "omega in rad/s, zeta no unit",
    "initial": "length, length/s",
}
SKIP_F32 = "the uncertain form has the double precision only: Measured holds double values"
SKIP_PROPAGATE = (
    "the form with arrays of values and standard deviations is not in this release; "
    "use the uncertain function with Measured values"
)


@dataclass
class Param:
    """One parameter of a C function."""

    name: str
    base: str
    ptr: bool
    const: bool
    count: int | None


@dataclass
class Func:
    """One C function of a header."""

    name: str
    ret: str
    params: list[Param]
    doc: str
    lines: list[str] = field(default_factory=list)


def camel(name: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = name.split("_")
    return RESERVED.get(head, head) + "".join(w.capitalize() for w in rest)


def pascal(name: str) -> str:
    """Return the UpperCamelCase form of a snake_case name."""
    return "".join(w.capitalize() for w in name.split("_"))


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    m = re.fullmatch(r"(const )?([\w ]+?)\s*(\*?)\s*(\w+)(?:\[(\d+)\])?", text.strip())
    if m is None:
        message = f"gen_swift: cannot read the parameter {text!r}"
        raise SystemExit(message)
    count = int(m.group(5)) if m.group(5) else None
    return Param(
        m.group(4), m.group(2), bool(m.group(3)) or count is not None, bool(m.group(1)), count
    )


def parse_header(text: str) -> list[Func]:
    """Return the functions of one header text, in order."""
    funcs: list[Func] = []
    doc = ""
    pattern = re.compile(r"^(const char \*|int32_t |size_t )(rm_dynamics_\w+)\(([^)]*)\);")
    for line in text.splitlines():
        m = pattern.match(line)
        if m is None:
            doc = line[3:-3].strip() if line.startswith("/* ") and line.endswith(" */") else ""
            continue
        args = [] if m.group(3) == "void" else [parse_param(a) for a in m.group(3).split(",")]
        funcs.append(Func(m.group(2), m.group(1).strip(), args, doc))
    return funcs


def read_headers() -> list[Func]:
    """Return the functions of both headers."""
    out: list[Func] = []
    for name in HEADERS:
        out += parse_header((ROOT / "capi/include" / name).read_text(encoding="utf-8"))
    return out


def swift_type(p: Param, sdof: str) -> str:
    """Return the Swift type of a plain input parameter."""
    if p.base in REAL:
        t = REAL[p.base]
        return f"[{t}]" if p.ptr else t
    if p.base == "uint32_t":
        return "UInt32"
    if p.base.startswith("rm_dynamics_sdof"):
        return sdof
    return "Int"


def size_env(f: Func) -> tuple[dict[str, str], list[str]]:
    """Return the Swift size of each size_t parameter and the names that the caller gives."""
    arrays = [p for p in f.params if p.ptr and p.const and p.base in REAL]
    names = [p.name for p in arrays]
    square = re.search(r"\bn (?:by )?n\b", f.doc) is not None
    env: dict[str, str] = {}
    explicit: list[str] = []
    for p in f.params:
        if p.base != "size_t":
            continue
        stem = p.name[:-4]
        if p.name.endswith("_len") and stem in names:
            env[p.name] = f"{camel(stem)}.count"
        elif p.name == "samples":
            env[p.name] = ("ag" if "ag" in names else "p") + ".count"
        elif p.name == "n" and not square:
            env[p.name] = f"{camel(names[0])}.count"
        else:
            env[p.name] = camel(p.name)
            explicit.append(p.name)
    return env, explicit


def is_out(p: Param) -> bool:
    """Tell whether a parameter is a buffer that the C library fills."""
    return p.ptr and not p.const and p.base != "rm_dynamics_error_detail"


def out_size(f: Func, base: str, p: Param, env: dict[str, str]) -> str | None:
    """Return the Swift length of an output buffer, or None for one value."""
    spec = OUT_SIZES.get((base, p.name))
    if spec is not None:
        return spec.format(**env)
    if p.count is not None:
        return str(p.count)
    if p.name == "work":
        message = f"gen_swift: no buffer length for {f.name} {p.name}"
        raise SystemExit(message)
    return None


@dataclass
class Prec:
    """The precision of one overload."""

    wide: bool

    @property
    def real(self) -> str:
        """Return the Swift real type."""
        return "Double" if self.wide else "Float"

    @property
    def sdof(self) -> str:
        """Return the Swift system type."""
        return "Sdof" if self.wide else "SdofFloat"

    @property
    def csdof(self) -> str:
        """Return the C system type."""
        return "rm_dynamics_sdof" if self.wide else "rm_dynamics_sdof_f32"


def multi_name(base: str, prec: Prec) -> str:
    """Return the name of a result struct with more than one buffer."""
    return pascal(base) + ("" if prec.wide else "Float")


def build_plain(f: Func, base: str, prec: Prec) -> tuple[str, list[str]]:
    """Return the Swift signature and the body of one plain overload."""
    env, explicit = size_env(f)
    args_in: list[str] = []
    pre: list[str] = []
    call: list[str] = []
    outs: list[tuple[Param, str | None]] = []
    for p in f.params:
        if p.base == "rm_dynamics_error_detail":
            call.append("&detail")
        elif p.base == "size_t":
            call.append(env[p.name])
            if p.name in explicit:
                args_in.append(f"{camel(p.name)}: Int")
        elif is_out(p):
            outs.append((p, out_size(f, base, p, env)))
            call.append(f"&{camel(p.name)}")
        elif p.base.startswith("rm_dynamics_sdof"):
            args_in.append(f"{camel(p.name)}: {prec.sdof}")
            pre.append(f"var {camel(p.name)}C = {prec.csdof}(omega: sys.omega, zeta: sys.zeta)")
            call.append(f"&{camel(p.name)}C")
        else:
            args_in.append(f"{camel(p.name)}: {swift_type(p, prec.sdof)}")
            call.append(camel(p.name))
    args_in[0] = "_ " + args_in[0] if args_in else ""
    pre += _out_decls(outs, prec)
    result = [(p, s) for p, s in outs if p.name != "work"]
    ret, ret_expr = _result(result, base, prec)
    sig = f"func {camel(base)}({', '.join(args_in)}) throws -> {ret}"
    body = [
        *pre,
        "var detail = rm_dynamics_error_detail()",
        f"let code = {f.name}({', '.join(call)})",
        "try check(code, detail)",
        f"return {ret_expr}",
    ]
    return sig, body


def _out_decls(outs: list[tuple[Param, str | None]], prec: Prec) -> list[str]:
    """Return the lines that make the output buffers."""
    lines: list[str] = []
    for p, size in outs:
        n = camel(p.name)
        if p.base.startswith("rm_dynamics_sdof"):
            lines.append(f"var {n} = {prec.csdof}(omega: 0, zeta: 0)")
        elif size is None:
            lines.append(f"var {n}: {prec.real} = 0")
        else:
            lines.append(f"var {n} = [{prec.real}](repeating: 0, count: {size})")
    return lines


def _result(result: list[tuple[Param, str | None]], base: str, prec: Prec) -> tuple[str, str]:
    """Return the Swift result type and the expression that builds it."""
    if len(result) > 1:
        fields = ", ".join(f"{camel(p.name)}: {camel(p.name)}" for p, _ in result)
        name = multi_name(base, prec)
        return name, f"{name}({fields})"
    p, size = result[0]
    n = camel(p.name)
    if p.base.startswith("rm_dynamics_sdof"):
        return prec.sdof, f"{prec.sdof}(omega: {n}.omega, zeta: {n}.zeta)"
    return (prec.real if size is None else f"[{prec.real}]"), n


def multi_struct(f: Func, base: str, prec: Prec) -> list[str]:
    """Return the lines of the result struct of a call with several results."""
    result = [p for p in f.params if is_out(p) and p.name != "work"]
    if len(result) < 2:
        return []
    name = multi_name(base, prec)
    lines = [f"public struct {name}: Sendable, Equatable {{"]
    lines += [f"    public let {camel(p.name)}: [{prec.real}]" for p in result]
    fields = ", ".join(f"{camel(p.name)}: [{prec.real}]" for p in result)
    lines.append(f"    public init({fields}) {{")
    lines += [f"        self.{camel(p.name)} = {camel(p.name)}" for p in result]
    lines += ["    }", "}", ""]
    return lines


def parse_structs(text: str) -> dict[str, list[tuple[str, str]]]:
    """Return the fields of each typedef struct of the uncertain header."""
    out: dict[str, list[tuple[str, str]]] = {}
    for m in re.finditer(r"typedef struct \{([^}]*)\} (\w+);", text):
        items: list[tuple[str, str]] = []
        for part in m.group(1).split(";"):
            words = part.replace(",", " ").split()
            if len(words) >= 2:
                kind, names = words[0], words[1:]
                items += [(n, kind) for n in names]
        out[m.group(2)] = items
    return out


def build_uncertain(f: Func, structs: dict[str, list[tuple[str, str]]]) -> tuple[str, list[str]]:
    """Return the signature and body of one uncertain double function."""
    base = f.name.removeprefix("rm_dynamics_").removesuffix("_u")
    args_in: list[str] = []
    pre: list[str] = []
    call: list[str] = []
    ret, ret_expr = "", ""
    for p in f.params:
        n = camel(p.name)
        if p.base == "rm_dynamics_error_detail":
            call.append("&detail")
        elif p.base == "rm_measured":
            args_in.append(f"{n}: Measured")
            call.append(f"{n}.c")
        elif p.base == "rm_dynamics_sdof_u":
            args_in.append(f"{n}: UncertainSdof")
            pre.append(f"var {n}C = rm_dynamics_sdof_u(omega: {n}.omega.c, zeta: {n}.zeta.c)")
            call.append(f"&{n}C")
        elif p.base == "uint32_t":
            args_in.append(f"{n}: UInt32")
            call.append(n)
        elif is_out(p):
            call.append("&out")
            pre.append(f"var out = {p.base}()")
            ret, ret_expr = _uncertain_result(p.base, structs)
        else:
            message = f"gen_swift: no rule for {f.name} {p.name}"
            raise SystemExit(message)
    args_in[0] = "_ " + args_in[0]
    sig = f"func {camel(base)}Uncertain({', '.join(args_in)}) throws -> {ret}"
    body = [
        *pre,
        "var detail = rm_dynamics_error_detail()",
        f"let code = {f.name}({', '.join(call)})",
        "try check(code, detail)",
        f"return {ret_expr}",
    ]
    return sig, body


def _uncertain_result(ctype: str, structs: dict[str, list[tuple[str, str]]]) -> tuple[str, str]:
    """Return the Swift result type and the expression that builds it."""
    if ctype == "rm_measured_out":
        return "MeasuredOut", "MeasuredOut(out)"
    fields = ", ".join(f"{n}: MeasuredOut(out.{n})" for n, _ in structs[ctype])
    name = uncertain_struct_name(ctype)
    return name, f"{name}({fields})"


def uncertain_struct_name(ctype: str) -> str:
    """Return the Swift name of the result struct of an uncertain call."""
    core = ctype.removeprefix("rm_dynamics_").removesuffix("_u_out")
    return pascal(core) + "Uncertain"


def uncertain_struct(ctype: str, structs: dict[str, list[tuple[str, str]]]) -> list[str]:
    """Return the lines of the Swift struct of one uncertain result."""
    items = structs[ctype]
    name = uncertain_struct_name(ctype)
    lines = [f"public struct {name}: Sendable, Equatable {{"]
    lines += [f"    public let {n}: MeasuredOut" for n, _ in items]
    lines.append(f"    public init({', '.join(f'{n}: MeasuredOut' for n, _ in items)}) {{")
    lines += [f"        self.{n} = {n}" for n, _ in items]
    lines += ["    }", "}", ""]
    return lines


def emit(sig: str, body: list[str], doc: str) -> list[str]:
    """Return the Swift lines of one public function."""
    lines = [f"/// {doc}" if doc else "///", f"public {sig} {{"]
    lines += [f"    {b}" for b in body]
    lines += ["}", ""]
    return lines


@dataclass
class Generated:
    """The text that the generator writes and the data of the page."""

    files: dict[Path, str] = field(default_factory=dict)
    rows: list[tuple[str, str, str, str, str]] = field(default_factory=list)
    sigs: dict[str, str] = field(default_factory=dict)
    skipped: list[tuple[str, str]] = field(default_factory=list)


def unit_text(f: Func) -> str:
    """Return the input list of a function with the unit of each input."""
    items = []
    for p in f.params:
        if p.base in ("rm_dynamics_error_detail", "size_t") or is_out(p):
            continue
        n = RESERVED.get(p.name, p.name)
        unit = UNITS.get(n, UNITS.get(p.name, ""))
        items.append(f"`{camel(p.name)}` ({unit})" if unit else f"`{camel(p.name)}`")
    return ", ".join(items) if items else "none"


def generate() -> Generated:
    """Make the text of every generated file."""
    funcs = read_headers()
    uncertain_text = (ROOT / "capi/include" / HEADERS[1]).read_text(encoding="utf-8")
    structs = parse_structs(uncertain_text)
    gen = Generated()
    forms = (
        "rayleigh_ratio_batch",
        "rayleigh_ratio_batch_f32",
        "rayleigh_ratio_batch_ratio",
        "rayleigh_ratio_batch_i64",
        "cqc_correlation_batch",
        "cqc_correlation_batch_f32",
        "cqc_correlation_batch_ratio",
        "cqc_correlation_batch_i64",
    )
    gen.skipped.extend(
        (f.name, "the forms of this language come with its own task")
        for f in funcs
        if f.name.removeprefix("rm_dynamics_") in forms
    )
    funcs = [f for f in funcs if f.name.removeprefix("rm_dynamics_") not in forms]
    plain: list[str] = [BANNER, "import CRiceMathDynamics", ""]
    unc: list[str] = [BANNER, "import CRiceMathDynamics", ""]
    seen: set[str] = set()
    by_name = {f.name: f for f in funcs}
    for f in funcs:
        short = f.name.removeprefix("rm_dynamics_")
        if short in ("error_kind", "error_kind_name", "version", "note_text"):
            continue  # written by hand in Support.swift
        if f.ret == "size_t":
            sig = f"func {camel(short)}(_ n: Int) -> Int"
            plain += emit(sig, [f"Int({f.name}(n))"], "Return the length of the work buffer.")
            gen.sigs[short] = sig
            gen.rows.append((camel(short), "`n` (count)", "work length (count)", "", short))
            continue
        if short.endswith("_propagate"):
            gen.skipped.append((f.name, SKIP_PROPAGATE))
        elif short.endswith("_f32_u"):
            gen.skipped.append((f.name, SKIP_F32))
        elif short.endswith("_u"):
            for p in f.params:
                if is_out(p) and p.base not in seen and p.base != "rm_measured_out":
                    seen.add(p.base)
                    unc += uncertain_struct(p.base, structs)
            sig, body = build_uncertain(f, structs)
            unc += emit(sig, body, f.doc)
            gen.sigs[short] = sig
        elif short.endswith("_f32"):
            base = short.removesuffix("_f32")
            sig, body = build_plain(f, base, Prec(wide=False))
            plain += multi_struct(f, base, Prec(wide=False))
            plain += emit(sig, body, f.doc)
        else:
            sig, body = build_plain(f, short, Prec(wide=True))
            plain += multi_struct(f, short, Prec(wide=True))
            plain += emit(sig, body, f.doc)
            gen.sigs[short] = sig
            has_u = f"{f.name}_u" in by_name
            res = f.doc.removeprefix("Returns ").rstrip(".")
            gen.rows.append(
                (camel(short), unit_text(f), res or "see the function", "u" if has_u else "", short)
            )
    gen.files[SRC / "Functions.swift"] = "\n".join(plain).rstrip("\n") + "\n"
    gen.files[SRC / "Uncertain.swift"] = "\n".join(unc).rstrip("\n") + "\n"
    gen.files[TSV] = "".join(f"{n}\t{r}\n" for n, r in gen.skipped)
    return gen


def table(gen: Generated) -> str:
    """Return the function table of the page."""
    lines = ["| Function | Inputs (unit) | Result | Other forms |", "|---|---|---|---|"]
    for name, inputs, result, has_u, _ in gen.rows:
        forms = "`Double`, `Float`"
        if has_u:
            forms += f", `{name}Uncertain` (`Measured`)"
        lines.append(f"| `{name}` | {inputs} | {result} | {forms} |")
    return "\n".join(lines)


def plain_words() -> dict[str, str]:
    """Return the In plain words text of each function of docs/pages/functions.md."""
    text = FUNCTIONS_MD.read_text(encoding="utf-8")
    out: dict[str, str] = {}
    head = re.compile(r"^### `?([\w:]+)`?\s*\n(.*?)(?=^### |^## |\Z)", re.MULTILINE | re.DOTALL)
    para = re.compile(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\n\*\*|\Z)", re.DOTALL)
    for m in head.finditer(text):
        w = para.search(m.group(2))
        if w:
            name = m.group(1).replace("Sdof::", "sdof_")
            out[name] = " ".join(w.group(1).split())
    return out


def sections(gen: Generated) -> str:
    """Return the function sections of the page."""
    words = plain_words()
    out: list[str] = []
    for name, _, _, _, short in gen.rows:
        if short not in words:
            continue
        out += [
            f"### {name}",
            "",
            f"**In plain words:** {words[short]}",
            "",
            f"- `{gen.sigs[short]}`",
            "- the same call with `Float` values",
            "",
        ]
    return "\n".join(out).rstrip("\n")


def region(text: str, tag: str, body: str) -> str:
    """Return the page text with the region between two marker comments replaced."""
    begin, end = f"<!-- {tag}:begin -->", f"<!-- {tag}:end -->"
    if begin not in text or end not in text:
        message = f"gen_swift: swift/README.md has no markers for {tag}"
        raise SystemExit(message)
    head, rest = text.split(begin, 1)
    tail = rest.split(end, 1)[1]
    return f"{head}{begin}\n{body}\n{end}{tail}"


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    gen = generate()
    page = PAGE.read_text(encoding="utf-8")
    page = region(page, "functions", table(gen))
    page = region(page, "sections", sections(gen))
    gen.files[PAGE] = page
    bad = 0
    for path, text in gen.files.items():
        old = path.read_text(encoding="utf-8") if path.is_file() else None
        if "--check" in argv:
            if old != text:
                print(f"gen_swift: {path.relative_to(ROOT)} is not current")
                bad = 1
        elif old != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
