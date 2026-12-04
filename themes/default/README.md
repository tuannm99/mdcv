# Theme `default`

Trung tính: chữ xanh đậm trên nền trắng.

![Xem trước bản HTML](preview.png)

- Font: Arial, Consolas. Font không được nhúng; máy thiếu font sẽ thay bằng font khác.
- Layout: Cả 12 layout gốc.

```sh
mdcv build examples/themes/preview.md --to pptx --theme default
```

Tạo theme riêng dựa trên theme này: thêm `extends: default` vào `theme.yaml` mới và chỉ
ghi phần muốn đổi.
