"""Generate go/README.md and docs/perl.md (example outputs are filled by fill.py)."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
sys.path.insert(0, str(ROOT / "tools"))
import check_pages as cp  # noqa: E402

B = cp.B
secs = cp.sections((ROOT / "docs/pages/functions.md").read_text())
intro = secs["In plain words"].strip()
report = [json.loads(x) for x in (ROOT / "docs/validation-report.json").read_text().splitlines()]

SYS = 'sys, _ := dynamics.NewSdof(2.0, 0.05)\n'
PSYS = 'my $sys = { omega => 2, zeta => 0.05 };\n'


def pf(names, body):
    return f'use 5.020;\nuse strict;\nuse warnings;\nuse Math::RiceMath::Dynamics qw({names});\n\n' + body


def hist(go_call, perl_call, name):
    g = (SYS + 'p := []float64{0, 1, 0}\nout := make([][3]float64, len(p))\n_ = dynamics.' + go_call +
         '\nfmt.Printf("last: u=%.6f v=%.6f a=%.6f\\n", out[2][0], out[2][1], out[2][2])\n')
    p = pf(name, PSYS + 'my @p   = ( 0, 1, 0 );\nmy @out = (0) x ( 3 * @p );\n' + perl_call +
           '\nprintf "last: u=%.6f v=%.6f a=%.6f\\n", @out[ 6 .. 8 ];\n')
    return g, p


def uv(go_call, perl_call, name):
    return (SYS + 'r, _ := dynamics.' + go_call + '\nfmt.Printf("u=%.6f v=%.6f\\n", r[0], r[1])\n',
            pf(name, PSYS + 'my $r = ' + perl_call + ';\nprintf "u=%.6f v=%.6f\\n", @{$r}{qw(u v)};\n'))


def scalar(go_call, perl_call, name, label):
    return ('v, _ := dynamics.' + go_call + f'\nfmt.Printf("{label}=%.6f\\n", v)\n',
            pf(name, f'printf "{label}=%.6f\\n", ' + perl_call + ';\n'))


EX = {
    "free_response": (SYS + 'r, _ := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)\nfmt.Printf("u=%.6f v=%.6f a=%.6f\\n", r[0], r[1], r[2])\n',
                      pf("free_response", PSYS + 'my $r = free_response( $sys, 1, 0, 0.1 );\nprintf "u=%.6f v=%.6f a=%.6f\\n", @{$r}{qw(u v a)};\n')),
    "step_response": uv("StepResponse(sys, 1.0)", "step_response( $sys, 1 )", "step_response"),
    "rectangular_pulse_response": uv("RectangularPulseResponse(sys, 1.0, 2.0)", "rectangular_pulse_response( $sys, 1, 2 )", "rectangular_pulse_response"),
    "ramp_step_response": uv("RampStepResponse(sys, 1.0, 2.0)", "ramp_step_response( $sys, 1, 2 )", "ramp_step_response"),
    "harmonic_response": ('r, _ := dynamics.HarmonicResponse(0.05, 1.0)\nfmt.Printf("rd=%.6f phase=%.6f rv=%.6f ra=%.6f tr=%.6f\\n", r[0], r[1], r[2], r[3], r[4])\n',
                          pf("harmonic_response", 'my $r = harmonic_response( 0.05, 1 );\nprintf "rd=%.6f phase=%.6f rv=%.6f ra=%.6f tr=%.6f\\n", @{$r}{qw(rd phase rv ra tr)};\n')),
    "resonance_peak": ('r, _ := dynamics.ResonancePeak(0.05)\nfmt.Printf("r_peak=%.6f rd_peak=%.6f\\n", r[0], r[1])\n',
                       pf("resonance_peak", 'my $r = resonance_peak(0.05);\nprintf "r_peak=%.6f rd_peak=%.6f\\n", @{$r}{qw(r_peak rd_peak)};\n')),
    "piecewise_exact": hist("PiecewiseExact(sys, 0.1, p, [2]float64{0, 0}, out)", "piecewise_exact( $sys, 0.1, \\@p, [ 0, 0 ], \\@out );", "piecewise_exact"),
    "piecewise_peak": scalar("PiecewisePeak(sys, 0.1, []float64{0, 1, 0})", "piecewise_peak( $sys, 0.1, [ 0, 1, 0 ] )", "piecewise_peak", "peak"),
    "newmark": hist("Newmark(sys, 0.5, 0.25, 0.1, p, [2]float64{0, 0}, out)", "newmark( $sys, 0.5, 0.25, 0.1, \\@p, [ 0, 0 ], \\@out );", "newmark"),
    "central_difference": hist("CentralDifference(sys, 0.1, p, [2]float64{0, 0}, out)", "central_difference( $sys, 0.1, \\@p, [ 0, 0 ], \\@out );", "central_difference"),
    "response_spectrum": ('out := make([][3]float64, 1)\n_ = dynamics.ResponseSpectrum([]float64{0, 1, 0}, 0.1, 0.05, []float64{1}, out)\nfmt.Printf("SD=%.6f PSV=%.6f PSA=%.6f\\n", out[0][0], out[0][1], out[0][2])\n',
                          pf("response_spectrum", 'my @out = (0) x 3;\nresponse_spectrum( [ 0, 1, 0 ], 0.1, 0.05, [1], \\@out );\nprintf "SD=%.6f PSV=%.6f PSA=%.6f\\n", @out;\n')),
    "rayleigh_coefficients": ('c, _ := dynamics.RayleighCoefficients(10.0, 30.0, 0.05, 0.05)\nfmt.Printf("a0=%.6f a1=%.6f\\n", c[0], c[1])\n',
                              pf("rayleigh_coefficients", 'my $c = rayleigh_coefficients( 10, 30, 0.05, 0.05 );\nprintf "a0=%.6f a1=%.6f\\n", @{$c}{qw(a0 a1)};\n')),
    "rayleigh_ratio": scalar("RayleighRatio(0.5, 0.001, 10.0)", "rayleigh_ratio( 0.5, 0.001, 10 )", "rayleigh_ratio", "zeta"),
    "zeta_from_decay": scalar("ZetaFromDecay(1.0, 0.5, uint32(1))", "zeta_from_decay( 1, 0.5, 1 )", "zeta_from_decay", "zeta"),
    "zeta_from_half_power": scalar("ZetaFromHalfPower(9.5, 10.5)", "zeta_from_half_power( 9.5, 10.5 )", "zeta_from_half_power", "zeta"),
    "modes_work_len": ('fmt.Println(dynamics.ModesWorkLen(2))\n', pf("modes_work_len", 'print modes_work_len(2), "\\n";\n')),
    "modes": ('k := []float64{2, -1, -1, 2}\nm := []float64{1, 0, 0, 1}\nomega2 := make([]float64, 2)\nphi := make([]float64, 4)\nwork := make([]float64, dynamics.ModesWorkLen(2))\n_ = dynamics.Modes(k, m, 2, omega2, phi, work)\nfmt.Printf("omega2=%.6f %.6f\\n", omega2[0], omega2[1])\n',
              pf("modes modes_work_len", 'my @k = ( 2, -1, -1, 2 );\nmy @m = ( 1, 0, 0, 1 );\nmy @omega2 = (0) x 2;\nmy @phi    = (0) x 4;\nmy @work   = (0) x modes_work_len(2);\nmodes( \\@k, \\@m, 2, \\@omega2, \\@phi, \\@work );\nprintf "omega2=%.6f %.6f\\n", @omega2;\n')),
    "participation": ('r, _ := dynamics.Participation([]float64{1, 0, 0, 1}, 2, []float64{1, 0}, []float64{1, 1})\nfmt.Printf("gamma=%.6f effective mass=%.6f\\n", r[0], r[1])\n',
                      pf("participation", 'my $r = participation( [ 1, 0, 0, 1 ], 2, [ 1, 0 ], [ 1, 1 ] );\nprintf "gamma=%.6f effective mass=%.6f\\n", @{$r}{qw(gamma effective_mass)};\n')),
    "srss": scalar("Srss([]float64{3, 4})", "srss( [ 3, 4 ] )", "srss", "srss"),
    "cqc_correlation": scalar("CqcCorrelation(0.9, 0.05)", "cqc_correlation( 0.9, 0.05 )", "cqc_correlation", "correlation"),
    "cqc": scalar("Cqc([]float64{3, 4}, []float64{10, 10.5}, 0.05)", "cqc( [ 3, 4 ], [ 10, 10.5 ], 0.05 )", "cqc", "cqc"),
}
_g, _p = EX["piecewise_peak"]
EX["piecewise_peak"] = (SYS + _g, _p.replace("\n\nprintf", "\n\n" + PSYS + "printf", 1))
SD_ERR ='if err != nil {\n\tpanic(err)\n}\n'
GO_SDOF_EX = {
    "Sdof::new": 'sys, err := dynamics.NewSdof(6.283185307179586, 0.05)\n' + SD_ERR + 'fmt.Printf("omega=%.6f zeta=%.6f\\n", sys.Omega, sys.Zeta)\n',
    "Sdof::from_period": 'sys, err := dynamics.SdofFromPeriod(0.5, 0.05)\n' + SD_ERR + 'fmt.Printf("omega=%.6f zeta=%.6f\\n", sys.Omega, sys.Zeta)\n',
    "Sdof::from_mass_stiffness": 'sys, err := dynamics.SdofFromMassStiffness(2.0, 800.0, 8.0)\n' + SD_ERR + 'fmt.Printf("omega=%.6f zeta=%.6f\\n", sys.Omega, sys.Zeta)\n',
    "Sdof::period": SYS + 'fmt.Printf("period=%.6f\\n", sys.Period())\n',
    "Sdof::damped_omega": SYS + 'fmt.Printf("damped omega=%.6f\\n", sys.DampedOmega())\n',
}
GO_SDOF_CALL = {
    "Sdof::new": ("NewSdof", "func NewSdof[T Float](omega, zeta T) (*Sdof[T], error)"),
    "Sdof::from_period": ("SdofFromPeriod", "func SdofFromPeriod[T Float](period, zeta T) (*Sdof[T], error)"),
    "Sdof::from_mass_stiffness": ("SdofFromMassStiffness", "func SdofFromMassStiffness[T Float](m, k, c T) (*Sdof[T], error)"),
    "Sdof::period": ("Period", "func (s *Sdof[T]) Period() T"),
    "Sdof::damped_omega": ("DampedOmega", "func (s *Sdof[T]) DampedOmega() T"),
}
GO_SIG = {}
for f in sorted((ROOT / "go").glob("*.go")):
    if f.name.endswith("_test.go"):
        continue
    for line in f.read_text().splitlines():
        m = re.match(r"func ([A-Z]\w*)[\[(]", line)
        if m:
            GO_SIG[m.group(1)] = "func " + re.sub(r" \{.*$", "", line[5:])
ERRKIND = {"central_difference": ["ErrUnstable"], "modes": ["ErrNotPositiveDefinite", "ErrNotConverged"]}


def camel(name):
    return "".join(p.capitalize() for p in name.split("_"))


def parse(sec):
    plain = cp.plain_words(sec)
    inputs = re.findall(r"^- `([^`]+)`: (.*)$", sec, re.MULTILINE)
    res = re.search(r"\*\*Result:\*\* (.*)", sec)
    fails = re.search(r"\*\*It fails when:\*\* (.*)", sec)
    meth = re.search(r"\*\*Method:\*\* (.*)", sec)
    return plain, inputs, res.group(1) if res else "", fails.group(1) if fails else "", meth.group(1) if meth else ""


def split_input(text):
    first, _, rest = text.partition(". ")
    first = first.rstrip(".")
    unit, meaning = "see meaning", first
    if ", in " in first:
        meaning, unit = first.split(", in ", 1)
    elif ", no unit" in first:
        meaning, unit = first.replace(", no unit", ""), "none"
    elif "no unit" in text:
        unit = "none"
    return meaning, unit, rest.strip() or "none"


def go_types(sig):
    params = sig[sig.index("](") + 2:] if "](" in sig else sig[sig.index("(") + 1:]
    params = params[: params.index(")")] if "](" not in sig else params[: params.index(") ")]
    out, pending = {}, []
    for part in [x.strip() for x in params.split(",")]:
        bits = part.split(" ", 1)
        if len(bits) == 1:
            pending.append(bits[0])
        else:
            for p in pending + [bits[0]]:
                out[p] = bits[1]
            pending = []
    return out


GNAME = {"omega_i": "omegaI", "omega_j": "omegaJ", "zeta_i": "zetaI", "zeta_j": "zetaJ", "u_first": "uFirst", "u_last": "uLast", "iota": "influence"}
ARRAYS = {"p", "r", "periods", "ag", "m", "k", "phi", "init", "omega2", "work", "out", "force", "influence", "iota"}


def perl_type(n, fn):
    if n == "sys":
        return "hash ref"
    if n in ARRAYS or (n == "omega" and fn == "cqc"):
        return "array ref of numbers"
    if n in ("n", "cycles"):
        return "integer"
    return "number"


PERL_CALL = {}
for line in (ROOT / "perl/lib/Math/RiceMath/Dynamics.pm").read_text().splitlines():
    for m in re.finditer(r"C<(\w+)\(([^)]*)\)>", line):
        PERL_CALL[m.group(1)] = m.group(2)


def table(inputs, types, fn, lang):
    rows = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for name, text in inputs:
        meaning, unit, limits = split_input(text)
        if lang == "go":
            nm = GNAME.get(name, name)
            ty = "`" + types.get(nm, "see signature") + "`"
        else:
            nm, ty = name, perl_type(name, fn)
        rows.append(f"| `{nm}` | {ty} | {unit} | {meaning} | {limits} |")
    return "\n".join(rows)


def section(lang, fn, key=None):
    sec = next(s for h, s in secs.items() if h.strip("`") == (key or fn))
    plain, inputs, res, fails, meth = parse(sec)
    if lang == "go":
        if key:
            gname, sigl = GO_SDOF_CALL[key]
            method = key.endswith(("period", "damped_omega"))
            title = f"(*Sdof[T]).{gname}" if method else gname
            body = GO_SDOF_EX[key]
            types = go_types(sigl)
        else:
            gname = camel(fn)
            sigl = GO_SIG[gname]
            title, body, types, method = gname, EX[fn][0], go_types(sigl), False
        call = f"`{sigl}`" + ("  (a method of the system that `NewSdof` returns)" if method else "")
        kinds = ["ErrInvalidInput"] + ERRKIND.get(fn, [])
        errtxt = ("The call returns an `error`. It is `nil` when the call works. Test it with `errors.Is(err, dynamics.%s)`" % kinds[0]
                  + "".join(f" or `errors.Is(err, dynamics.{k})`" for k in kinds[1:]) + ". Use `errors.As` to read the fields.")
        if fn == "central_difference":
            errtxt += " A step that is too large gives `*UnstableError`. Its field `Limit` is the step limit. Give a smaller `dt`."
        if fn == "modes":
            errtxt += " A mass matrix that is not positive definite gives `*NotPositiveDefiniteError` (field `Column`, from 0). A method that does not settle gives `*NotConvergedError` (field `Sweeps`)."
        if method:
            errtxt = "none. This method does not fail."
        tbl = table(inputs, types, fn, "go") if inputs else "This call takes no inputs. It reads the fields of the system: `Omega` and `Zeta`."
        sing = " For `float32`, pass `float32` values. The result is then `float32`."
        lang_ex = "go"
    else:
        title = fn
        args = PERL_CALL[fn]
        call = f"`{fn}({args})`. Single precision: `{fn}_f32({args})`. Import it with `use Math::RiceMath::Dynamics qw({fn});`."
        body = EX[fn][1]
        errtxt = ("The call throws an exception object. Catch it with `eval`. Test it with "
                  "`$@->isa('Math::RiceMath::Dynamics::Error::InvalidInput')`.")
        if fn == "central_difference":
            errtxt += " A step that is too large throws `Error::Unstable`. Its `expected_value` is the step limit."
        if fn == "modes":
            errtxt += " `Error::NotPositiveDefinite` gives the zero-based column in `index`. `Error::NotConverged` gives the sweep count in `found`."
        tbl = table(inputs, {}, fn, "perl")
        sing = f" `{fn}_f32` rounds the inputs to single precision and computes in single precision. It still gives Perl numbers."
        lang_ex = "perl"
    return "\n".join([
        f"### `{title}`", "",
        f"- **In plain words:** {plain}",
        f"- **Call:** {call}",
        "- **Inputs:**", "", tbl, "",
        f"- **Result:** {res}{sing}",
        f"- **Errors:** {errtxt} Cause: {fails or 'none.'} Correct the named input.",
        "- **Example:**", "", f"```{lang_ex}\n{body}```", "", "Prints:", "", "```text\n```", "",
        f"- **Method:** {meth}", ""])


def accuracy(lang):
    rows = {}
    for r in report:
        e = rows.setdefault(r["function"], {"f64": [0, 0.0], "f32": [0, 0.0]})[r["type"]]
        e[0] += r["rows"]
        e[1] = max(e[1], r["worst"])
    tot = sum(r["rows"] for r in report)
    err = sum(r["error_rows"] for r in report)
    lines = [
        "## Accuracy", "",
        f"The Rust code was compared with reference values. {'This module calls it through the C library.' if lang == 'perl' else 'The Go code follows its steps.'}",
        f"The validation report holds {tot:,} rows, in f64 and f32. {err} rows test error cases.",
        "The reference values come from mpmath at 60 digits. Some rows also compare with scipy and numpy.",
        "The largest error is in units of `eps * scale`. `eps` is the smallest step of the number type. `scale` is the size of the values in the row.",
        "Each number in the table is the largest over all rows of that function.", "",
        "| Function | f64 rows | f64 largest error | f32 rows | f32 largest error |", "|---|---|---|---|---|"]
    for f, v in rows.items():
        lines.append(f"| `{f}` | {v['f64'][0]} | {v['f64'][1]:.3g} | {v['f32'][0]} | {v['f32'][1]:.3g} |")
    lines += ["", "These numbers do not guarantee the accuracy for every input.",
              "See the [validation report](" + B + "docs/validation-report.json).", ""]
    if lang == "go":
        lines += ["The Go code uses the Go `math` package. A Go result can differ from the Rust result in the last bits. It is not bit for bit the same.", ""]
    return "\n".join(lines)


CORE = ["free_response", "step_response", "rectangular_pulse_response", "ramp_step_response", "harmonic_response",
        "resonance_peak", "piecewise_exact", "piecewise_peak", "newmark", "central_difference", "response_spectrum",
        "rayleigh_coefficients", "rayleigh_ratio", "zeta_from_decay", "zeta_from_half_power", "modes_work_len", "modes",
        "participation", "srss", "cqc_correlation", "cqc"]
SDOF = list(GO_SDOF_CALL)
EXTRA = [
    ("NewmarkBilinear", "newmark_bilinear", "Step-by-step response of a spring that yields (bilinear), from rest.", "`[u, v, a, fs]` per sample"),
    ("NewmarkMdof", "newmark_mdof", "Step-by-step response of a many-mass system.", "displacement, speed and acceleration vectors per sample"),
    ("NewmarkMdofWorkLen", "newmark_mdof_work_len", "Work list size for the many-mass step method: `2*n*n+2*n`.", "one integer"),
    ("EnergyHistory", "energy_history", "Energy of a one-mass system under a ground record, per unit mass.", "`[EK, ED, ES, EI]` per sample"),
    ("InputEnergySpectrum", "input_energy_spectrum", "Largest input energy for each period.", "`[max EI, sqrt(2*max EI)]` per period"),
    ("ResponseSpectrumTotal", "response_spectrum_total", "Response spectrum with total acceleration.", "peak velocity and total acceleration per period"),
    ("HalfSinePulseResponse", "half_sine_pulse_response", "Response to a half-sine pulse, from rest.", "`[u, v]`"),
    ("TriangularPulseResponse", "triangular_pulse_response", "Response to a triangular pulse, from rest.", "`[u, v]`"),
    ("DuctilityDemand", "ductility_demand", "Peak displacement divided by yield displacement.", "one number"),
    ("YieldStrengthForDuctility", "yield_strength_for_ductility", "Yield force per mass for a target ductility.", "one number"),
    ("ConstantDuctilitySpectrum", "constant_ductility_spectrum", "Yield strength, yield displacement and reduction factor for each period.", "three numbers per period"),
    ("RayleighDampingMatrix", "rayleigh_damping_matrix", "Writes the damping matrix `C = a0*M + a1*K`.", "fills `c`"),
    ("ModalDampingMatrix", "modal_damping_matrix", "Writes a damping matrix from mode shapes and modal damping ratios.", "fills `c`"),
    ("ModalDampingRatios", "modal_damping_ratios", "Writes the modal damping ratios of a damping matrix.", "fills `zeta`"),
    ("ModalTimeHistory", "modal_time_history", "Displacement history at one degree of freedom, from modes.", "fills `out`"),
    ("ModalForceFrf", "modal_force_frf", "Displacement frequency response to a force vector.", "`[real, imag]` per degree of freedom"),
    ("ModalGroundFrf", "modal_ground_frf", "Relative displacement frequency response per ground acceleration.", "`[real, imag]` per degree of freedom"),
]
HELP = ("## Help\n\nIf something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).\n")


def index(rows):
    return "| Function | What it does |\n|---|---|\n" + "\n".join(rows) + "\n"


def go_page():
    P = [f"# dynamics, for Go (ricemath-dynamics)\n\n{cp.LANGUAGES}\n\n{intro}\n"]
    P.append("""## Install

