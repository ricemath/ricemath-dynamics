//! Regression checks for lint-standard enforcement, run through the standard-library checker.

use std::process::Command;

fn python(script: &str) {
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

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
