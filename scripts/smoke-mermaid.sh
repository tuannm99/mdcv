#!/bin/sh
# End-to-end check of `mdcv build` with a real Mermaid CLI.
# Usage: scripts/smoke-mermaid.sh [path-to-mmdc]   (default: mmdc on PATH)
set -eu

mmdc=${1:-mmdc}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export XDG_CACHE_HOME="$work/cache"

cat > "$work/deck.md" <<'MARKDOWN'
# Diagram

```mermaid
flowchart TD
    A[Client] --> B[Gateway]
    B --> C[Service]
```
MARKDOWN

cargo run --locked --quiet -p mdcv-cli -- build "$work/deck.md" --to pptx --mmdc "$mmdc"
cargo run --locked --quiet -p mdcv-cli -- build "$work/deck.md" --to html --mmdc "$mmdc"
cargo run --locked --quiet -p mdcv-cli -- build "$work/deck.md" --to docx --mmdc "$mmdc"

unzip -l "$work/deck.pptx" | grep -q 'ppt/media/image1.png'
unzip -l "$work/deck.docx" | grep -q 'word/media/image1.png'
grep -q '<figure class="mdcv-diagram"><svg' "$work/deck.html"
echo "Mermaid smoke test passed"
