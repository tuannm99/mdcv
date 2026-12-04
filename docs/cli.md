# CLI `mdcv`

Bản **cơ bản**: mới có lệnh `build`. Các lệnh khác của `GUIDE.md` §14 (`theme ...`,
`inspect`, `validate`) và chế độ `--verbose` thuộc phần còn lại của Phase 9.

## Cài đặt

```sh
cargo install --path crates/mdcv-cli      # cài binary `mdcv`
cargo run -p mdcv-cli -- build deck.md --to pptx   # hoặc chạy không cần cài
```

`GUIDE.md` dùng tên lệnh `mdcraft`; dự án tên `mdcv` nên binary là `mdcv`.

## Ví dụ

```sh
mdcv build deck.md --to html                      # → deck.html (một file)
mdcv build deck.md --to html --assets -o dist     # → dist/presentation.html + assets/
mdcv build deck.md --to pptx --theme corporate    # → deck.pptx
mdcv build note.md --to docx                      # → note.docx
mdcv build deck.md --to pptx --slide-layout 1=section-divider --slide-layout 5=closing
mdcv build deck.md --to pptx --theme ./my-theme -o out/deck.pptx
```

## Tùy chọn của `build`

| Tùy chọn | Ý nghĩa |
|---|---|
| `--to html\|pptx\|docx` | Bắt buộc |
| `-o, --output` | File đầu ra; với `--assets` là thư mục (mặc định `dist`). Mặc định đặt cạnh file nguồn, đổi phần mở rộng |
| `--theme` | Tên hoặc đường dẫn theme; ưu tiên hơn key `theme` trong frontmatter |
| `--theme-dir` | Thư mục tìm theme bổ sung (lặp được) |
| `--asset-dir` | Thư mục tìm ảnh bổ sung (lặp được) |
| `--assets` | Chỉ HTML: tách file asset |
| `--layout` | Chỉ PPTX: layout cho mọi slide |
| `--slide-layout N=NAME` | Chỉ PPTX: layout cho slide `N` (lặp được) |
| `--page-breaks` | Chỉ DOCX: mỗi `---` sang trang mới |
| `--mmdc PATH` | Đường dẫn Mermaid CLI; mặc định tìm `mmdc` trên `PATH` |
| `--no-mermaid` | Không chạy `mmdc` |
| `-q, --quiet` | Chỉ in lỗi |

Mã thoát: `0` thành công, `1` build lỗi, `2` sai cú pháp lệnh. Cảnh báo và thông báo
in ra stderr. File nguồn không bao giờ bị ghi đè; các file đầu ra khác bị ghi đè.

## Theme

Thứ tự tìm: `--theme-dir`, `themes/` cạnh file Markdown, `themes/` trong thư mục hiện
tại, rồi theme nhúng sẵn trong binary (`default`, `corporate`, `minimal`, `dark`,
`editorial`, `startup`). Theme không có `layouts.yaml` dùng layout của `default`.
`layouts.yaml` có thể bắt đầu từ bộ khác bằng `extends: <tên>` và chỉ ghi các layout
muốn thay (thay cả layout, không trộn từng vùng).

## Mermaid

| | Có `mmdc` | Không có `mmdc` | `--no-mermaid` |
|---|---|---|---|
| HTML | SVG render sẵn | Cảnh báo, trình duyệt render bằng Mermaid từ CDN | Trình duyệt render từ CDN |
| PPTX, DOCX | Ảnh PNG | **Lỗi** (kèm gợi ý) | Bỏ sơ đồ, có cảnh báo |

Nếu truyền `--mmdc` mà không chạy được thì luôn là lỗi. Cache sơ đồ nằm ở
`$XDG_CACHE_HOME/mdcv/mermaid`, `%LOCALAPPDATA%\mdcv\mermaid` hoặc
`~/.cache/mdcv/mermaid`.

## Giới hạn

- `--layout` và `--slide-layout` chỉ áp dụng cho PPTX. Trong Markdown, dùng cú pháp ở
  [regions.md](regions.md) cho cả hai output.
- Chưa tùy chỉnh được theme, scale hay timeout của Mermaid qua dòng lệnh.
- Chưa có cấu hình dự án.

## Ghi chú thuyết trình

`--no-notes` bỏ mọi khối `::: notes` khỏi output.
