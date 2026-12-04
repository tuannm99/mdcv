# Đóng góp

## Yêu cầu

Rust stable. Tuỳ chọn: Node.js và `mmdc` (sơ đồ), LibreOffice, poppler-utils và
ImageMagick (kiểm tra hình ảnh).

## Trước khi mở PR

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
scripts/smoke-mermaid.sh              # nếu đụng đến Mermaid
```

CI chạy thêm kiểm tra hình ảnh ([docs/visual-testing.md](docs/visual-testing.md)).

## Quy tắc

- `GUIDE.md` là yêu cầu gốc, `ROADMAP.md` là tiến độ.
- **Không bỏ nội dung âm thầm:** thứ không render được phải sinh cảnh báo hoặc lỗi.
- Không giả lập tính năng; ghi rõ giới hạn.
- Quyết định kiến trúc ghi thành ADR trong `docs/adr/`.
- Giữ dependency tối thiểu; renderer không phụ thuộc lẫn nhau.
- Theme có sẵn không chứa thương hiệu của bên thứ ba.
- Cập nhật tài liệu cùng thay đổi.

## Bản đồ mã nguồn

[ARCHITECTURE.md](ARCHITECTURE.md), mục "Trạng thái hiện tại".

## Phát hành

1. Đổi `version` trong `Cargo.toml`, cập nhật `CHANGELOG.md`, merge vào `master`.
2. Tạo tag `vX.Y.Z` và push. Workflow `release.yml` build binary Linux, macOS, Windows
   và tạo **bản nháp** GitHub Release.
3. Kiểm tra bản nháp rồi mới publish.
