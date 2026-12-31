"""Generate the C99 interface from the deliberately limited Rust export grammar."""

from __future__ import annotations

import argparse
import re
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_dynamics.h"
PARAMS = {
    "real": "{r} {a}",
    "count": "uint32_t {a}",
    "len": "size_t {a}",
    "sdof_in": "const rm_dynamics_sdof{s} *{a}",
    "slice": "const {r} *{a}",
    "pair_in": "const {r} {a}[2]",
    "real_out": "{r} *{a}",
    "slice_out": "{r} *{a}",
    "rows_out": "{r} *{a}",
    "quads_out": "{r} *{a}",
    "pair_out": "{r} {a}[2]",
}
OUTPUTS = {
    "real": "{r} *out",
    "pair": "{r} out[2]",
    "triple": "{r} out[3]",
    "five": "{r} out[5]",
    "sdof": "rm_dynamics_sdof{s} *out",
}
STRUCTS = {
    "RmDynamicsSdof": "rm_dynamics_sdof",
    "RmDynamicsErrorDetail": "rm_dynamics_error_detail",
}
FIELDS = {
    "T": "{r} {a}",
    "i32": "int32_t {a}",
    "u32": "uint32_t {a}",
    "u64": "uint64_t {a}",
    "f64": "double {a}",
    "[c_char; 32]": "char {a}[32]",
    "[c_char; 128]": "char {a}[128]",
}
FIXED = {
    "rm_dynamics_newmark_mdof_work_len": "size_t rm_dynamics_newmark_mdof_work_len(size_t n);",
    "rm_dynamics_modes_work_len": "size_t rm_dynamics_modes_work_len(size_t n);",
    "rm_dynamics_error_kind": "int32_t rm_dynamics_error_kind(int32_t code);",
    "rm_dynamics_error_kind_name": "const char *rm_dynamics_error_kind_name(int32_t code);",
    "rm_dynamics_version": "const char *rm_dynamics_version(void);",
}
COMMENT = """/*
 * Errors: kind + 256 * (position + 1), with zero-based parameter position,
 * or kind alone when no position applies. Success is 0. Kinds 1..7 are
 * invalid_input, unstable, not_positive_definite, not_converged,
 * null_pointer, panic, unknown_error, respectively.
 * A core error name selects the parameter of the same name; otherwise
 * omega and zeta select sys, and u0 and v0 select init. Computed omega or
 * zeta without sys has no position. unstable, not_positive_definite and
 * not_converged have no position.
 * Null pointers give null_pointer with their parameter position, even at
 * length zero. Null checks come first; the first null in parameter order wins.
 * Outputs are unchanged on error, except work of rm_dynamics_modes and
 * earlier rows of rm_dynamics_response_spectrum may have been written.
 * Histories contain 3 n values (u,v,a) for n samples; spectra have 3 values
 * per period; matrices have n n values; modes work has
 * rm_dynamics_modes_work_len(n) values. Buffers must not overlap.
 * Use one consistent unit system; angles are in radians.
 * No state is stored: calls with separate buffers are thread safe.
 * Returned texts are static and must not be freed.
 * detail is caller-owned; null is allowed and is never a null pointer error.
 * On success its fields are all zero. Use one struct per call in progress;
 * it must not overlap another argument. field retains the core name;
 * code identifies the C argument.
 */"""
EXPORT = re.compile(
    r'(\w+)! \{ "([^"\\]*)", (\w+), (\w+), [\w:]+, '
    r"\(([^()]*)\)(?: -> (\w+))? \}"
)


def fail(context: str) -> NoReturn:
    """Stop rather than silently omit unsupported source."""
    message = f"unsupported C interface: {context}"
    raise SystemExit(message)


def lookup(table: dict[str, str], key: str, context: str) -> str:
    """Read a closed type table, reporting the original source on failure."""
    if key not in table:
        fail(context)
    return table[key]


def constants(source: str) -> list[str]:
    """Translate every public RM constant, rejecting unknown forms."""
    result = []
    for line in source.splitlines():
        if line.startswith("pub const RM_"):
            match = re.fullmatch(r"pub const (RM_\w+): (?:i32|u32) = (-?\d+);", line)
            if match is None:
                fail(line)
            result.append(f"#define {match[1]} {match[2]}")
    return result


