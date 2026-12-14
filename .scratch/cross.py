import re
from pathlib import Path
g = Path("go/README.md").read_text(); pl = Path("docs/perl.md").read_text()
PAT = re.compile(r"(```perl\n(?:(?!```).)*```\n\nPrints:\n\n```text\n)(.*?)(```)", re.S)
def camel(n): return "".join(p.capitalize() for p in n.split("_"))
def go_out(fn):
    sec = re.search(r"### `%s`.*?Prints:\n\n```text\n(.*?)```" % camel(fn), g, re.S)
    return sec.group(1)
out = []; pos = 0
for m in PAT.finditer(pl):
    head = pl[:m.start()]
    fn = re.findall(r"^### `(\w+)`", head, re.M)
    last_h = [h for h in re.findall(r"^(##+) (.*)$", head, re.M)][-1]
    if last_h[1].startswith("`"):
        o = go_out(fn[-1])
    else:
        o = "invalid input: yes\nkind=invalid_input field=t\n"
    out.append((m.start(2), m.end(2), o))
for a, b, o in reversed(out): pl = pl[:a] + o + pl[b:]
Path("docs/perl.md").write_text(pl)
