# Theme `dark`

Nền tối, chữ sáng.

![Xem trước bản HTML](preview.png)

- Font: Arial, Consolas. Font không được nhúng; máy thiếu font sẽ thay bằng font khác.
- Layout: Giống `default`.

Sơ đồ Mermaid dùng bộ màu tối. Trong Word, nền trang tối hiện trên màn hình; khi in,
Word mặc định bỏ nền, nên chữ sáng sẽ khó đọc: bật in màu nền, hoặc dùng theme khác.

```sh
mdcv build examples/themes/preview.md --to pptx --theme dark
```

Tạo theme riêng dựa trên theme này: thêm `extends: dark` vào `theme.yaml` mới và chỉ
ghi phần muốn đổi.
