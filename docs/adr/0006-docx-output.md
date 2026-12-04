# ADR-0006: Xuất Markdown ra DOCX

Trạng thái: Đã chấp nhận
Ngày: 2026-12-04

## Bối cảnh

Cần thêm `.docx` làm output thứ ba, cạnh HTML và PPTX. `GUIDE.md` không có DOCX, nên
đây là **mở rộng phạm vi** so với kế hoạch gốc.

ADR này chỉ bàn chiều Markdown → DOCX. Chiều ngược lại (DOCX → Markdown) là bài toán
khác (đọc và suy diễn cấu trúc), nếu cần sẽ làm ADR riêng.

## Quyết định đề xuất

1. Tạo crate `mdcv-render-docx`, tiêu thụ cùng Document IR, theme và asset pipeline.
2. **Tự sinh WordprocessingML**, dùng chung tầng OOXML với PPTX: tách
   `mdcv-render-pptx/src/ooxml/` (package, relationship, content types, XML, đơn vị,
   lọc URI) và phần chuẩn bị media thành crate `mdcv-ooxml`.
3. DOCX là **tài liệu chảy liên tục**, không phải slide.

## Các phương án

| | Tự sinh (đề xuất) | `docx-rs` 0.4.22 |
|---|---|---|
| Độ trưởng thành | Code của mình, phải tự kiểm chứng bằng Word | Tốt: MIT, khoảng 4,1 triệu lượt tải, cập nhật 2026-07 |
| Alt text cho ảnh | Làm được | `wp:docPr` chỉ ghi `id`, `name` |
| SVG gốc kèm PNG dự phòng | Dùng lại cách của PPTX | Không thấy hỗ trợ `svgBlip` |
| Dependency | Dùng lại `zip` 9, `quick-xml` 0.42 | Thêm `zip` 8, `quick-xml` 0.41, `serde_json` |
| Output ổn định theo byte | Đã đạt ở PPTX | ID sinh từ bộ đếm toàn cục/thread-local; chưa kiểm chứng |
| Khối lượng | Nhiều hơn: `styles.xml`, `numbering.xml`, bảng, section | Ít hơn |

Nhận xét về `docx-rs` dựa trên đọc mã nguồn bản 0.4.22, chưa chạy thử.

Lý do chọn tự sinh: tầng package đã có và đã mở được trong PowerPoint; phần khó (ảnh,
SVG, Mermaid, bảo mật) dùng lại được; giữ được alt text. Nếu ưu tiên ra nhanh hơn
alt text và SVG thì `docx-rs` là lựa chọn hợp lý.

Khác với ADR-0003 (PPTX), ở đây **có** một thư viện đủ tin cậy, nên quyết định này là
đánh đổi chứ không phải bắt buộc.

## Ánh xạ IR → Word

| IR | Word |
|---|---|
| `title` trong frontmatter | Thuộc tính tài liệu |
| Heading 1–6 | Style `Heading1`–`Heading6` (hiện trong Navigation pane) |
| Paragraph, inline style, link | Run; hyperlink external với cùng bộ lọc scheme của PPTX |
| List | Numbering native trong `numbering.xml` |
| Table | `w:tbl`, lặp lại hàng header khi qua trang |
| Code block, blockquote | Style `Code`, `Quote` |
| Ảnh, Mermaid | Inline drawing; giữ tỉ lệ, không rộng quá vùng chữ; title thành caption |
| Ranh giới slide (`---`) | Mặc định không làm gì; tùy chọn ngắt trang |

Theme: màu và font ghi vào `theme1.xml` và `styles.xml`; cỡ chữ, khoảng cách lấy từ
`typography`, `spacing`. `slide.*` và `mdcv-layout` **không** áp dụng. Khổ giấy mặc
định A4, lề 2,54 cm.

## Hệ quả

- Phải refactor `mdcv-render-pptx` trước (tách `mdcv-ooxml`), giữ nguyên output; test
  hiện có bảo vệ việc này.
- CLI thêm `--to docx`.
- Cần kiểm tra thủ công bằng Microsoft Word; test cấu trúc không đủ.

## Chia bước

| Bước | Nội dung |
|---|---|
| D.1 | Tách `mdcv-ooxml`, output PPTX không đổi |
| D.2 | Package DOCX, styles, text, list, link; `--to docx` |
| D.3 | Table, code, blockquote |
| D.4 | Ảnh và Mermaid |

## Đã quyết (2026-12-04)

Duyệt theo đề xuất: Markdown → DOCX; tự sinh OOXML dùng chung với PPTX; `---` mặc định
không ngắt trang (`--page-breaks` để bật); khổ A4, chưa đưa vào theme.

## Điều chỉnh khi triển khai

Cỡ chữ và khoảng cách của theme tính cho slide, nên được co theo tỉ lệ để body là
11 pt. Chi tiết khác: [docs/docx-renderer.md](../docx-renderer.md).