The Go package is in this repository. It is not in a package registry, and `go get` does not work yet. Build it from a checkout.

- Go 1.24 or newer. The package uses the standard library only.
- Linux, macOS and Windows. It also builds for ARM64, WebAssembly and big-endian s390x.
- Module path: `github.com/ricemath/ricemath-dynamics-rust/go`. Package name: `dynamics`.

Get a checkout of the repository. In the `go.mod` of your program, point to its `go/` folder with a `replace` line. Change the relative path to fit your folders.

```go.mod
module example.com/vibration

go 1.24

require github.com/ricemath/ricemath-dynamics-rust/go v0.0.0

replace github.com/ricemath/ricemath-dynamics-rust/go => ../ricemath-dynamics-rust/go
```

Import it with:

```go
import dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
```

## Quick start

Program 1 gets a result. A system has a natural frequency of 2 radians per second and 5 percent damping. It is pulled 1 metre and let go.

```go
package main

import (
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func main() {
	sys, err := dynamics.NewSdof(2.0, 0.05)
	if err != nil {
		panic(err)
	}
	state, err := dynamics.FreeResponse(sys, 1.0, 0.0, 0.1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("u=%.6f v=%.6f a=%.6f\\n", state[0], state[1], state[2])
}
```

Prints:

```text
```

