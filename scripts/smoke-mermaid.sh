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

---

# Sequence

```mermaid
sequenceDiagram
    Client->>Gateway: HTTP Request
    Gateway->>Service: Forward Request
    Service-->>Gateway: Response
    Gateway-->>Client: HTTP Response
```

---

# Classes

```mermaid
classDiagram
    class User {
        +String id
        +String name
    }
    class Workspace {
        +String id
    }
    User --> Workspace
```

---

# Entities

```mermaid
erDiagram
    USER ||--o{ WORKSPACE : owns
    WORKSPACE ||--o{ PROJECT : contains
    PROJECT ||--o{ TASK : contains
```
MARKDOWN

cargo run --locked --quiet -p mdcv-cli -- build "$work/deck.md" --to pptx --mmdc "$mmdc"
cargo run --locked --quiet -p mdcv-cli -- build "$work/deck.md" --to html --mmdc "$mmdc"
cargo run --locked --quiet -p mdcv-cli -- build "$work/deck.md" --to docx --mmdc "$mmdc"

test "$(unzip -l "$work/deck.pptx" | grep -c 'ppt/media/')" -eq 4
unzip -l "$work/deck.docx" | grep -q 'word/media/image1.png'
grep -q '<figure class="mdcv-diagram"><svg' "$work/deck.html"
# The end-to-end example of GUIDE.md §22.
for format in html pptx docx; do
    cargo run --locked --quiet -p mdcv-cli -- build examples/technical/architecture.md \
        --to "$format" --mmdc "$mmdc" -o "$work/architecture.$format"
done
test "$(unzip -l "$work/architecture.pptx" | grep -c 'ppt/media/')" -eq 4

echo "Mermaid smoke test passed"
