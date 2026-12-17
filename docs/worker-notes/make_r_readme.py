import re
import sys

sys.path.insert(0, "tools")
from check_pages import FOOTER, LANGUAGES, MARKER, sections  # noqa: E402

text = open("docs/pages/functions.md", encoding="utf-8").read()
secs = sections(text)
intro = text.split("## In plain words")[1].split("\n## ")[0].strip()

order = ["sdof_new", "sdof_from_period", "sdof_from_mass_stiffness", "sdof_period", "sdof_damped_omega",
         "free_response", "step_response", "rectangular_pulse_response", "ramp_step_response",
         "harmonic_response", "resonance_peak", "piecewise_exact", "piecewise_peak", "newmark",
         "central_difference", "response_spectrum", "rayleigh_coefficients", "rayleigh_ratio",
         "zeta_from_decay", "zeta_from_half_power", "modes_work_len", "modes", "participation",
         "srss", "cqc_correlation", "cqc"]


def find(name):
    alt = {"sdof_new": "Sdof::new", "sdof_from_period": "Sdof::from_period",
           "sdof_from_mass_stiffness": "Sdof::from_mass_stiffness", "sdof_period": "Sdof::period",
           "sdof_damped_omega": "Sdof::damped_omega"}.get(name, name)
    return next(s for h, s in secs.items() if h.strip("`") == alt)


out = ["# dynamics, for R (ricemath-dynamics)", LANGUAGES, "", intro, "", "## Install",
       "You need R 4.0 or newer, a C compiler and the `testthat` package for the tests.",
       "The package calls the C library of ricemath-dynamics. Build the library once, then install the package:",
       "```sh",
       "cargo build --release -p ricemath-dynamics-capi",
       "RM_INCLUDE=$PWD/capi/include \\",
       "RM_LIBS=\"$PWD/target/release/libricemath_dynamics_capi.a -ldl -lpthread -lm\" \\",
       "R CMD INSTALL r",
       "```",
       "Then load it with:",
       "```r",
       "library(ricemathdynamics)",
       "```",
       "", "## Quick start",
       "A system has a natural frequency of 2 radians per second and 5 percent damping. It is pulled 1 metre and let go. "
       "This program asks for its natural period and its position after 1 second.",
       "```r", "library(ricemathdynamics)",
       "s <- sdof_new(omega = 2, zeta = 0.05)",
       "cat(\"period:\", sdof_period(s), \"\\n\")",
       "r <- free_response(s, u0 = 1, v0 = 0, t = 1)",
       "cat(\"position:\", round(r[[\"u\"]], 4), \"\\n\")", "```",
       "Output:", "```text", "period: 3.141593", "position: -0.3332", "```",
       "", "## Errors",
       "When the library rejects an input, the function stops with an R error of class `ricemath_dynamics_error`. "
       "Your R session keeps running. The error has the fields `kind` (the kind of fault, for example `invalid_input`), "
       "`field` (the name of the bad input, when there is one) and `reason`. Catch it with `tryCatch`:",
       "```r",
       "e <- tryCatch(sdof_new(-1, 0.05), error = function(e) e)",
       "cat(e$kind, \"\\n\")", "```",
       "Output:", "```text", "invalid_input", "```",
       "", "## Functions",
       "Matrices are given as R matrices, row by row. Histories come back as a matrix with the columns "
       "`u` (position), `v` (speed) and `a` (acceleration).", ""]
for n in order:
    sec = find(n).strip()
    keep = []
    for line in sec.splitlines():
        if line.startswith("**Method:**"):
            continue
        keep.append(line)
    body = "\n".join(keep).strip()
    body = re.sub(r"\n{3,}", "\n\n", body)
    out += [f"### {n}", "", body, ""]
out += ["## Release notes", "Newest first.",
        "- 0.1.1: first R release. It has the functions of the Rust library for `double` numbers, "
        "with the same names in the style of R. Version 0 makes no promise of a stable API.",
        "", "## Help",
        "If something is wrong or not clear, open an issue on the [issues page](https://github.com/ricemath/ricemath-dynamics/issues).",
        "", "Source: https://github.com/ricemath/ricemath-dynamics/tree/main/r", "",
        FOOTER, "", MARKER, ""]
open("r/README.md", "w", encoding="utf-8").write("\n".join(out))
