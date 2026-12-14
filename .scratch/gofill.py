import sys
sys.argv = ["fill", "."]
src = open(".scratch/fill.py").read().replace('fill("docs/perl.md", "perl")', "pass")
exec(src)
