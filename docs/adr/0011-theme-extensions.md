# ADR-0011: Mở rộng theme: layout kế thừa, thương hiệu, component, sơ đồ, font

Trạng thái: Đã triển khai theo đề xuất, **chờ người dùng duyệt**
Ngày: 2026-12-05

Ghi lại các quyết định đã triển khai mà trước đó chỉ mô tả trong tài liệu.

| Quyết định | Lý do | Cái giá |
|---|---|---|
| `layouts.yaml` có `extends`; layout cùng tên bị thay **cả khối** | Gộp từng vùng khó đoán kết quả | Đổi một toạ độ phải chép lại layout |
| Đường dẫn font, logo, ảnh nền phải nằm trong thư mục theme, tối đa 10 MiB | Theme tải về không đọc được file khác trên máy | Không dùng chung file giữa các theme |
| `elements.image`, `code_block`, `table` chỉ có viền và đổ bóng | Ba định dạng đều biểu diễn được gần giống nhau | Chưa có bo góc, style theo từng chỗ |
| Sơ đồ Mermaid mặc định dùng theme `base` tô theo màu theme | Sơ đồ ăn khớp tài liệu | Khác màu mặc định quen thuộc của Mermaid |
| Màu token code được chỉnh cho đủ 4,5:1 trên nền code | Một số màu có sẵn không đọc được | Màu không đúng nguyên bản bộ màu |
| `--split-overflow` phải bật tay | Ước lượng chiều cao có thể sai; không đổi số slide ngầm | Mặc định vẫn có slide tràn |
| Chỉ nhúng TTF vào DOCX; theo `OS/2.fsType` | Định dạng có chuẩn và kiểm chứng được bằng LibreOffice | PPTX vẫn cần máy có font |
| Ảnh chuẩn so sánh lấy từ CI, LibreOffice | Chạy được tự động | Không đại diện cho Microsoft Office |

Không làm nhúng font vào PPTX: PowerPoint dùng định dạng EOT, ở đây không có công cụ
nào kiểm chứng được, mà file hỏng thì PowerPoint đòi sửa cả bài.
