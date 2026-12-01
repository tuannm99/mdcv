# ADR-0002: Serialization YAML — serde_norway

Trạng thái: Đã chấp nhận
Ngày: 2026-12-01

## Bối cảnh

Theme, layout, và cấu hình project đều là YAML khai báo (GUIDE.md §7). Lựa chọn hiển
nhiên, `serde_yaml`, đã bị chính tác giả deprecate và archive từ tháng 3/2024;
dependency `unsafe-libyaml` của nó bị RustSec gắn cờ không còn bảo trì
(RUSTSEC-2024-0320 / RUSTSEC-2024-0449). Nghiên cứu đầy đủ ở
`docs/research/phase-0-dependency-research.md` §3.

## Quyết định

Dùng **serde_norway** cho toàn bộ việc (de)serialize YAML (file theme, file layout,
cấu hình project).

## Lý do

- RustSec khuyến nghị rõ ràng serde_norway là bản kế thừa đang được bảo trì, đi kèm
  `unsafe-libyaml-norway`.
- API tương thích với `serde_yaml` (đổi tên là dùng được ngay), giảm thiểu rủi ro khi
  migrate, đồng thời giữ được sự tiện lợi của `Value`/`Mapping` mà theme loader cần
  cho việc validate schema và resolve inheritance (GUIDE §7.2).
- Các lựa chọn khác đã xem xét và loại bỏ: `serde_yaml_ng` (được dùng rộng rãi nhưng
  không được RustSec khuyến nghị chính thức), `serde_yml` (có advisory lỗ hổng riêng,
  RUSTSEC-2025-0068, và bản thân nó cũng đã bị archive — không dùng), `serde-saphyr`
  (thuần Rust, không phụ thuộc libyaml, nhưng API khác hoàn toàn, không có
  `Value`/`Mapping` — cần viết lại thật sự, không phải chỉ thay thế).

## Hệ quả

- Theme loader, validator, và inheritance resolver của `mdcv-theme` phụ thuộc
  trực tiếp vào `serde_norway`; không bọc thêm một lớp trừu tượng nào khác, đúng tinh
  thần "tránh trừu tượng hóa không cần thiết" của GUIDE.
- Nếu `serde_norway` ngừng phát triển hoặc có advisory lỗ hổng, đường thoát đã ghi
  nhận là `serde-saphyr` (thuần Rust), với cái giá phải viết lại phần code đang dùng
  kiểu `Value` sang deserialize có kiểu dữ liệu rõ ràng.
