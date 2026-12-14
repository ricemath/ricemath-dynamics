import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

R = Path(sys.argv[1]).resolve()
PAT = re.compile(r"```(go|perl)\n((?:(?!```).)*)```\n\nPrints:\n\n```text\n(.*?)```", re.S)
ENV = dict(os.environ, GOFLAGS="-mod=mod", GOPROXY="off", GOWORK="off", GOTOOLCHAIN="local")
MOD = ("module example.com/docs\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-dynamics-rust/go v0.0.0\n\n"
       f"replace github.com/ricemath/ricemath-dynamics-rust/go => {R}/go\n")


def gorun(src):
    d = Path(tempfile.mkdtemp(dir=R / ".scratch"))
    (d / "go.mod").write_text(MOD)
    (d / "main.go").write_text(src)
    r = subprocess.run(["go", "run", "."], cwd=d, env=ENV, capture_output=True, text=True)
    print(r.stderr[-1500:])
    return r.stdout


def run_go(blocks):
    outs = {}
    bodies = [(i, b) for i, b in blocks if not b.startswith("package main")]
    src = 'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\n\tdynamics "github.com/ricemath/ricemath-dynamics-rust/go"\n)\n\nvar _ = errors.Is\n\n'
    for i, b in bodies:
        src += f"func ex{i}() {{\n" + "".join("\t" + ln + "\n" if ln else "\n" for ln in b.splitlines()) + "}\n\n"
    src += "func main() {\n" + "".join(f'\tfmt.Println("--- {i}")\n\tex{i}()\n' for i, _ in bodies) + "}\n"
    parts = re.split(r"--- (\d+)\n", gorun(src))
    for k in range(1, len(parts), 2):
        outs[int(parts[k])] = parts[k + 1]
    for i, b in blocks:
        if b.startswith("package main"):
            outs[i] = gorun(b)
    return outs


def fill(page, lang):
    text = (R / page).read_text()
    ms = [m for m in PAT.finditer(text) if m.group(1) == lang]
    if lang == "go":
        outs = run_go([(i, m.group(2)) for i, m in enumerate(ms)])
    else:
        outs = {}
        env = dict(os.environ, RICEMATH_DYNAMICS_LIB=f"{R}/target/release/libricemath_dynamics_capi.so")
        for i, m in enumerate(ms):
            r = subprocess.run(["perl", f"-I{R}/perl/lib", "-e", m.group(2)], capture_output=True, text=True, env=env)
            print(r.stderr[-500:])
            outs[i] = r.stdout
    for i in reversed(range(len(ms))):
        m = ms[i]
        text = text[: m.start(3)] + outs[i] + text[m.end(3):]
    (R / page).write_text(text)


fill("go/README.md", "go")
fill("docs/perl.md", "perl")