Program 2 shows an error. The time is negative, so the call fails.

```go
package main

import (
	"errors"
	"fmt"

	dynamics "github.com/ricemath/ricemath-dynamics-rust/go"
)

func main() {
	sys, err := dynamics.NewSdof(2.0, 0.05)
	if err != nil {
		panic(err)
	}
	_, err = dynamics.FreeResponse(sys, 1.0, 0.0, -1.0)
	fmt.Printf("invalid input: %t\\n", errors.Is(err, dynamics.ErrInvalidInput))
	var detail *dynamics.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("%s: %s\\n", detail.Name, detail.Reason)
	}
	fmt.Printf("%v\\n", err)
}
```

Prints:

```text
```
""")
    P.append("## Functions\n\nIn the examples, `sys, _ :=` skips the error check of the system to keep the example short. Check the error in your own program, as the quick start does.\n")
    rows = []
    for k in SDOF:
        g, _ = GO_SDOF_CALL[k]
        method = k.endswith(("period", "damped_omega"))
        t = f"(*Sdof[T]).{g}" if method else g
        anchor = ("sdoft" + g.lower()) if method else g.lower()
        rows.append(f"| [`{t}`](#{anchor}) | {cp.plain_words(secs[k]).split('. ')[0]} |")
    for f in CORE:
        g = camel(f)
        rows.append(f"| [`{g}`](#{g.lower()}) | {cp.plain_words(secs[f]).split('. ')[0]} |")
    P.append(index(rows))
    P.append("Other Go functions are in the table at the end of this part.\n\nFirst, make a system. These functions make it and ask it questions.\n")
    for k in SDOF:
        P.append(section("go", k, key=k))
    P.append("The functions below give responses and results.\n")
    for f in CORE:
        P.append(section("go", f))
    P.append("### More functions\n\nThese Go functions have no section of their own yet. Read their comments in the `go/` folder.\n\n| Function | What it does | Result |\n|---|---|---|\n" +
             "\n".join(f"| `{g}` | {d} | {r} |" for g, _, d, r in EXTRA) + "\n")
    P.append("""## Errors

