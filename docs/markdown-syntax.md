# Cú pháp Markdown

CommonMark cộng bảng, footnote và frontmatter YAML.

## Ví dụ đầy đủ

````markdown
---
title: Kiến trúc backend
theme: corporate
header: Nội bộ
footer: Công ty ABC
slide_numbers: true
---

# Tổng quan

Đoạn văn có **đậm**, *nghiêng*, `code` và [link](https://example.com).[^nguon]

1. Một
2. Hai
    - lồng nhau

> Trích dẫn

| Dịch vụ | Lỗi |
|---------|----:|
| Gateway |   3 |

![Sơ đồ](./assets/system.png "Chú thích")

[^nguon]: Báo cáo nội bộ.

::: notes
Nhắc số liệu quý trước.
:::

---

::: layout two-columns

# Luồng xử lý

::: left
```mermaid
flowchart TD
    A[Client] --> B[Gateway]
```
:::

::: right
::: image
src: ./assets/infrastructure.png
width: 90%
caption: Hạ tầng
:::
:::
````

## Frontmatter

| Key | Ý nghĩa |
|---|---|
| `title` | tên tài liệu (metadata của file, tiêu đề trang HTML) |
| `theme` | tên hoặc đường dẫn theme; đường dẫn bắt đầu bằng `.` tính từ file Markdown |
| `header`, `footer` | chữ lặp ở mỗi trang hoặc slide |
| `slide_numbers` | `true`/`false`, ghi đè theme |

Key khác được giữ lại nhưng không dùng.

## Chia slide

`---` ở cấp ngoài cùng chia slide. Không có `---` thì cả tài liệu là một slide. DOCX
chảy liên tục, `--page-breaks` biến mỗi `---` thành ngắt trang.

## Directive

Dòng directive bắt đầu ở cột 0. Chi tiết: [regions.md](regions.md).

| Cú pháp | Việc làm |
|---|---|
| `::: layout <tên>` | chọn layout cho slide |
| `::: <vùng>` ... `:::` | đưa nội dung vào vùng |
| `::: image` ... `:::` | ảnh có kích thước, căn lề, cắt, chú thích |
| `::: notes` ... `:::` | ghi chú thuyết trình |
| `::: background #RRGGBB` | màu nền slide |

Callout dùng cú pháp GitHub: `> [!NOTE]`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION`.

## Ảnh

`![alt](đường-dẫn "chú thích")`. Xem [asset-pipeline.md](asset-pipeline.md).

## Chưa hỗ trợ

- Gạch ngang `~~x~~` và task list `- [ ]`: hiện ra như chữ thường.
- HTML nhúng: giữ như **chữ**, không được thực thi.
- Directive đổi màu chữ hay style của một thành phần.
- Công thức toán, định nghĩa thuật ngữ.
