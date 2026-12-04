# DOCX renderer

Quyết định: [ADR-0006](adr/0006-docx-output.md). Crate `mdcv-render-docx`, dùng chung
`mdcv-ooxml` với PPTX.

```sh
mdcv build tai-lieu.md --to docx                 # → tai-lieu.docx
mdcv build tai-lieu.md --to docx --page-breaks   # mỗi `---` sang trang mới
```

## Tiến độ

| Bước | Nội dung | Trạng thái |
|---|---|---|
| D.1 | Tách `mdcv-ooxml` | Xong; PPTX sinh ra giống từng byte với deck mẫu |
| D.2 | Package, styles, text, list, link, `--to docx` | Code + test xong |
| D.3 | Bảng, code, blockquote | Code + test xong |
| D.4 | Ảnh, SVG, Mermaid | Code + test xong |

**Chưa ai mở file bằng Microsoft Word.** Test chỉ kiểm tra cấu trúc, và máy build đã
đọc lại được bằng `python-docx`; cả hai không bảo đảm Word chấp nhận.

## Quyết định lúc triển khai

- **Cỡ chữ:** `typography` của theme tính cho slide (body 18 pt). Tài liệu giữ nguyên tỉ
  lệ nhưng co lại để body là 11 pt; khoảng cách co theo cùng tỉ lệ.
- **Style:** mọi định dạng nằm trong style có tên (`Heading 1`–`6`, `Quote`, `Code`,
  `Table Text`, `Caption`, `Inline Code`, `Hyperlink`), nên đổi được cả tài liệu ngay
  trong Word. Màu gắn với theme của tài liệu.
- **Heading** dùng màu `primary` như HTML (PPTX dùng màu chữ).
- **List** là numbering native; mỗi list đánh số có chuỗi số riêng, bắt đầu đúng số
  trong nguồn.
- **Ảnh** được nằm trong dòng chữ (khác PPTX). Ảnh giữ tỉ lệ, không phóng to, không
  rộng quá cột chữ, không cao quá 640 pt. Alt text được ghi vào ảnh.
- **Vùng `:::`** chảy theo thứ tự nguồn; `layout` và `mdcv-layout` không áp dụng.
- **Khổ giấy** A4 dọc, lề 2,54 cm.

## Kiểm tra bằng Word

Tạo file mẫu (cần `mmdc` cho sơ đồ, nếu không thì thêm `--no-mermaid`):

```sh
mdcv build target/docx-check/deck.md --to docx
```

- [ ] Mở không bị báo lỗi hay yêu cầu khôi phục, không ở Compatibility Mode.
- [ ] Navigation pane hiện đúng cây heading.
- [ ] List chấm và list số đúng; list bắt đầu từ 3 hiện 3, list sau đó bắt đầu lại từ 1.
- [ ] Bảng có header tô nền, canh cột đúng.
- [ ] Code block là một khối nền tối, chữ đọc được, giữ thụt lề.
- [ ] Quote có vạch trái.
- [ ] Ảnh PNG, SVG và sơ đồ Mermaid hiện đúng, không tràn lề.
- [ ] Link `https` bấm được.

## Giới hạn

- Chưa có mục lục, header, footer, số trang.
- Chưa cấu hình được khổ giấy, lề, cỡ chữ.
- Bảng: các cột rộng bằng nhau; chưa gộp ô.
- Code được tô màu theo ngôn ngữ của khối; màu được chỉnh để đủ tương phản với nền.
- Link nội bộ và đường dẫn tương đối chỉ giữ chữ (có cảnh báo).
- PNG dự phòng của SVG dùng font trên máy build.
- Chiều ngược lại (DOCX → Markdown) không thuộc phạm vi.

## Footnote

Footnote được tham chiếu thành footnote thật của Word (`word/footnotes.xml`, có
relationship riêng cho link và ảnh bên trong). Word chỉ cho một tham chiếu cho mỗi
footnote: lần nhắc sau là số viết nhỏ phía trên. Footnote không ai tham chiếu nằm
trong thân văn bản ở slide chứa định nghĩa.