def structures(source: str) -> list[str]:
    """Emit C-layout structs in source order, expanding generic real fields."""
    result = []
    pattern = r"#\[repr\(C\)\]\s*(?:#\[[^\n]*\]\s*)*pub struct (\w+)(<T>)? \{([^}]+)\}"
    matches = list(re.finditer(pattern, source))
    if len(matches) != source.count("#[repr(C)]"):
        fail("repr(C) struct declaration")
    for match in matches:
        name = lookup(STRUCTS, match[1], match[0])
        if bool(match[2]) != (match[1] == "RmDynamicsSdof"):
            fail(match[0])
        fields = []
        for line in match[3].splitlines():
            if not line.strip() or line.strip().startswith("///"):
                continue
            field = re.fullmatch(r"\s*pub (\w+): (.+),", line)
            if field is None:
                fail(line)
            fields.append(lookup(FIELDS, field[2], line).replace("{a}", field[1]) + ";")
        for real, suffix in (("double", ""), ("float", "_f32")) if match[2] else (("double", ""),):
            body = " ".join(fields).format(r=real)
            cname = name + suffix
            result.append(f"typedef struct {cname} {{ {body} }} {cname};")
    return result


def check_shapes(source: str) -> None:
    """Require the final detail pointer in each inner export macro arm."""
    for shape in ("direct", "system", "general"):
        block = re.search(rf"macro_rules! {shape} \{{(.*?)^\}}", source, re.DOTALL | re.MULTILINE)
        signature = re.search(
            r'pub unsafe extern "C" fn \$name\(([^\n]+)\) -> i32', block[1] if block else ""
        )
        if signature is None or not re.search(
            r"\bdetail: \*mut RmDynamicsErrorDetail$", signature[1]
        ):
            fail(f"{shape}: last parameter must be detail: *mut RmDynamicsErrorDetail")


def declarations(line: str) -> list[str]:
    """Translate one complete export line into its two precision declarations."""
    match = EXPORT.fullmatch(line)
    if match is None:
        fail(line)
    shape, doc, wide, narrow, args, out = match.groups()
    if shape not in {"direct", "system", "general"} or narrow != wide + "_f32":
        fail(line)
    templates = [PARAMS["sdof_in"].replace("{a}", "sys")] if shape == "system" else []
    for arg in args.split(",") if args else []:
        pair = re.fullmatch(r"\s*(\w+): (\w+)", arg)
        if pair is None:
            fail(line)
        templates.append(lookup(PARAMS, pair[2], line).replace("{a}", pair[1]))
    if shape == "general":
        if out is not None:
            fail(line)
    else:
        templates.append(lookup(OUTPUTS, out or "", line))
    templates.append("rm_dynamics_error_detail *detail")
    result = [f"/* {doc} */"]
    for real, suffix, name in (("double", "", wide), ("float", "_f32", narrow)):
        params = ", ".join(templates).format(r=real, s=suffix)
        result.append(f"int32_t {name}({params});")
    return result


def generate(source: str) -> str:
    """Build a complete header, validating the closed set of fixed functions."""
    source = source.split("#[cfg(test)]", 1)[0]
    check_shapes(source)
    fixed = re.findall(r'^pub (?:unsafe )?extern "C" fn (\w+)\(', source, re.MULTILINE)
    if set(fixed) != set(FIXED) or len(fixed) != len(FIXED):
        fail(f"fixed functions: {fixed}; expected {list(FIXED)}")
    exports = []
    for line in source.splitlines():
        if re.match(r"^\w+!\s*\{", line):
            exports.extend(declarations(line))
    return "\n".join(
        [
            "/* Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */",
            "#ifndef RICEMATH_DYNAMICS_H",
            "#define RICEMATH_DYNAMICS_H",
            "#include <stddef.h>",
            "#include <stdint.h>",
            COMMENT,
            "#ifdef __cplusplus",
            'extern "C" {',
            "#endif",
            *constants(source),
            *structures(source),
            (ROOT / "capi/include/number_forms.inc").read_text(encoding="utf-8").rstrip(),
            *exports,
            *(FIXED[name] for name in fixed),
            "#ifdef __cplusplus",
            "}",
            "#endif",
            "#endif",
            "",
        ]
    )


def main() -> None:
    """Write the header, or compare it without writing in check mode."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="reject a missing or stale header")
    args = parser.parse_args()
    header = generate((ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"))
    if args.check:
        if not HEADER.is_file() or HEADER.read_text(encoding="utf-8") != header:
            print("stale: capi/include/ricemath_dynamics.h")
            raise SystemExit(1)
    else:
        HEADER.parent.mkdir(parents=True, exist_ok=True)
        HEADER.write_text(header, encoding="utf-8")


if __name__ == "__main__":
    main()
