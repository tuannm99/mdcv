# Theme `editorial`

Nền kem, chữ có chân, màu đất nung.

![Xem trước bản HTML](preview.png)

- Font: Georgia, Consolas. Font không được nhúng; máy thiếu font sẽ thay bằng font khác.
- Layout: Căn trái riêng cho `title`, `title-content`.

```sh
mdcv build examples/themes/preview.md --to pptx --theme editorial
```

Tạo theme riêng dựa trên theme này: thêm `extends: editorial` vào `theme.yaml` mới và chỉ
ghi phần muốn đổi.
