import re

OLD = "[R (under construction)](https://github.com/ricemath/ricemath-dynamics/blob/main/docs/pages/under-construction.md#r)"
NEW = "[R](https://github.com/ricemath/ricemath-dynamics/blob/main/r/README.md)"
FILES = ["README.md", "python/README.md", "go/README.md", "wasm/js/README.md", "docs/matlab.md",
         "docs/excel.md", "docs/c-api.md", "docs/pages/functions.md",
         "docs/pages/under-construction.md", "docs/perl.md", "docs/ada.md"]
for f in FILES:
    s = open(f, encoding="utf-8").read()
    assert OLD in s, f
    open(f, "w", encoding="utf-8").write(s.replace(OLD, NEW))

f = "docs/pages/under-construction.md"
s = open(f, encoding="utf-8").read()
s2 = re.sub(r'<a id="r"></a>\n## R\n.*?(?=<a id="java"></a>)', "", s, flags=re.S)
assert s != s2
open(f, "w", encoding="utf-8").write(s2)

f = "tools/check_pages.py"
s = open(f, encoding="utf-8").read()
s = s.replace('    _uc("R"), ("Perl"', '    ("R", B + "r/README.md"), ("Perl"')
s = s.replace('"go/README.md"]', '"go/README.md", "r/README.md"]')
open(f, "w", encoding="utf-8").write(s)
