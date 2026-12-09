# Changelog

## Chưa phát hành

- `build`, `validate`, `inspect` nhận thư mục: ghép các file `.md` thành một tài liệu theo
  `files:` trong config, link trong mục lục, hoặc tên file (ADR-0012).

## 0.1.0 (2026-12-05)

- Parser Markdown thành Document IR: bảng, footnote, frontmatter, slide, directive
  `layout`, vùng, `image`, `notes`.
- Output HTML, PPTX và DOCX; text, bảng sửa được trong Office; code được tô màu.
- Theme YAML có kế thừa; sáu theme nhúng sẵn; font và logo riêng.
- 12 layout; Mermaid qua `mmdc` có cache.
- CLI: `build`, `validate`, `inspect`, `theme`, `version`; file cấu hình `--config`.
- Màu nền theo slide, callout, `::: image`, ghi chú, header, footer, số slide.
- Theme: viền, đổ bóng, ảnh nền; sơ đồ theo màu theme; nhúng TTF vào DOCX.
- Tuỳ chọn `--split-overflow` và `--allow-remote-images`.

Binary Linux được liên kết tĩnh (musl).

Chưa được xác nhận bằng Microsoft PowerPoint và Word cho phần lớn tính năng; xem
`docs/release-checklist.md`.
