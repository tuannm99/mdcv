# Hệ thống theme

Theme là thư mục chứa `theme.yaml`, tuỳ chọn thêm `layouts.yaml`. Không cần viết Rust.

## Cấu trúc `theme.yaml`

Ví dụ đầy đủ nhất là [themes/default/theme.yaml](../themes/default/theme.yaml).

| Khoá | Nội dung | Đơn vị |
|---|---|---|
| `name`, `version` | tên; phiên bản schema, hiện là `1` | |
| `extends` | theme cha | |
| `colors` | `primary`, `secondary`, `background`, `surface`, `text`, `muted`, `accent`, `border`, `code_background` | `#RRGGBB` hoặc `#RRGGBBAA` |
| `fonts` | `heading`, `body`, `code`: `family`, `fallback`, `weight`, `files` | |
| `typography` | `h1`, `h2`, `h3`, `body`: `size`, `weight`, `line_height` | point; `line_height` là bội số |
| `spacing` | `paragraph`, `heading`, `section` | point |
| `slide` | `width`, `height`, `padding`, `background` | inch |
| `elements` | `page_number` (`enabled`, `color`), `logo` (`position`, `height`) | inch |
| `assets` | `logo` | đường dẫn trong thư mục theme |

Các khoá khác trong `elements` và `assets` được chấp nhận nhưng **chưa renderer nào dùng**
(ví dụ `elements.bullet`). Viền, đổ bóng và style riêng cho từng component (`GUIDE.md`
§7.2) chưa hỗ trợ.

## Kế thừa

Theme con chỉ ghi phần muốn đổi; các trường được trộn từng cái một. Chuỗi kế thừa dài
tuỳ ý, vòng lặp là lỗi. Đổi `family` của một font thì `files` của theme cha bị bỏ.
`layouts.yaml` cũng có `extends`, nhưng thay cả layout: xem
[layout-system.md](layout-system.md).

## Kiểm tra

```sh
mdcv theme validate ./themes/acme   # lỗi schema, thiếu file, tương phản thấp, vùng chồng nhau
mdcv theme inspect acme             # giá trị sau kế thừa
```

## Theme tối

Theme được coi là tối khi chữ sáng dễ đọc hơn chữ tối trên `colors.background`. Khi đó
PPTX và DOCX đảo slot màu, DOCX tô nền trang và Mermaid dùng bộ màu tối.

## Giới hạn

- `slide.background` và `colors.background` nên giống nhau.
- Chỉ nền một màu; chưa có ảnh nền hay gradient.

## Viền, đổ bóng, ảnh nền

```yaml
assets:
  background: assets/background.png   # sau mọi slide; cắt cho khít, không kéo méo
elements:
  image:                              # ảnh và sơ đồ
    border: {color: "#0F766E", width: 1.5}   # width tính bằng point, tối đa 12
    shadow: true
  code_block:
    border: {color: "#B45309", width: 2}
    shadow: true
  table:                              # bảng chỉ có viền
    border: {color: "#0F766E", width: 1}
```

DOCX không có ảnh nền sau trang và không đổ bóng khối code: có cảnh báo. Slide dùng
`::: background` không hiện ảnh nền. Ảnh nền không làm đổi màu chữ, nên người làm theme
phải tự giữ chữ đọc được. Khoá lạ trong ba mục trên là lỗi. Ví dụ:
[examples/custom-brand](../examples/custom-brand/themes/acme/theme.yaml).
