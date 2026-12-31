"""Generate the PHP package files from the C headers. Standard library only.

Run `python3 -I tools/gen_php.py` to write the files, or with `--check` to compare them.
It writes `php/src/declarations.h`, `php/src/Dynamics.php` and, between two marker
comments, the function table and the function sections of `php/README.md`.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_dynamics.h", "capi/include/ricemath_dynamics_uncertain.h")
MARK_TABLE = ("<!-- functions-table:begin -->", "<!-- functions-table:end -->")
MARK_SECTIONS = ("<!-- functions-sections:begin -->", "<!-- functions-sections:end -->")
BANNER = "DO NOT EDIT: made by tools/gen_php.py from the C headers."

# One line for each plain function: the C parameter name, then how PHP treats it.
#   #X       size from the length of the PHP list X
#   N        size or count that the caller gives
#   in[:E]   input list (E is the expected length)
#   out:E    result list of E values; out1 is one value; work:E is scratch memory
SPEC = """
newmark: n=#p init=in:2 out=out:3*n
central_difference: n=#p init=in:2 out=out:3*n
piecewise_exact: n=#p init=in:2 out=out:3*n
piecewise_peak: n=#p out=out1
response_spectrum: ag_len=#ag periods_len=#periods out=out:3*periods_len
modes: n=N k=in:n*n m=in:n*n omega2=out:n phi=out:n*n work=work:3*n*n
participation: n=N m=in:n*n phi=in:n iota=in:n out=out:2
srss: n=#r out=out1
cqc: r_len=#r omega_len=#omega out=out1
sdof_new:
sdof_from_period:
sdof_from_mass_stiffness:
harmonic_response: out=out:5
resonance_peak: out=out:2
rayleigh_coefficients: out=out:2
rayleigh_ratio: out=out1
zeta_from_decay: out=out1
zeta_from_half_power: out=out1
cqc_correlation: out=out1
sdof_period: out=out1
sdof_damped_omega: out=out1
free_response: out=out:3
step_response: out=out:2
rectangular_pulse_response: out=out:2
ramp_step_response: out=out:2
rayleigh_damping_matrix: n=N m=in:n*n k=in:n*n c=out:n*n
modal_damping_matrix: n=N m=in:n*n phi=in:n*n omega2=in:n zeta=in:n work=work:n*n c=out:n*n
modal_damping_ratios: n=N c=in:n*n phi=in:n*n omega2=in:n zeta=out:n
newmark_bilinear: samples=#p out=out:4*samples
newmark_mdof: n=N m=in:n*n c=in:n*n k=in:n*n p_len=#p u0=in:n v0=in:n \
 work=work:newmark_mdof_work_len(n) out=out:3*p_len
energy_history: samples=#ag out=out:4*samples
input_energy_spectrum: samples=#ag periods_len=#periods out=out:2*periods_len
modal_time_history: n=N omega2=in:n phi=in:n*n gamma=in:n samples=#ag dof=N \
 work=work:3*samples out=out:samples
modal_force_frf: n=N omega2=in:n phi=in:n*n force=in:n out=out:2*n
modal_ground_frf: n=N omega2=in:n phi=in:n*n gamma=in:n out=out:2*n
response_spectrum_total: samples=#ag periods_len=#periods work=work:3*samples \
 out=out:2*periods_len
ductility_demand: samples=#ag work=work:4*samples out=out1
yield_strength_for_ductility: samples=#ag work=work:4*samples out=out1
constant_ductility_spectrum: samples=#ag periods_len=#periods work=work:4*samples \
 out=out:3*periods_len
