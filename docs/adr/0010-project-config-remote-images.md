# ADR-0010: File cấu hình dự án và ảnh từ mạng

Trạng thái: Đã triển khai theo đề xuất, **chờ người dùng duyệt**
Ngày: 2026-12-05

## File cấu hình

`GUIDE.md` §11.4 đưa ví dụ cấu hình Mermaid cấp dự án.

```yaml
# mdcv.yaml
theme: corporate
theme_dirs: [themes]
asset_dirs: [shared/images]
remote_images: false
diagrams:
  mermaid:
    enabled: true
    theme: neutral
    scale: 3
```

```sh
mdcv build deck.md --to pptx --config mdcv.yaml
```

- Chỉ đọc khi truyền `--config`; **không tự tìm**. Build một thư mục lạ không được tự
  bật mạng hay đổi cách chạy chỉ vì thư mục đó có sẵn file.
- Không có khoá đặt đường dẫn `mmdc`: đó là chạy chương trình tuỳ ý.
- Đường dẫn tính từ thư mục chứa file cấu hình. Khoá lạ là lỗi.
- Ưu tiên theme: `--theme` > frontmatter > cấu hình > `default`. Thư mục thêm vào sau
  thư mục của dòng lệnh. Mermaid của cấu hình đè lên `elements.mermaid` của theme.
- Khác ví dụ trong `GUIDE.md`: không có `format`, `fallback_format` (do định dạng đầu
  ra quyết định), `max_width`, `max_height` (kích thước do layout quyết định).

## Ảnh từ mạng

Mặc định không tải. Bật bằng `--allow-remote-images` hoặc `remote_images: true`.

- Chỉ `https`, kể cả khi chuyển hướng; tối đa 5 lần chuyển hướng, 30 giây, 50 MiB.
- Dùng `curl` của hệ thống, bỏ qua `.curlrc`, thay vì thêm HTTP/TLS vào mdcv.
- Mỗi lần build tải lại; file lưu trong thư mục cache của người dùng. Output nhúng ảnh
  như ảnh cục bộ, kể cả HTML.
- **Rủi ro người bật chấp nhận:** tài liệu quyết định URL, gồm cả địa chỉ trong mạng
  nội bộ của máy build, và máy chủ ảnh biết có người build. Chỉ bật cho tài liệu tin
  cậy.