A function that can fail gives an `error`. It is `nil` when the call works. Check it before you use the result.

| Test with `errors.Is` | Type for `errors.As` | Fields | Message |
|---|---|---|---|
| `dynamics.ErrInvalidInput` | `*dynamics.InvalidInputError` | `Name`, `Reason` | `invalid input {name}: {reason}` |
| `dynamics.ErrUnstable` | `*dynamics.UnstableError[T]` | `Limit` (the step must be less than it) | `unstable: dt must be less than {limit}` |
| `dynamics.ErrNotPositiveDefinite` | `*dynamics.NotPositiveDefiniteError` | `Column` (from 0) | `mass matrix not positive definite at column {column}` |
| `dynamics.ErrNotConverged` | `*dynamics.NotConvergedError` | `Sweeps` | `no convergence after {sweeps} sweeps` |

Declare a pointer variable and pass its address to `errors.As`. For a stability error, use the type of the call, for example `var detail *dynamics.UnstableError[float32]`. Quick start program 2 shows the code.

## Number types

- The functions are generic. The type `Float` means `float32` or `float64`, or a type that has one of them as base type.
- The result has the type of the inputs. `NewSdof(float32(6), float32(0.05))` gives `*Sdof[float32]`.
- Slice sizes and indexes are `int`. Cycle counts are `uint32`.
- Use one unit system. With metres, seconds and kilograms, `omega` is in radians per second, `zeta` has no unit, and periods and `dt` are in seconds.
- A load `p` for one mass is a force per unit mass (m/s²). For a ground record, use `-ag`.
- Matrices are stored row by row. Entry `phi[j*n+i]` is part `i` of mode `j`.
""")
    P.append(accuracy("go"))
    P.append("## Release notes\n\nNewest first. Only changes that a Go user can see are here.\n\n- Unreleased: a Go package is in this repository, in no package registry. You build it from a checkout. It has the functions of the Rust crate, for `float32` and `float64`.\n\nThe full list is in the [CHANGELOG](" + B + "CHANGELOG.md).\n")
    P.append(HELP)
    P.append("## Technical notes\n\nThe Go functions follow the steps and the order of operations of the Rust code. A product that feeds a sum is rounded as `T(x*y) + z`, so that no machine fuses them. The tests replay the reference tables of the repository for both number types.\nNotes for maintainers: [docs/go.md](" + B + "docs/go.md).\nTo check the examples of this page, run `(cd go && go test -run Readme -v ./...)`.\n\n" + cp.FOOTER + "\n\n" + cp.MARKER + "\n")
    return "\n".join(P)


def perl_page():
    old = (ROOT / "docs/perl.md").read_text()
    if "## Technical notes" in old:
        old = (ROOT / ".scratch/perl_old.md").read_text()
    script = (ROOT / "perl/examples/example.pl").read_text()
    exp = re.search(r"(<!-- expected output of perl/examples/example.pl -->\n```text\n.*?```)", old, re.S).group(1)
    P = [f"# Math::RiceMath::Dynamics, for Perl (ricemath-dynamics)\n\n{cp.LANGUAGES}\n\n{intro}\n"]
    P.append("""## Install

