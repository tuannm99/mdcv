# ADR-0009: Màu nền theo slide và callout

Trạng thái: Đã triển khai theo đề xuất, **chờ người dùng duyệt**
Ngày: 2026-12-05

## Bối cảnh

`GUIDE.md` §6.4 yêu cầu màu nền theo slide; §9 liệt kê thêm callout và màu tuỳ biến.

## Màu nền

```markdown
::: background #0F172A
```

Một dòng, không có dòng đóng, mỗi slide tối đa một lần, đặt ngoài mọi vùng. Chỉ nhận
`#RRGGBB`; giá trị khác là lỗi.

Người viết chỉ chọn nền. Màu chữ là `text` hoặc `background` của theme, cái nào tương
phản hơn trên nền đó. Cả hai dưới 4,5:1 thì cảnh báo.

| Định dạng | Cách làm |
|---|---|
| PPTX | nền riêng của slide; khi đảo màu thì ghi đè color map, nên đổi theme trong PowerPoint vẫn theo |
| HTML | CSS variable trên slide đó |
| DOCX | trang chảy liên tục, không có slide: cảnh báo |

Giới hạn: sơ đồ Mermaid giữ màu của theme (PPTX cảnh báo, HTML lót nền theme dưới sơ
đồ). Trong PPTX, footer và số slide giữ màu `muted`.

## Callout

Dùng cú pháp alert của GitHub, không thêm directive mới:

```markdown
> [!WARNING]
> Sao lưu trước khi chạy.
```

`NOTE`, `TIP`, `IMPORTANT`, `WARNING`, `CAUTION` thành trích dẫn mở đầu bằng tên loại in
đậm. Nhờ vậy callout nằm được trong vùng, và file vẫn đọc đúng ở công cụ khác. Chưa có
màu hay biểu tượng riêng cho từng loại vì theme chưa có bảng màu trạng thái; tên loại
bằng tiếng Anh.

## Không làm

- Màu chữ tuỳ biến cho từng đoạn: cần cú pháp inline ngoài CommonMark.
- Tên callout tự đặt.
