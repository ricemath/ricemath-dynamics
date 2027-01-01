//! Regression checks for lint-standard enforcement, run through the standard-library checker.

#[cfg(unix)]
mod tool_present;

use std::process::Command;

/// Runs a repository checker with python3; the test is Unix only and needs python3.
#[cfg(unix)]
fn python(script: &str) {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 starts");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
#[cfg(unix)]
#[test]
fn conditional_exceptions_require_reasons_and_are_counted() {
    // Given conditional lint attributes, when counted, then every lint needs a reason and baseline.
    python(
        r#"
import pathlib
import runpy
import tempfile

checker = runpy.run_path('tools/lint/check_lints.py')
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    source = root / 'sample.rs'
    source.write_text('''@[cfg_attr(test, expect(dead_code, reason = "test"))]
@[cfg_attr(test, expect(unused, clippy::unwrap_used, reason = "test"))]
fn sample() {}
'''.replace('@[', '#' + '['), encoding='utf-8')
    faults, counts = checker['counts'](root)
    assert not faults, faults
    assert counts == {'sample.rs': 3}, counts
    source.write_text('@[cfg_attr(test, expect(dead_code))]\n'.replace('@[', '#' + '['),
                      encoding='utf-8')
    faults, counts = checker['counts'](root)
    assert any('without reason' in fault for fault in faults), faults
"#,
    );
}

#[cfg(unix)]
#[cfg(unix)]
#[test]
fn kept_baseline_exceptions_have_specific_reasons() {
    // Given the repository baseline, when the lint standard runs, then it passes and every
    // remaining exception names why that code cannot satisfy the lint.
    python(
        r#"
import pathlib
import runpy

root = pathlib.Path('.')
checker = runpy.run_path('tools/lint/check_lints.py')
faults, total = checker['check'](root)
assert not faults, faults
reasons = {
    'src/float.rs': 'the rounding of f64 to f32 is the purpose of this function',
    'src/simd/aarch64.rs': 'NEON loads, stores and target_feature calls have no safe core wrapper',
    'src/simd/x86_64.rs': 'AVX2 loads, stores and target_feature calls have no safe core wrapper',
    'src/number.rs': 'this is the one rounding of a `_f32` form',
}
base = checker['baseline'](root)
assert base == {path: 1 for path in reasons}, base
assert total == 4, total
_r3, found = checker['counts'](root)
assert found == base, found
for path, reason in reasons.items():
    text = (root / path).read_text(encoding='utf-8')
    assert f'reason = "{reason}"' in text, path
    assert 'refactory clears it' not in text, path
marker = 'NO' + 'LINT'
suppress = 'cppcheck-' + 'suppress'
for rel in ('excel-xll/tests/harness.c', 'excel-xll/tests/docs.c', 'excel-xll/tests/replay.c'):
    text = (root / rel).read_text(encoding='utf-8')
    assert marker not in text and suppress not in text, rel
"#,
    );
}

#[cfg(unix)]
#[cfg(unix)]
#[test]
fn failed_ruff_is_never_a_clean_baseline() {
    // Given failed Ruff execution, when baseline pairs are checked, then the checker rejects it.
    python(
        r#"
import pathlib
import runpy
import subprocess
import tempfile
from unittest.mock import patch

checker = runpy.run_path('tools/lint/check_lints.py')
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
    lint = root / 'tools' / 'lint'
    lint.mkdir(parents=True)
    (lint / 'ruff-baseline.toml').write_text(
        'extend = "ruff.toml"\n[lint.extend-per-file-ignores]\n', encoding='utf-8')
    (root / 'tools' / 'sample.py').write_text('', encoding='utf-8')
    for code, stdout in [(2, ''), (2, '[]'), (0, '')]:
        result = subprocess.CompletedProcess([], code, stdout, 'ruff failed')
        with patch('shutil.which', return_value='/fake/ruff'), patch(
            'subprocess.run', return_value=result
        ):
            faults = checker['check_r5'](root)
        assert faults, (code, stdout)
"#,
    );
}
