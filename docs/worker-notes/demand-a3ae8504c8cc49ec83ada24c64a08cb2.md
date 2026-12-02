Continue the existing energy implementation and resolve the retained spec fixture finding.
Inspect repository rules and the energy spec/test interface before changing it.
Preserve the numerical methods and acceptance criteria; validate energy and piecewise tests.
Run tools/gate.sh and record its final result before handing the work back.
Reproduced check_specs failure: both tests/data/energy fixtures are absent; the spec path correctly resolves from tests/fixtures. Regenerate using the existing approved oracle rather than changing the spec or typing values.