The Perl module is in this repository. It is not on CPAN. Build it from a checkout.

- Perl 5.20 or newer.
- Linux or macOS (a platform with shared libraries). Cargo builds the C library.
- The module needs `FFI::Platypus` 2.00 or newer. The tests need `Test2::V0`.

From the repository root:

```sh
cargo build --release -p ricemath-dynamics-capi
export PERL5LIB="$PWD/perl/lib${PERL5LIB:+:$PERL5LIB}"
export RICEMATH_DYNAMICS_LIB="$PWD/target/release/libricemath_dynamics_capi.so"
perl perl/examples/example.pl
```

On macOS, use `libricemath_dynamics_capi.dylib`. If the library is not found, the module throws `Math::RiceMath::Dynamics::Error::LibraryNotFound`. The error names both places that it looked in.
To install the modules, run `perl Makefile.PL`, `make`, `make test` and `make install` in the `perl/` folder.
Import functions with `use Math::RiceMath::Dynamics qw(free_response);`. The module exports nothing by default.

## Quick start

Program 1 gets five results and then shows one error. A system is a hash: `{ omega => 2, zeta => 0.05 }`.

```perl
""" + script + "```\n\n" + exp + """

Program 2 shows how to catch an error and read its fields.

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Dynamics qw(free_response);

