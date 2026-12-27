"""Check that the npm package and the C archive carry NOTICE and the two licence files.

Plain text check of the three places that copy NOTICE. Standard library only.
"""

from pathlib import Path

CHECKS = {
    "wasm/build-npm.sh": ['"$root/$f" "$root/wasm/js/$f"', "LICENSE-MIT LICENSE-APACHE NOTICE"],
    "wasm/js/package.json": ['"NOTICE"'],
    ".github/workflows/c-release.yml": ['cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"'],
}


def main() -> int:
    """Return 0 when every copy place names NOTICE, else print the gaps and return 1."""
    bad = [
        f"{name}: missing {text}"
        for name, texts in CHECKS.items()
        for text in texts
        if text not in Path(name).read_text(encoding="utf-8")
    ]
    if bad:
        print("; ".join(bad))
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
