# Kiểm tra hình ảnh

`scripts/visual.sh` render các tài liệu mẫu ra PPTX và DOCX, mở bằng LibreOffice, kiểm
tra số trang và chữ trong PDF, rồi so ảnh từng trang với `examples/visual/expected/`.
Job CI "visual validation (LibreOffice)" chạy script này trên `ubuntu-24.04`.

Cần: `soffice`, `pdfinfo`, `pdftotext`, `pdftoppm`, ImageMagick (`compare`, `identify`).

## Khi job thất bại

Tải artifact `visual` của lần chạy: `pages/` là ảnh mới, `diff/` đánh dấu chỗ khác. Nếu
thay đổi là cố ý, chép `pages/*.png` vào `examples/visual/expected/` và commit.

Ảnh chuẩn **phải lấy từ CI**: font và phiên bản LibreOffice khác trên máy khác sẽ cho
ảnh khác. Khi image của GitHub đổi phiên bản LibreOffice, có thể phải cập nhật ảnh.

## Phát hiện được và không

- Được: file không mở được, mất trang hoặc chữ, ghi chú lọt lên slide, bố cục đổi ngoài
  ý muốn.
- Không: PowerPoint và Word hiển thị khác LibreOffice. Script này **không thay thế**
  việc mở file bằng Microsoft Office.
- Sơ đồ Mermaid không nằm trong bộ so sánh (`--no-mermaid`), vì kết quả phụ thuộc font
  của trình duyệt.
- HTML không nằm trong bộ so sánh.