half_sine_pulse_response: out=out:2
triangular_pulse_response: out=out:2
"""

# C functions that the package does not wrap: the reason goes to php/not-in-this-package.tsv.
NOT_WRAPPED = ("rm_dynamics_error_kind", "rm_dynamics_error_kind_name",
    "rm_dynamics_rayleigh_ratio_batch",
    "rm_dynamics_rayleigh_ratio_batch_f32",
    "rm_dynamics_rayleigh_ratio_batch_ratio",
    "rm_dynamics_rayleigh_ratio_batch_i64",
    "rm_dynamics_cqc_correlation_batch",
    "rm_dynamics_cqc_correlation_batch_f32",
    "rm_dynamics_cqc_correlation_batch_ratio",
    "rm_dynamics_cqc_correlation_batch_i64",
)
OUT_FIELDS: dict[str, list[str]] = {}
SIGS: dict[str, str] = {}
FALLBACK = {
    "version": "Gives the version text of the C library.",
    "note_text": "Gives the text for the note number of an uncertain result.",
}
RESULT_CLASS = {"modes": "Modes"}
NAME_RE = re.compile(r"^rm_dynamics_(.+?)(_f32)?(_u|_propagate)?$")
PROTO_RE = re.compile(r"^(int32_t|size_t|const char \*)\s?(rm_\w+)\((.*)\);$")
FIELD_RE = re.compile(r"^\*\*([^*]+):\*\*\s*(.*?)(?=^\*\*|^## |\Z)", re.MULTILINE | re.DOTALL)
PARAM_RE = re.compile(r"^(const\s+)?(\w+)\s*(\*\s*)?(\w+)(?:\[(\d+)\])?$")


@dataclass(frozen=True)
class Param:
    """One C parameter."""

    base: str
    name: str
    const: bool
    ptr: bool
    arr: int


@dataclass
class Func:
    """One C function with its name parts."""

    cname: str
    ret: str
    params: list[Param]
    doc: str
    stem: str = ""
    f32: bool = False
    form: str = ""


@dataclass
class Model:
    """The parsed headers."""

    typedefs: dict[str, str] = field(default_factory=dict)
    funcs: list[Func] = field(default_factory=list)

    def struct_fields(self, tname: str) -> list[str]:
        """Return the field names of a typedef struct."""
        body = self.typedefs[tname]
        inner = body[body.index("{") + 1 : body.rindex("}")]
        return [part.split()[-1] for part in inner.split(";") if part.strip()]


def camel(name: str) -> str:
    """Return a snake_case name in camelCase."""
    head, *rest = name.split("_")
    return head + "".join(w.capitalize() for w in rest)


def parse_param(text: str) -> Param:
    """Parse one C parameter."""
    m = PARAM_RE.match(text.strip())
    if m is None:
        msg = f"cannot parse parameter: {text!r}"
        raise ValueError(msg)
    return Param(m.group(2), m.group(4), bool(m.group(1)), bool(m.group(3)), int(m.group(5) or 0))


def parse_headers() -> Model:
    """Read the two headers into a model."""
    model = Model()
    for rel in HEADERS:
        doc = ""
        for line in (ROOT / rel).read_text(encoding="utf-8").splitlines():
            if line.startswith("/* ") and line.endswith("*/"):
                doc = line[3:-3].strip()
            elif line.startswith("typedef "):
                model.typedefs.setdefault(line.rstrip(";").split()[-1].rstrip(";"), line)
            elif m := PROTO_RE.match(line):
                args = [] if m.group(3) == "void" else m.group(3).split(",")
                model.funcs.append(
                    Func(m.group(2), m.group(1), [parse_param(a) for a in args], doc)
                )
    for f in model.funcs:
        n = NAME_RE.match(f.cname)
        if n is None:
            msg = f"unexpected C name {f.cname}"
            raise ValueError(msg)
        f.stem, f.f32, f.form = n.group(1), bool(n.group(2)), (n.group(3) or "")[1:]
    return model


def declarations(model: Model) -> str:
    """Return the text of php/src/declarations.h."""
    lines = [f"/* {BANNER} */"]
    lines += model.typedefs.values()
    for f in model.funcs:
        args = ", ".join(c_param(p) for p in f.params) or "void"
        star = "" if f.ret.endswith("*") else " "
        lines.append(f"{f.ret}{star}{f.cname}({args});")
    return "\n".join(lines) + "\n"


def c_param(p: Param) -> str:
    """Return a parameter as C text."""
    head = ("const " if p.const else "") + p.base + (" *" if p.ptr else " ")
    return f"{head}{p.name}" + (f"[{p.arr}]" if p.arr else "")


def parse_spec() -> dict[str, dict[str, str]]:
    """Parse the SPEC table."""
    out: dict[str, dict[str, str]] = {}
    for raw in SPEC.replace("\\\n", "").splitlines():
        if not raw.strip():
            continue
        name, _, rest = raw.partition(":")
        pairs = [w.partition("=") for w in rest.split()]
        out[name.strip()] = {k: v for k, _, v in pairs}
    return out


def expr(text: str) -> str:
    """Return a size expression of the table as PHP."""

    def sub(m: re.Match[str]) -> str:
        return ("self::" + camel(m.group(1)) + "(") if m.group(2) else "$" + camel(m.group(1))

    return (
        re.sub(r"([a-z_][a-z0-9_]*)(\()?", sub, text).replace("*", " * ").replace("+", " + ")
    )


@dataclass
class Code:
    """The pieces of one PHP method."""

    decl: list[str] = field(default_factory=list)
    doc: list[str] = field(default_factory=list)
    setup: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    reads: list[tuple[str, str]] = field(default_factory=list)


def ctype(f: Func) -> str:
    """Return the C element type of a function."""
    return "float" if f.f32 else "double"


def plain_param(f: Func, p: Param, tok: str, code: Code) -> None:
    """Add one parameter of a plain function."""
    var, ct = "$" + camel(p.name), ctype(f)
    if p.name == "detail":
        code.args.append("FFI::addr($detail)")
    elif p.base.startswith("rm_dynamics_sdof") and p.const:
        code.decl.append(f"Sdof {var}")
        code.setup.append(f"{var}C = Marshal::sdof($ffi, {var}, '{p.base}');")
        code.args.append(f"FFI::addr({var}C)")
    elif p.base.startswith("rm_dynamics_sdof"):
        code.setup.append(f"{var}C = $ffi->new('{p.base}');")
        code.args.append(f"FFI::addr({var}C)")
        code.reads.append((p.name, f"new Sdof({var}C->omega, {var}C->zeta)"))
    elif p.base == "size_t" and tok.startswith("#"):
        code.setup.append(f"{var} = count(${camel(tok[1:])});")
        code.args.append(var)
    elif p.base in {"size_t", "uint32_t", "int32_t"} and not p.ptr:
        code.decl.append(f"int {var}")
        code.args.append(var)
    elif not p.ptr and not p.arr:
        code.decl.append(f"float {var}")
        code.args.append(var)
    else:
        plain_array(f, p, tok, code, ct)


def plain_array(f: Func, p: Param, tok: str, code: Code, ct: str) -> None:
    """Add one list parameter or buffer of a plain function."""
    var = "$" + camel(p.name)
    default = ("in:" + str(p.arr) if p.arr else "in") if p.const else ""
    kind, _, size = (tok or default).partition(":")
    if kind == "in":
        want = f", {expr(size)}" if size else ""
        code.decl.append(f"array {var}")
        code.doc.append(f"@param list<float> {var}")
        code.setup.append(f"{var}C = Marshal::in($ffi, '{ct}', {var}, '{p.name}'{want});")
    elif kind in {"out", "work", "out1"}:
        size = "1" if kind == "out1" else expr(size)
        code.setup.append(f"{var}C = Marshal::buf($ffi, '{ct}', {size});")
        if kind != "work":
            read = f"{var}C[0]" if kind == "out1" else f"Marshal::read('{ct}', {var}C, {size})"
            code.reads.append((p.name, read))
    else:
        msg = f"{f.cname}: no table entry for {p.name}"
        raise ValueError(msg)
    code.args.append(f"{var}C")


def php_name(f: Func) -> str:
    """Return the PHP method name of a C function."""
    suffix = {"": "", "u": "Uncertain", "propagate": "Propagate"}[f.form]
    return camel(f.stem) + ("F32" if f.f32 else "") + suffix


def indent(lines: list[str], n: int) -> list[str]:
    """Indent lines by n levels of four spaces."""
    return ["    " * n + x if x else x for x in lines]


def method(f: Func, code: Code, ret: str, body: list[str]) -> list[str]:
    """Return the text of one PHP method."""
    doc = ["/**", f" * {f.doc or 'Call the C function.'} C function: `{f.cname}`."]
    doc += [f" * {d}" for d in code.doc]
    doc += [f" * @return {ret}"] if ret.startswith("list") else []
    doc.append(" */")
    sig = f"public static function {php_name(f)}({', '.join(code.decl)}): {php_ret(ret)}"
    SIGS[php_name(f)] = f"Dynamics::{php_name(f)}({', '.join(code.decl)}): {php_ret(ret)}"
    return [*indent(doc, 1), *indent([sig, "{", *indent(body, 1), "}"], 1), ""]


def php_ret(ret: str) -> str:
    """Return the PHP type of a result."""
    return "array" if ret.startswith("list") else ret


def finish_body(f: Func, code: Code, extra: list[str]) -> tuple[list[str], str]:
    """Return the body lines and the result type of a method that has a status code."""
    body = ["$ffi = Library::ffi();", "$detail = $ffi->new('rm_dynamics_error_detail');"]
    body += [x if x.startswith("$") else "$" + x for x in code.setup] + extra
    call = f"$status = $ffi->{f.cname}({', '.join(code.args)});"
    body += [call, "Marshal::check($ffi, $status, $detail);"]
    reads = [r for _, r in code.reads]
    if len(reads) == 1:
        body.append(f"return {reads[0]};")
        return body, result_type(reads[0])
    cls = RESULT_CLASS.get(f.stem)
    body.append(f"return new {cls}({', '.join(reads)});")
    return body, cls or "array"


def result_type(read: str) -> str:
    """Return the type of a result from the text that reads it."""
    if read.startswith("new Sdof"):
        return "Sdof"
    if read.endswith("C[0]"):
        return "float"
    if read.startswith("Marshal::uncertain"):
        return "Uncertain"
    return "list<Uncertain>" if read.startswith("[") else "list<float>"


def emit_plain(f: Func, spec: dict[str, str]) -> list[str]:
    """Return the PHP method of a plain function."""
    code = Code()
    for p in f.params:
        plain_param(f, p, spec.get(p.name, ""), code)
    body, ret = finish_body(f, code, [])
    return method(f, code, ret, body)


def emit_simple(f: Func) -> list[str]:
    """Return the PHP method of a function with no status code."""
    decl = [f"int ${camel(p.name)}" for p in f.params]
    args = ", ".join(f"${camel(p.name)}" for p in f.params)
    ret = "string" if f.ret.endswith("*") else "int"
    body = ["$ffi = Library::ffi();", f"return $ffi->{f.cname}({args});"]
    return method(f, Code(decl=decl), ret, body)


def measured_param(p: Param, code: Code) -> None:
    """Add one parameter of an uncertain function."""
    var = "$" + camel(p.name)
    if p.name == "detail":
        code.args.append("FFI::addr($detail)")
    elif p.base.startswith("rm_measured_out"):
        code.setup.append(f"{var}C = $ffi->new('{p.base}');")
        code.args.append(f"FFI::addr({var}C)")
        code.reads.append((p.name, f"Marshal::uncertain($ffi, {var}C)"))
    elif p.base.startswith("rm_measured"):
        code.decl.append(f"Measured {var}")
        code.setup.append(f"{var}C = Marshal::measured($ffi, '{p.base}', {var});")
        code.args.append(f"{var}C")
    elif p.base.endswith(("_u", "_u_f32")):
        code.decl.append(f"MeasuredSdof {var}")
        code.setup.append(f"{var}C = Marshal::measuredSdof($ffi, '{p.base}', {var});")
        code.args.append(f"FFI::addr({var}C)")
    elif p.base == "uint32_t":
        code.decl.append(f"int {var}")
        code.args.append(var)
    else:
        code.setup.append(f"{var}C = $ffi->new('{p.base}');")
        code.args.append(f"FFI::addr({var}C)")
        names = ", ".join(f"Marshal::uncertain($ffi, {var}C->{n})" for n in OUT_FIELDS[p.base])
        code.reads.append((p.name, f"[{names}]"))


def emit_uncertain(f: Func) -> list[str]:
    """Return the PHP method of an uncertain function."""
    code = Code()
    for p in f.params:
        measured_param(p, code)
    body, ret = finish_body(f, code, [])
    return method(f, code, ret, body)


def counts(model: Model, f: Func) -> tuple[int, int]:
    """Return the number of inputs and of outputs of the uncertain form of a function."""
    twin = next(g for g in model.funcs if g.stem == f.stem and g.f32 == f.f32 and g.form == "u")
    nin = sum(
        2 if p.base.endswith(("_u", "_u_f32")) else p.base.startswith("rm_measured")
        for p in twin.params
        if not p.base.startswith("rm_measured_out")
    )
    out = twin.params[-2].base
    return nin, len(OUT_FIELDS[out]) if out in OUT_FIELDS else 1


def emit_propagate(model: Model, f: Func) -> list[str]:
    """Return the PHP method of a propagate function."""
    nin, nout = counts(model, f)
    ct = ctype(f)
    extra = any(p.name == "cycles" for p in f.params)
    code = Code(decl=["array $value", "array $stdDev"], doc=["@param list<float> $value"])
    code.decl += ["int $cycles"] if extra else []
    code.decl.append("?array $corr = null")
    code.doc += ["@param list<float> $stdDev", "@param list<list<float>>|null $corr"]
    args = ["$valueC", "$stdDevC", "$corrC", "$outValueC", "$outStdDevC", "$outNoteC", "$gradC"]
    args += ["$cycles"] if extra else []
    code.args = [*args, "FFI::addr($detail)"]
    body = ["$ffi = Library::ffi();", "$detail = $ffi->new('rm_dynamics_error_detail');"]
    body += [
        f"$valueC = Marshal::in($ffi, '{ct}', $value, 'value', {nin});",
        f"$stdDevC = Marshal::in($ffi, '{ct}', $stdDev, 'std_dev', {nin});",
        f"$corrC = Marshal::corr($ffi, '{ct}', $corr, {nin});",
        f"$outValueC = Marshal::buf($ffi, '{ct}', {nout});",
        f"$outStdDevC = Marshal::buf($ffi, '{ct}', {nout});",
        "$outNoteC = Marshal::buf($ffi, 'int32_t', " + f"{nout});",
        f"$gradC = Marshal::buf($ffi, '{ct}', {nout * nin});",
        f"$status = $ffi->{f.cname}({', '.join(code.args)});",
        "Marshal::check($ffi, $status, $detail);",
        "return Marshal::propagated($ffi, '" + ct + "', [$outValueC, $outStdDevC, $outNoteC,"
        f" $gradC], {nin}, {nout});",
    ]
    return method(f, code, "list<Uncertain>", body)


def php_source(model: Model) -> str:
    """Return the text of php/src/Dynamics.php."""
    spec = parse_spec()
    SIGS.clear()
    head = [
        "<?php",
        f"// {BANNER}",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Dynamics;",
        "",
        "use FFI;",
        "",
        "/** The functions of the C library, one static method for each C export. */",
        "final class Dynamics",
        "{",
        "    private function __construct()",
        "    {",
        "    }",
        "",
    ]
    body: list[str] = []
    for f in model.funcs:
        if f.cname in NOT_WRAPPED:
            continue
        if f.form == "u":
            body += emit_uncertain(f)
        elif f.form == "propagate":
            body += emit_propagate(model, f)
        elif f.stem in {"version", "note_text"} or f.ret == "size_t":
            body += emit_simple(f)
        else:
            body += emit_plain(f, spec[f.stem])
    return "\n".join([*head, *body]).rstrip() + "\n}\n"


def functions_md() -> dict[str, dict[str, str]]:
    """Read the sections of docs/pages/functions.md: name to the fields of the section."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    out: dict[str, dict[str, str]] = {}
    for block in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        title, _, rest = block.partition("\n")
        key = title.strip().strip("`").replace("Sdof::", "sdof_")
        fields: dict[str, str] = {}
        for m in FIELD_RE.finditer(rest):
            fields[m.group(1)] = m.group(2).strip()
        out[key] = fields
    return out


