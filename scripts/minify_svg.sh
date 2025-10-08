#!/bin/bash
set -euo pipefail

FILES=${1:-}

# --- Error Handling ---
if ! command -v pnpx &>/dev/null; then
  echo "Error: pnpx is required but not installed or not in PATH." >&2
  exit 1
fi

if [ -z "$FILES" ]; then
  echo "Usage: $0 <file or glob>" >&2
  exit 1
fi

if [ ! -e "$FILES" ]; then
  echo "Error: file(s) not found: $FILES" >&2
  exit 1
fi

# --- Temporary Config ---
TMP_CONFIG="svgo-config.tmp.js"
cat >"$TMP_CONFIG" <<'EOF'
export default {
  plugins: [
    {
      name: "preset-default",
      params: { overrides: { removeComments: false, removeMetadata: false } }
    }
  ]
};
EOF

# --- Run SVGO ---
pnpx svgo --config "./$TMP_CONFIG" -i "$FILES" -o "$FILES"

# --- Clean Up ---
rm -f "$TMP_CONFIG"

# --- Fix Comment Spacing ---
TEMP_FILE="${FILES}.tmp"
sed -e 's/<!--/<!-- /g' -e 's/-->/ -->/g' "$FILES" > "$TEMP_FILE"
mv "$TEMP_FILE" "$FILES"

echo "Processing complete: $FILES"