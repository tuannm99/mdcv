# mdcv

Chuyển Markdown thành bài trình chiếu **HTML**, **PowerPoint** (`.pptx`, sửa được) hoặc
tài liệu **Word** (`.docx`), cùng một theme. Viết bằng Rust.

## Cài đặt

Cần Rust (stable). Từ thư mục dự án:

```sh
cargo install --path crates/mdcv-cli
```

Sơ đồ Mermaid cần thêm [Mermaid CLI](https://github.com/mermaid-js/mermaid-cli) (đã
thử với 12.2.0); nó kéo theo Node.js và Chromium, mdcv không tự cài:

```sh
npm install -g @mermaid-js/mermaid-cli
```

Không có `mmdc`: HTML render sơ đồ trong trình duyệt (tải Mermaid từ CDN); PPTX và DOCX
báo lỗi, hoặc bỏ sơ đồ nếu truyền `--no-mermaid`.

## Dùng nhanh

```sh
cd examples/technical
mdcv build architecture.md --to html     # → architecture.html
mdcv build architecture.md --to pptx     # → architecture.pptx
mdcv build architecture.md --to docx     # → architecture.docx
```

Mọi tùy chọn: [docs/cli.md](docs/cli.md).

## Viết Markdown

```markdown
---
title: Tiêu đề
theme: corporate
---

# Slide đầu

Đoạn văn, **đậm**, *nghiêng*, `code`, [link](https://example.com).

![Mô tả ảnh](./assets/anh.png "Chú thích")

---

# Slide hai

::: layout two-columns

::: left
- Danh sách
:::

::: right
| Bảng | Số |
|------|---:|
| A    |  1 |
:::
```

- `---` ngăn slide. Trong DOCX nội dung chảy liên tục (`--page-breaks` để sang trang).
- `::: layout` và `::: <vùng>`: [docs/regions.md](docs/regions.md).
- Ảnh PNG, JPEG, GIF, WebP, SVG; đường dẫn tính từ file Markdown. Không tải ảnh từ mạng.
- Khối code ` ```mermaid ` thành sơ đồ.
- Ảnh có tuỳ chọn (`::: image`), ghi chú thuyết trình (`::: notes`), `header`,
  `footer`, `slide_numbers`: xem [docs/regions.md](docs/regions.md).
- Footnote `[^1]`: HTML liệt kê cuối slide, PPTX đặt cuối vùng nội dung, DOCX dùng
  footnote thật của Word.
- Chưa hỗ trợ gạch ngang và task list: chúng hiện ra như chữ thường.

Lệnh khác: `mdcv validate`, `mdcv inspect`, `mdcv theme list|inspect|validate|create`,
`mdcv version`. Xem [docs/cli.md](docs/cli.md).

## Theme

Theme nhúng sẵn: [`default`](themes/default/), [`corporate`](themes/corporate/),
[`minimal`](themes/minimal/), [`dark`](themes/dark/), [`editorial`](themes/editorial/),
[`startup`](themes/startup/); mỗi thư mục có ảnh xem trước. Theme riêng là một thư mục chứa `theme.yaml`,
chỉ cần ghi phần muốn đổi:

```yaml
# themes/cong-ty/theme.yaml
name: cong-ty
extends: default
colors:
  primary: "#7C3AED"
fonts:
  heading:
    family: "Georgia"
    fallback: ["serif"]
    weight: bold
```

```sh
mdcv build deck.md --to pptx --theme cong-ty
```

`mdcv` tìm theme trong `themes/` cạnh file Markdown và trong thư mục hiện tại. Font
không được nhúng vào file: máy mở file cần có font đó.

## Giới hạn chính

- Chưa chỉnh được kích thước, cắt ảnh; chưa có số slide, header, footer, ghi chú
  thuyết trình.
- PPTX và DOCX chưa tô màu cú pháp code.
- Chiều cao nội dung trong PPTX chỉ được ước lượng; xem cảnh báo tràn.
- Sơ đồ Mermaid chỉ đổi giữa bộ màu sáng và tối, chưa lấy đúng màu của theme.

## Tài liệu

| | |
|---|---|
| [docs/cli.md](docs/cli.md) | Lệnh và tùy chọn |
| [docs/regions.md](docs/regions.md) | Layout và vùng nội dung |
| [docs/pptx-renderer.md](docs/pptx-renderer.md) | PowerPoint |
| [docs/docx-renderer.md](docs/docx-renderer.md) | Word |
| [ARCHITECTURE.md](ARCHITECTURE.md), [docs/adr/](docs/adr/) | Kiến trúc và quyết định |
| [ROADMAP.md](ROADMAP.md) | Tiến độ |

## Phát triển

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/smoke-mermaid.sh    # cần mmdc
```

## Giấy phép

Apache-2.0, xem [LICENSE](LICENSE).