def first_sentence(text: str) -> str:
    """Return the first sentence of a text on one line."""
    flat = " ".join(text.split())
    return flat.split(". ")[0].rstrip(".") + "."


def php_inputs(fields: dict[str, str], sig: str) -> list[str]:
    """Return the bullets of the inputs that are arguments of the PHP method."""
    keep = set(re.findall(r"\$(\w+)", sig))
    lines = [x for x in fields.get("Inputs", "").splitlines() if x.startswith("- ")]
    chosen = [
        x for x in lines if keep & {camel(n) for n in re.findall(r"`(\w+)`", x.split(": ")[0])}
    ]
    return chosen or lines


def input_cells(fields: dict[str, str], sig: str) -> str:
    """Return the inputs of a function, with units, as table text."""
    parts = []
    for line in php_inputs(fields, sig):
        m = re.match(r"^- (.*?): (.*)$", line)
        if m:
            parts.append(f"{m.group(1)}: {first_sentence(m.group(2)).rstrip('.')}")
    return "; ".join(parts).replace("|", "/") if parts else "none"


def groups(model: Model) -> dict[str, list[Func]]:
    """Group the C functions by their stem."""
    out: dict[str, list[Func]] = {}
    for f in model.funcs:
        if f.cname not in NOT_WRAPPED:
            out.setdefault(f.stem, []).append(f)
    return out


