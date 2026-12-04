#!/bin/sh
# Visual validation (GUIDE.md §16): renders sample documents to PPTX and DOCX, opens
# them in LibreOffice, and compares the pages with the committed images.
#
# Needs soffice, pdfinfo, pdftotext, pdftoppm and ImageMagick's compare.
# Usage: scripts/visual.sh [--update] [output-dir]
set -eu

update=false
if [ "${1:-}" = "--update" ]; then
    update=true
    shift
fi
out=${1:-target/visual}
baseline=examples/visual/expected
# Share of pixels allowed to differ, in percent.
threshold=0.5

rm -rf "$out"
mkdir -p "$out/pages"
cargo build --locked --quiet -p mdcv-cli
mdcv=target/debug/mdcv
failed=0

fail() {
    echo "FAIL: $*" >&2
    failed=1
}

# render NAME MARKDOWN THEME FORMAT
render() {
    file="$out/$1.$4"
    "$mdcv" build "$2" --to "$4" --theme "$3" --no-mermaid -o "$file" --quiet
    mkdir -p "$out/pdf-$4"
    soffice --headless --convert-to pdf --outdir "$out/pdf-$4" "$file" >/dev/null 2>&1 ||
        true
    pdf="$out/pdf-$4/$1.pdf"
    if [ ! -s "$pdf" ]; then
        fail "LibreOffice could not open $file"
        return 0
    fi
    pdftoppm -r 40 -png "$pdf" "$out/pages/$1-$4"
}

for theme in default corporate minimal dark editorial startup; do
    render "deck-$theme" examples/visual/deck.md "$theme" pptx
done
render deck-default examples/visual/deck.md default docx
render deck-dark examples/visual/deck.md dark docx
render brand examples/custom-brand/deck.md examples/custom-brand/themes/acme pptx
render brand examples/custom-brand/deck.md examples/custom-brand/themes/acme docx

# A theme's font embedded in DOCX must be the one LibreOffice draws with. The font is
# a copy under a name no system has.
source_font=/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf
if [ -f "$source_font" ] && python3 -c 'import fontTools' 2>/dev/null; then
    mkdir -p "$out/embed/themes/embed/fonts"
    python3 - "$source_font" "$out/embed/themes/embed/fonts/proof.ttf" <<'PYTHON'
import sys
from fontTools.ttLib import TTFont

font = TTFont(sys.argv[1])
names = {1: "Mdcvproof", 2: "Regular", 4: "Mdcvproof", 6: "Mdcvproof", 16: "Mdcvproof"}
for record in font["name"].names:
    if record.nameID in names:
        record.string = names[record.nameID]
font.save(sys.argv[2])
PYTHON
    cat >"$out/embed/themes/embed/theme.yaml" <<'YAML'
name: embed
extends: default
fonts:
  body:
    family: "Mdcvproof"
    weight: normal
    files:
      - path: fonts/proof.ttf
YAML
    printf 'Text in an embedded font.\n' >"$out/embed/deck.md"
    render embedded "$out/embed/deck.md" "$out/embed/themes/embed" docx
    pdffonts "$out/pdf-docx/embedded.pdf" | grep -qi mdcvproof ||
        fail "the embedded font was not used"
    rm -f "$out"/pages/embedded-docx-*.png
else
    echo "fontTools or DejaVu is missing; font embedding is not checked"
fi

# One page per slide, and the text LibreOffice reads back.
pdf="$out/pdf-pptx/deck-default.pdf"
if [ -s "$pdf" ]; then
    pages=$(pdfinfo "$pdf" | awk '/^Pages:/ {print $2}')
    [ "$pages" -eq 8 ] || fail "expected 8 pages, found $pages"
    pdftotext "$pdf" "$out/deck.txt"
    for text in "Visual regression" "A footnote below the content" "Automated releases" \
        "A cropped picture" "Regression"; do
        grep -q "$text" "$out/deck.txt" || fail "text missing from the PDF: $text"
    done
    ! grep -q "Notes must not appear" "$out/deck.txt" || fail "speaker notes are on a slide"
fi

if $update; then
    rm -rf "$baseline"
    mkdir -p "$baseline"
    cp "$out"/pages/*.png "$baseline/"
    echo "updated $baseline"
elif [ -d "$baseline" ]; then
    for expected in "$baseline"/*.png; do
        name=$(basename "$expected")
        actual="$out/pages/$name"
        if [ ! -f "$actual" ]; then
            fail "page $name is gone"
            continue
        fi
        size=$(identify -format '%w %h' "$expected")
        if [ "$size" != "$(identify -format '%w %h' "$actual")" ]; then
            fail "page $name changed size"
            continue
        fi
        mkdir -p "$out/diff"
        # compare exits 1 when images differ and prints the number of differing pixels.
        pixels=$(compare -metric AE -fuzz 8% "$expected" "$actual" "$out/diff/$name" 2>&1 || true)
        if echo "$pixels $size" | awk -v limit="$threshold" \
            '{ exit !($1 + 0 > $(NF-1) * $NF * limit / 100) }'; then
            fail "page $name differs in $pixels pixels"
        else
            rm -f "$out/diff/$name"
        fi
    done
    for actual in "$out"/pages/*.png; do
        [ -f "$baseline/$(basename "$actual")" ] || fail "new page $(basename "$actual")"
    done
else
    echo "no expected images in $baseline; nothing compared"
fi

[ "$failed" -eq 0 ] && echo "visual validation passed"
exit "$failed"
