# Ảnh và asset

Dùng chung cho mọi renderer (`mdcv-assets`).

## Tìm file

Tương đối với thư mục file Markdown, rồi tới từng `--asset-dir` theo thứ tự. File phải
nằm trong thư mục gốc đã tìm thấy nó: `..` hoặc symlink thoát ra ngoài là lỗi. Ảnh
`https://` chỉ được tải khi bật `--allow-remote-images`
([ADR-0010](adr/0010-project-config-remote-images.md)); mặc định mdcv không tải gì. Thiếu ảnh hoặc ảnh hỏng là lỗi.

## Định dạng

Nhận diện theo nội dung file, không theo phần mở rộng.

| Định dạng | HTML | PPTX, DOCX |
|---|---|---|
| PNG, JPEG | nguyên file | nguyên file |
| GIF | nguyên file (còn động) | khung đầu, đổi sang PNG |
| WebP | nguyên file | đổi sang PNG |
| SVG | nguyên file | SVG kèm PNG dự phòng |

PNG dự phòng của SVG dùng font trên máy build.

## Trong output

- HTML một file: data URI. `--assets`: chép vào `assets/images/`.
- PPTX, DOCX: nhúng trong package; file không phụ thuộc đường dẫn nguồn.
- Ảnh trùng nội dung chỉ lưu một lần. Giữ tỉ lệ; `cover` cắt bằng thuộc tính của định
  dạng.

## Giới hạn

50 MiB và 100 megapixel mỗi ảnh. Chưa nén hay giảm độ phân giải ảnh lớn. Định dạng
khác (BMP, TIFF, AVIF) không hỗ trợ.
