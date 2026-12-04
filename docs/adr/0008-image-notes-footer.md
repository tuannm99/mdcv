# ADR-0008: Directive ảnh, ghi chú thuyết trình, số slide, header và footer

Trạng thái: Đã triển khai theo đề xuất, **chờ người dùng duyệt**
Ngày: 2026-12-04

## Bối cảnh

`GUIDE.md` §10.5 yêu cầu định nghĩa cú pháp cho kích thước và cách trình bày ảnh; §9 và
§13.1 yêu cầu ghi chú thuyết trình, số slide, header và footer. ADR-0007 đã để dành
tên `image` và `notes`. Người dùng yêu cầu làm tiếp đến hết roadmap rồi duyệt một lượt,
nên các quyết định dưới đây được triển khai trước khi duyệt.

## `::: image`

```markdown
::: image
src: ./assets/architecture.png
width: 80%
align: center
fit: contain
caption: System Architecture
:::
```

Thân khối là YAML, không phải Markdown. Có thể đặt trong một vùng (`::: left`).

| Khoá | Giá trị | Mặc định |
|---|---|---|
| `src` | đường dẫn, bắt buộc | |
| `alt` | chữ thay thế | rỗng |
| `caption` | chú thích dưới ảnh | không có |
| `width` | `1%`–`100%` bề rộng chỗ chứa | kích thước tự nhiên, thu nhỏ nếu cần |
| `align` | `left`, `center`, `right` | theo vùng hoặc định dạng |
| `fit` | `contain`, `cover` | `contain` |
| `ratio` | `rộng:cao`, chỉ dùng và bắt buộc với `cover` | |

- `contain` giữ nguyên toàn bộ ảnh. `cover` lấp đầy khung có tỉ lệ `ratio`, cắt đều hai
  bên phần thừa. Cắt bằng thuộc tính của định dạng, file ảnh nhúng vẫn đầy đủ.
- Chiều cao suy ra từ `width` và tỉ lệ; không có khoá `height` vì HTML và DOCX không có
  chiều cao vùng cố định để tính phần trăm.
- `width` được phép phóng to ảnh vì đó là ý người viết. PPTX vẫn thu nhỏ nếu vùng không
  đủ cao.
- Khoá lạ, giá trị sai, thiếu `src`, khối không đóng: **lỗi** kèm số dòng.

## `::: notes`

Thân là Markdown, trở thành ghi chú của slide hiện tại. Nhiều khối trên một slide được
nối lại. Không đặt trong vùng và không chứa directive khác.

| Định dạng | Kết quả |
|---|---|
| PPTX | Notes page của PowerPoint: chữ, danh sách, code. Ảnh, bảng, sơ đồ: cảnh báo |
| HTML | Ẩn; phím `n` để hiện. **Ghi chú vẫn nằm trong mã nguồn file** |
| DOCX | Không có khái niệm tương ứng: cảnh báo, không đưa vào tài liệu |

`mdcv build --no-notes` bỏ ghi chú khỏi mọi output, dùng khi gửi file cho người khác.

## Số slide, header, footer

```yaml
---
header: Nội bộ
footer: Công ty ABC
slide_numbers: false
---
```

- Số slide bật hay tắt theo `elements.page_number` của theme; `slide_numbers` trong
  frontmatter ghi đè. Trước ADR này theme khai báo nhưng renderer không dùng.
- PPTX: placeholder số slide và footer thật, số là field tự cập nhật. PowerPoint không
  có header trên slide: `header` gây cảnh báo.
- DOCX: header và footer của trang, số là **số trang**.
- HTML: lặp trên từng slide.

## Phương án không chọn

- Ghi tuỳ chọn ảnh trong cú pháp `![]()` (`{width=80%}`): không thuộc CommonMark và
  khác `GUIDE.md` §10.5.
- Đưa ghi chú vào DOCX như văn bản thường: dễ lộ ghi chú cho người đọc.

## Chưa làm

Màu nền theo slide, callout, màu tuỳ biến và tuỳ chỉnh component bằng directive
(`GUIDE.md` §9 liệt kê dạng "may configure").