my $ok = eval { free_response( { omega => 2, zeta => 0.05 }, 1, 0, -1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "invalid input: %s\\n", $error->isa('Math::RiceMath::Dynamics::Error::InvalidInput') ? 'yes' : 'no';
    printf "field=%s reason=%s\\n", $error->field, $error->reason;
    printf "%s\\n", $error;
}
```

Prints:

```text
```
""")
    P.append("## Functions\n\nEach function has a twin with the suffix `_f32` for single precision. Arrays are array references. Buffer functions change the arrays that you give them and return `undef`.\n\nNot in this language: `Sdof::new`, `Sdof::from_period`, `Sdof::from_mass_stiffness`, `Sdof::period`, `Sdof::damped_omega`. A system is a hash `{ omega => ..., zeta => ... }`, and each call checks it.\n")
    P.append(index([f"| [`{f}`](#{f}) | {cp.plain_words(secs[f]).split('. ')[0]} |" for f in CORE]))
    for f in CORE:
        P.append(section("perl", f))
    P.append("### More functions\n\nThese Perl functions have no section of their own yet. Their calls are in the module POD: `perldoc Math::RiceMath::Dynamics`.\n\n| Function | What it does | Result |\n|---|---|---|\n" +
             "\n".join(f"| `{p}` | {d} | {r} |" for _, p, d, r in EXTRA) + "\n")
    P.append("""## Errors

A call that fails throws an object. Its class is under `Math::RiceMath::Dynamics::Error`. Save `$@` at once, then test it with `->isa`. Quick start program 2 shows the code.

- Classes: `InvalidInput`, `Unstable`, `NotPositiveDefinite`, `NotConverged`, `NullPointer`, `Panic`, `UnknownError`, and `LibraryNotFound` (the C library is not found).
- Methods of the object: `status`, `kind`, `kind_name`, `field`, `reason` and `position` (the zero-based place of the argument, or `undef`).
- These methods give `undef` when the error has no such value: `expected`, `found`, `index`, `expected_value`, `found_value`.
- `Unstable`: `expected_value` is the step limit. The step must be less than it.
- `NotPositiveDefinite`: `index` is the zero-based column.
- `NotConverged`: `found` is the sweep count.
- The object gives a message when you print it.

## Number types

- A Perl number holds every result. The plain name computes in f64. The name with `_f32` rounds the inputs to f32 and computes in f32.
- Use one unit system. `omega` is in radians per unit time. `zeta` has no unit. A load `p` is a force per unit mass. For a ground record, use `-ag`.
- Matrices are flat arrays, row by row. Entry `phi[j*n+i]` is part `i` of mode `j`.
- Counts are numbers of items, not bytes. A short array throws `InvalidInput` with `expected` and `found`.
""")
    P.append(accuracy("perl"))
    P.append("## Release notes\n\nNewest first. Only changes that a Perl user can see are here.\n\n- Unreleased: a Perl module is in this repository, in no package registry. You build it from a checkout. It calls the C library, in f64 and f32.\n\nThe full list is in the [CHANGELOG](" + B + "CHANGELOG.md).\n")
    P.append(HELP)
    why = "### Why this route" + old.split("## Why this route", 1)[1].split("## Setup")[0]
    lint = "### Lint and tests" + old.split("## Lint and tests", 1)[1].split("## Example")[0]
    lint = lint.replace("`20-docs.t` compares this document's Perl block", "`20-docs.t` compares this document's first Perl block")
    lint += "`22-page-examples.t` runs each example of this page and compares its output with the text under it.\n\n"
    P.append("## Technical notes\n\n" + why + "\n" + lint + cp.FOOTER + "\n\n" + cp.MARKER + "\n")
    return "\n".join(P)


(ROOT / "go/README.md").write_text(go_page())
(ROOT / "docs/perl.md").write_text(perl_page())
