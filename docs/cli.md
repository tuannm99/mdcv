# CLI `mdcv`

| Lệnh | Việc làm |
|---|---|
| `mdcv build <file\|thư mục> --to <định dạng>` | Render ra HTML, PPTX hoặc DOCX; thư mục thì ghép các file `.md` thành một tài liệu |
| `mdcv validate <file>` | Render trong bộ nhớ và báo lỗi, cảnh báo; không ghi file. `--to` (mặc định `pptx`), `--strict` coi cảnh báo là lỗi |
| `mdcv inspect <file\|thư mục>` | Liệt kê slide, layout, vùng, ảnh, sơ đồ, ghi chú; thư mục thì in cả thứ tự file sẽ ghép |
| `mdcv theme list` | Theme nhúng sẵn và theme tìm thấy trên đĩa |
| `mdcv theme inspect <theme>` | Giá trị sau khi áp kế thừa, kèm layout và vùng |
| `mdcv theme validate <theme>` | Kiểm tra theme và layout; cảnh báo tương phản thấp, vùng chồng nhau |
| `mdcv theme create <tên>` | Tạo `themes/<tên>/` kế thừa `--extends` (mặc định `default`); `--dir` đổi thư mục |
| `mdcv version` | Phiên bản mdcv và `mmdc` sẽ dùng |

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
| `-v, --verbose` | In thêm theme, số slide, phiên bản `mmdc`, thời gian |
| `--no-notes` | Bỏ ghi chú thuyết trình khỏi output |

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
- Theme, scale của Mermaid đặt qua theme ([mermaid.md](mermaid.md)); timeout cố định.
- Chưa có cấu hình dự án.

## Ghép một thư mục

```sh
mdcv inspect docs                                   # xem thứ tự file sẽ ghép
mdcv build docs --to docx --page-breaks -o book.docx
```

Thứ tự: `files:` trong `--config`, nếu không có thì link trong `SUMMARY.md`/`README.md`/
`index.md`, nếu không có thì theo tên file (số so theo giá trị). Xem
[ADR-0012](adr/0012-merge-directory.md).

```yaml
# mdcv.yaml — đường dẫn tính từ file này
files:
  - docs/gioi-thieu.md
  - docs/cai-dat.md
```

## Cấu hình dự án và ảnh từ mạng

`--config mdcv.yaml` và `--allow-remote-images` dùng được với `build` và `validate`:
xem [ADR-0010](adr/0010-project-config-remote-images.md).

`--split-overflow` (chỉ PPTX): [pptx-renderer.md](pptx-renderer.md#tách-nội-dung-tràn).
