#!/usr/bin/env bash
# Rebuild the agent code index. Safe to re-run. Requires: git. Optional: universal-ctags, node.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
OUT=.claude/context
mkdir -p "$OUT"

# 0. Keep generated artifacts out of commits; repo-map.md + this script stay tracked.
if [ ! -f "$OUT/.gitignore" ]; then
  cat > "$OUT/.gitignore" <<'IGN'
tags
files.txt
dir-weights.txt
symbols.tsv
deps.json
deps-circular.txt
hotspots.txt
packed.md
IGN
fi

# 1. File inventory + per-directory weights -> the repo map skeleton
git ls-files > "$OUT/files.txt"
awk -F/ 'NF>1{print $1"/"$2} NF==1{print "(root)"}' "$OUT/files.txt" \
  | sort | uniq -c | sort -rn > "$OUT/dir-weights.txt"

# 2. Symbol index -> name<TAB>file<TAB>line<TAB>kind
CTAGS=""
for c in ctags-universal uctags ctags; do
  if command -v "$c" >/dev/null 2>&1 && "$c" --version 2>/dev/null | grep -qi "universal ctags"; then
    CTAGS="$c"; break
  fi
done

if [ -n "$CTAGS" ]; then
  "$CTAGS" -R --excmd=number --fields=+nK \
        --exclude=node_modules --exclude=.git --exclude=dist --exclude=build \
        --exclude=.svelte-kit --exclude=target --exclude='*.min.*' \
        -f "$OUT/tags" . || true
  if [ -f "$OUT/tags" ]; then
    awk -F'\t' '!/^!/{ln=$3; sub(/;\".*$/,"",ln); print $1"\t"$2"\t"ln"\t"$4}' \
      "$OUT/tags" > "$OUT/symbols.tsv"
  fi
else
  python3 -c '
import os, re

symbol_patterns = [
    (r"\.rs$", re.compile(r"^\s*(?:pub(?:\([^)]+\))?\s+)?(?:async\s+)?(fn|struct|enum|trait|type|const|static)\s+([a-zA-Z0-9_]+)")),
    (r"\.(ts|js|svelte)$", re.compile(r"^\s*(?:export\s+)?(?:default\s+)?(function|class|interface|type|const|let)\s+([a-zA-Z0-9_]+)"))
]

symbols = []
for root, dirs, files in os.walk("."):
    dirs[:] = [d for d in dirs if d not in [".git", "node_modules", "target", ".svelte-kit", "dist", "build", ".claude"]]
    for f in files:
        filepath = os.path.join(root, f)
        if filepath.startswith("./"):
            clean_path = filepath[2:]
        else:
            clean_path = filepath
        for ext_pat, pat in symbol_patterns:
            if re.search(ext_pat, f):
                try:
                    with open(filepath, "r", encoding="utf-8", errors="ignore") as fp:
                        for idx, line in enumerate(fp, 1):
                            m = pat.match(line)
                            if m:
                                kind = m.group(1)
                                name = m.group(2)
                                symbols.append(f"{name}\t{clean_path}\t{idx}\t{kind}")
                except Exception:
                    pass
symbols.sort()
with open(".claude/context/symbols.tsv", "w", encoding="utf-8") as out:
    for s in symbols:
        out.write(s + "\n")
'
fi

# 3. Dependency graph (JS/TS)
if [ -f package.json ] && command -v madge >/dev/null 2>&1; then
  SRC=$( [ -d src ] && echo src || echo . )
  madge --extensions ts,tsx,js,jsx,svelte --json "$SRC" \
    > "$OUT/deps.json" 2>/dev/null || true
fi

# 4. Churn = where the risk lives (last 90 days)
git log --since=90.days --name-only --pretty=format: 2>/dev/null \
  | sed '/^$/d' | sort | uniq -c | sort -rn | head -40 > "$OUT/hotspots.txt" || true

echo "index rebuilt: $(wc -l < "$OUT/files.txt" | tr -d ' ') files, $(wc -l < "$OUT/symbols.tsv" | tr -d ' ') symbols"
