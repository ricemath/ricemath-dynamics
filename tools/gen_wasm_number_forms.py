"""Generate JavaScript number form metadata and declarations from the shared index."""

import argparse
import csv
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BEGIN = "// BEGIN GENERATED NUMBER FORMS"
END = "// END GENERATED NUMBER FORMS"
BANNER = (
    "// @generated number forms by tools/gen_wasm_number_forms.py; "
    "other sections maintained by hand."
)
BATCH = {
    "rayleigh_ratio_batch": ("rayleighRatio", "a0 a1 omega"),
    "cqc_correlation_batch": ("cqcCorrelation", "beta zeta"),
}


def camel(name: str) -> str:
    """Keep the existing camelCase member names."""
    return re.sub(r"_([a-z])", lambda m: m[1].upper(), name)


def replace(text: str, body: str) -> str:
    """Replace only the generated region and mark the file's first line."""
    text = text.split("\n", 1)[1] if text.startswith("// @generated") else text
    block = BEGIN + "\n" + body + "\n" + END
    if BEGIN in text:
        text = re.sub(
            re.escape(BEGIN) + r".*?" + re.escape(END), lambda _: block, text, flags=re.DOTALL
        )
    elif "export interface Functions {" in text:
        text = text.replace(
            "export interface Functions {", "export interface Functions {\n" + block
        )
    else:
        text = text.replace("/** Status codes:", block + "\n\n/** Status codes:", 1)
    return BANNER + "\n" + text


def render() -> dict[Path, str]:
    """Read current binding signatures and generate only enabled forms."""
    js = ROOT / "wasm/js/dynamics.js"
    types = ROOT / "wasm/js/dynamics.d.ts"
    source = js.read_text(encoding="utf-8")
    declarations = types.read_text(encoding="utf-8")
    bindings = {
        name: (member, args)
        for member, name, args in re.findall(r"\['(\w+)', '(\w+)', '([^']+)'", source)
    }
    signatures = {
        member: signature
        for member, signature in re.findall(
            r"^  (\w+)\(([^\n]+?\): [^\n]+);$", declarations, re.MULTILINE
        )
        if "UArg" not in signature
    }
    metadata, methods = [], []
    with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            name = row["function"]
            if row["f64"] == "-":
                continue
            if name in BATCH:
                scalar, args = BATCH[name]
                member = camel(name)
                metadata.append([member, scalar, args, "batch"])
                signature = ", ".join(a + ": Arg" for a in args.split()) + "): Float64Array"
                methods.append(f"  {member}({signature};")
            else:
                if name not in bindings:
                    raise SystemExit("binding requires a technical exception: " + name)
                member, args = bindings[name]
                signature = signatures[member]
            if row["f32"] != "-":
                metadata.append([member + "F32", member, args, "f32"])
                methods.append(f"  {member}F32({signature};")
            if row["ratio"] != "-":
                if row["ratio"] != "rounded" or name not in BATCH:
                    raise SystemExit("ratio shape needs an implementation: " + name)
                metadata.append([member + "Ratio", member, args, "ratio"])
                if row["integer"] != "-":
                    metadata.append([member + "I64", member, args, "integer"])
                    integers = ", ".join(a + ": IntegerArg" for a in args.split())
                    methods.append(f"  {member}I64({integers}): Float64Array;")
                params = ", ".join(a + ": RatioArg" for a in args.split())
                methods.append(f"  {member}Ratio({params}): Float64Array;")
    metadata_text = "const NUMBER_FORMS = " + json.dumps(metadata, indent=2) + ";"
    typedefs = "\n".join(
        [
            "  // RatioArg accepts an integer or ratio in each scalar or list position.",
            *methods,
        ]
    )
    declarations = (
        declarations.replace(
            "export interface Functions {",
            "export type Ratio = Readonly<{ num: bigint; den: bigint }>;\n"
            "export type RatioInput = bigint | Ratio;\n"
            "export type RatioArg = RatioInput | ArrayLike<RatioInput>;\n"
            "export type IntegerArg = bigint | ArrayLike<bigint>;\n\nexport interface Functions {",
        )
        if "export type RatioInput" not in declarations
        else declarations
    )
    return {js: replace(source, metadata_text), types: replace(declarations, typedefs)}


def main() -> None:
    """Write generated regions, or reject stale output with --check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    for path, text in render().items():
        if args.check:
            if path.read_text(encoding="utf-8") != text:
                raise SystemExit("stale: " + str(path.relative_to(ROOT)))
        else:
            path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main()
