# Check that Kotlin, PHP, Swift, and Visual Basic gate scripts stop with exit 1 and MISSING TOOL: TOOL.
tool_bin="$(pwd)/target/language-gate-tools/bin"
mkdir -p "$tool_bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$tool_bin/$name"
done

for entry in "kotlin:kotlinc" "php:php" "swift:swift" "vb:dotnet"; do
  lang=${entry%%:*}
  tool=${entry#*:}
  script="$lang/gate.sh"
  if grep -q "S[K]IPPED" "$script"; then
    echo "language-gate-tools: $script still contains S[K]IPPED" >&2
    exit 1
  fi
  rc=0
  out=$(PATH="$tool_bin" "$tool_bin/bash" "$script" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ]; then
    echo "language-gate-tools: $script exited $rc instead of 1 when $tool is missing" >&2
    exit 1
  fi
  if ! printf '%s\n' "$out" | grep -Fxq "MISSING TOOL: $tool"; then
    echo "language-gate-tools: $script did not print MISSING TOOL: $tool" >&2
    exit 1
  fi
done

echo "language-gate-tools: all 4 language gate scripts stop on missing tool"
