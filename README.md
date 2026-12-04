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

`mdcv` tìm theme trong `themes/` cạnh file Markdown và trong thư mục hiện tại. Theme
có thể kèm logo và file font ([docs/custom-branding.md](docs/custom-branding.md)); font
chỉ nhúng vào HTML.

## Giới hạn chính

- **Phần lớn tính năng chưa được kiểm tra bằng Microsoft PowerPoint và Word**; CI chỉ
  kiểm tra bằng LibreOffice.
- PPTX và DOCX chưa tô màu cú pháp code.
- Chiều cao nội dung trong PPTX chỉ được ước lượng; xem cảnh báo tràn.
- Sơ đồ Mermaid chọn được bộ màu qua theme, nhưng chưa lấy đúng bảng màu của theme.

## Tài liệu

| | |
|---|---|
| [docs/markdown-syntax.md](docs/markdown-syntax.md) | Cú pháp, ví dụ đầy đủ |
| [docs/regions.md](docs/regions.md) | Directive: layout, vùng, ảnh, ghi chú |
| [docs/cli.md](docs/cli.md) | Lệnh và tùy chọn |
| [docs/theme-system.md](docs/theme-system.md) | Theme |
| [docs/custom-branding.md](docs/custom-branding.md) | Thương hiệu riêng |
| [docs/font-management.md](docs/font-management.md) | Font |
| [docs/layout-system.md](docs/layout-system.md) | Layout |
| [docs/asset-pipeline.md](docs/asset-pipeline.md) | Ảnh |
| [docs/mermaid.md](docs/mermaid.md) | Sơ đồ |
| [docs/html-renderer.md](docs/html-renderer.md) | HTML |
| [docs/pptx-renderer.md](docs/pptx-renderer.md) | PowerPoint |
| [docs/docx-renderer.md](docs/docx-renderer.md) | Word |
| [docs/document-ir.md](docs/document-ir.md) | Document IR |
| [docs/performance.md](docs/performance.md) | Hiệu năng, giới hạn tài nguyên |
| [docs/visual-testing.md](docs/visual-testing.md) | Kiểm tra hình ảnh |
| [docs/release-checklist.md](docs/release-checklist.md) | Checklist phát hành, giới hạn đã biết |
| [ARCHITECTURE.md](ARCHITECTURE.md), [docs/adr/](docs/adr/) | Kiến trúc và quyết định |
| [ROADMAP.md](ROADMAP.md), [CONTRIBUTING.md](CONTRIBUTING.md) | Tiến độ, đóng góp |

## Phát triển

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/smoke-mermaid.sh    # cần mmdc
```

## Giấy phép

Apache-2.0, xem [LICENSE](LICENSE).
