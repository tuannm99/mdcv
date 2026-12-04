# Mermaid

Khối ```` ```mermaid ```` được render bằng Mermaid CLI thật (`mmdc`), không tự viết
parser ([ADR-0004](adr/0004-mermaid-rendering-backend.md)).

## Cài đặt

```sh
npm install -g @mermaid-js/mermaid-cli
mdcv version        # cho biết mmdc tìm được
```

mdcv không tự cài. CI dùng phiên bản 12.2.0. Trên Ubuntu mới, sandbox của Chromium có
thể bị AppArmor chặn (xem `.github/workflows/ci.yml`).

## Kết quả

| | Có `mmdc` | Không có |
|---|---|---|
| HTML | SVG nhúng sẵn, không cần JavaScript | trình duyệt render bằng Mermaid 11.4.1 từ CDN, có cảnh báo |
| PPTX, DOCX | PNG nền trong suốt | lỗi; `--no-mermaid` để bỏ sơ đồ kèm cảnh báo |

Phiên bản render trên CDN có thể khác `mmdc` trên máy.

## Cấu hình qua theme

```yaml
elements:
  mermaid:
    theme: neutral          # default, neutral, dark, forest, base
    background: transparent
    scale: 3
    width: 1600
    height: 1200
```

Theme tối tự dùng `dark` nếu không chỉ định. Cấu hình này áp cho lần chạy `mmdc`;
phần render trên CDN chỉ theo sáng/tối.

## Cache

Khoá gồm mã nguồn, cấu hình, phiên bản `mmdc` và định dạng. Nằm ở
`$XDG_CACHE_HOME/mdcv/mermaid`, `%LOCALAPPDATA%\mdcv\mermaid` hoặc
`~/.cache/mdcv/mermaid`; không tự dọn.

## Lỗi và giới hạn

- Sơ đồ sai cú pháp: build lỗi, kèm thông báo của Mermaid. Timeout 30 giây.
- Màu sơ đồ không lấy đúng bảng màu theme; chưa nhận file cấu hình Mermaid tuỳ ý
  (`themeVariables`).
- Chưa đặt được tiêu đề hay kích thước riêng cho từng sơ đồ.