def table(model: Model, docs: dict[str, dict[str, str]]) -> str:
    """Return the function table of the page."""
    rows = ["| Function | Forms | Inputs, with units | Result, with unit |", "|---|---|---|---|"]
    for stem, fs in groups(model).items():
        fields = docs.get(stem, {})
        forms = ", ".join(f"`{php_name(f)}`" for f in fs)
        res = first_sentence(fields.get("Result", fs[0].doc or "See the C header."))
        rows.append(
            f"| `{camel(stem)}` | {forms} | {input_cells(fields, SIGS[php_name(fs[0])])} | {res} |"
        )
    return "\n".join(rows)


def sections(model: Model, docs: dict[str, dict[str, str]]) -> str:
    """Return the function sections of the page."""
    out: list[str] = []
    for stem, fs in groups(model).items():
        fields = docs.get(stem, {})
        out += [f"### {camel(stem)}", ""]
        for key in ("In plain words", "Inputs", "Result", "It fails when"):
            if key in fields:
                text = fields[key]
                if key == "Inputs":
                    text = "\n" + "\n".join(php_inputs(fields, SIGS[php_name(fs[0])]))
                out.append(f"**{key}:**{'' if key == 'Inputs' else ' '}{text}\n")
        if "In plain words" not in fields:
            out.append(f"**In plain words:** {FALLBACK.get(stem, fs[0].doc)}\n")
        out += ["**In PHP:**", ""] + [f"- `{SIGS[php_name(f)]}`" for f in fs] + [""]
    return "\n".join(out).rstrip()


def splice(text: str, marks: tuple[str, str], new: str) -> str:
    """Replace the text between two marker lines."""
    a, b = text.index(marks[0]) + len(marks[0]), text.index(marks[1])
    return text[:a] + "\n" + new + "\n" + text[b:]


def outputs(model: Model) -> dict[str, str]:
    """Return the generated files: path to text."""
    for tname in model.typedefs:
        if tname.endswith(("_out", "_out_f32")):
            OUT_FIELDS[tname] = model.struct_fields(tname)
    php = php_source(model)
    docs = functions_md()
    readme = (ROOT / "php/README.md").read_text(encoding="utf-8")
    readme = splice(readme, MARK_TABLE, table(model, docs))
    readme = splice(readme, MARK_SECTIONS, sections(model, docs))
    return {
        "php/src/declarations.h": declarations(model),
        "php/src/Dynamics.php": php,
        "php/README.md": readme,
    }


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check compare them."""
    files = outputs(parse_headers())
    bad = 0
    for rel, text in files.items():
        path = ROOT / rel
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_php: {rel} is not up to date: run python3 -I tools/gen_php.py")
                bad = 1
        else:
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
