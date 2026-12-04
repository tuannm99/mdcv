# Checklist trước khi phát hành

Đối chiếu `GUIDE.md` §21. LibreOffice trong CI mở được PPTX và DOCX, nhưng **không thay
thế** Microsoft Office.

## Kiểm tra thủ công

Tạo file mẫu:

```sh
mdcv build examples/visual/deck.md --to pptx -o target/review/deck.pptx --no-mermaid
mdcv build examples/visual/deck.md --to docx -o target/review/deck.docx --no-mermaid
mdcv build examples/technical/architecture.md --to pptx -o target/review/architecture.pptx
mdcv build examples/technical/architecture.md --to pptx --theme dark -o target/review/dark.pptx
mdcv build examples/technical/architecture.md --to docx --theme dark -o target/review/dark.docx
mdcv build examples/custom-brand/deck.md --to pptx -o target/review/brand.pptx
mdcv build examples/custom-brand/deck.md --to docx -o target/review/brand.docx
```

PowerPoint:

- [ ] Mọi file mở được, không có hộp thoại repair.
- [ ] Slide màu nền tối (slide cuối của `deck.pptx`) đọc được, đổi theme vẫn ổn.
- [ ] `brand.pptx`: ảnh nền, viền, đổ bóng đúng.
- [ ] File build với `--split-overflow` tách hợp lý, không còn tràn.
- [ ] Text và bảng sửa được; link bấm được.
- [ ] Ảnh, ảnh SVG, sơ đồ rõ nét, đúng tỉ lệ; ảnh `cover` được cắt đúng.
- [ ] Notes page hiện đúng ghi chú.
- [ ] Số slide tự cập nhật khi đổi thứ tự; footer và logo đúng chỗ.
- [ ] Theme tối đọc được.
- [ ] Đổi theme màu trong PowerPoint thì chữ đổi theo.

Word:

- [ ] Theme có font TTF đi kèm: máy không cài font vẫn hiện đúng, không báo lỗi.
- [ ] Mở được; mục lục tự động nhận heading.
- [ ] Footnote, header, footer, số trang, logo đúng.
- [ ] Theme tối: nền trang hiện trên màn hình.

Trình duyệt:

- [ ] Chế độ trình chiếu và phím `n`.
- [ ] In ra PDF.

## Trạng thái theo GUIDE §21

| Mục | Trạng thái |
|---|---|
| Parser, IR, theme, kế thừa, layout, ảnh, Mermaid, cache, lỗi | Có test tự động |
| PPTX mở đúng trong PowerPoint (6, 7) | **Chờ kiểm tra thủ công**; người dùng mới xác nhận phần text và layout |
| Theme riêng không cần sửa Rust | Có test và ví dụ |
| Font và asset riêng | Font nhúng vào HTML và DOCX, chưa vào PPTX |

## Giới hạn đã biết

- Directive đổi style của một thành phần: chưa làm.
- Bo góc, và đổ bóng khối code trong DOCX: chưa làm.
- Nhúng font vào PPTX: không làm (DOCX nhúng TTF; chưa kiểm tra bằng Word).
- Tràn nội dung trong PPTX chỉ ước lượng; chỉ tách slide khi có `--split-overflow`.
