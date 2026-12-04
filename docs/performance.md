# Hiệu năng

```sh
cargo bench -p mdcv-cli
MMDC=/đường/dẫn/mmdc cargo bench -p mdcv-cli   # đo thêm Mermaid
```

Bench dùng `std` (không thêm dependency), in trung vị và giá trị lớn nhất của 20 lần
chạy trên một deck 50 slide sinh sẵn.

Số đo tham khảo ngày 2026-12-04, trên một máy WSL2:

| Bước | Trung vị |
|---|---|
| Parse Markdown thành IR | 0,36 ms |
| Resolve theme có theme cha | 0,08 ms |
| Resolve và đọc thông tin một ảnh | 0,05 ms |
| Render HTML | 32 ms |
| Render PPTX | 11 ms |
| Render DOCX | 4 ms |
| Render một sơ đồ Mermaid (chạy `mmdc`, một lần) | 1,6 s |
| Sơ đồ đã có trong cache bộ nhớ | 1 µs |

Thời gian build chủ yếu do `mmdc`. Cache trên đĩa giữ sơ đồ giữa các lần build. Parse
và IR được đo chung vì parser dựng IR trong cùng một lượt. Cache trên đĩa chưa được đo
riêng. Chưa có ngưỡng hồi quy hiệu năng trong CI.

## Giới hạn tài nguyên

| Thứ | Giới hạn |
|---|---|
| File Markdown | 10 MiB |
| Ảnh | 50 MiB và 100 megapixel |
| File font, logo của theme | 10 MiB |
| Độ sâu lồng nhau trong Markdown | 100 cấp |
| Một lần chạy `mmdc` | có timeout |

Cache sơ đồ trên đĩa **không tự dọn**.
