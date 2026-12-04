# Theme `minimal`

Gần như đơn sắc, code nền sáng.

![Xem trước bản HTML](preview.png)

- Font: Helvetica, Consolas. Font không được nhúng; máy thiếu font sẽ thay bằng font khác.
- Layout: Thu hẹp `title-content`, `section-divider`.

```sh
mdcv build examples/themes/preview.md --to pptx --theme minimal
```

Tạo theme riêng dựa trên theme này: thêm `extends: minimal` vào `theme.yaml` mới và chỉ
ghi phần muốn đổi.
