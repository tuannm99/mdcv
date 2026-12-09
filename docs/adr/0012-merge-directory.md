# ADR-0012: Ghép một thư mục Markdown thành một tài liệu

Trạng thái: Đã triển khai theo đề xuất, **chờ người dùng duyệt**
Ngày: 2026-12-09

## Bối cảnh

`mdcv build` chỉ nhận một file. Bộ tài liệu có sẵn thường gồm nhiều file `.md`, không
đánh số, và không nên phải đổi tên hay sửa chúng để build thành một tài liệu.

## Quyết định

`mdcv build docs/ --to docx -o book.docx`. `build`, `validate` và `inspect` nhận thư
mục. Mặc định đầu ra là `<thư mục>.<đuôi>` cạnh thư mục.

**Thứ tự file**, lấy theo nguồn đầu tiên có:

1. `files:` trong file cấu hình (`--config`), đường dẫn tính từ file cấu hình. Chỉ ghép
   các file được liệt kê; file phải nằm trong thư mục.
2. Mục lục ở gốc thư mục: `SUMMARY.md`, `README.md`, `index.md` (theo thứ tự đó, lấy
   file đầu tiên có). Thứ tự là thứ tự link tới file `.md` trong nó; chính file mục lục
   đứng đầu. Mục lục không có link nào tới `.md` thì bỏ qua. File không được nhắc tới
   xếp cuối theo tên, kèm một cảnh báo liệt kê chúng.
3. Tên file, duyệt đệ quy: trong mỗi thư mục, `SUMMARY.md`, `README.md`, `index.md` đứng
   trước, còn lại theo tên không phân biệt hoa thường, so số theo giá trị (`2-` trước
   `10-`); thư mục được mở tại chỗ.

Bỏ qua mục ẩn (tên bắt đầu bằng `.`) và symlink. `mdcv inspect <thư mục>` in thứ tự,
nguồn của thứ tự và cảnh báo mà không build.

**Ghép ở mức Document IR**, không nối chuỗi:

- Mỗi file được parse riêng, nên `---` và frontmatter của file này không ảnh hưởng file
  khác. Slide đánh số lại liên tục.
- Đường dẫn ảnh tương đối được viết lại thành tương đối so với thư mục gốc (resolver
  ảnh không cho thoát khỏi thư mục gốc). URL và đường dẫn tuyệt đối giữ nguyên.
- Số footnote cộng dồn qua các file nên không đụng nhau.
- Frontmatter chỉ lấy của file đầu tiên; file sau có frontmatter thì cảnh báo.
- Link tới file `.md` giữ nguyên và cảnh báo mỗi file có link như vậy; chưa đổi thành
  link nội bộ.

## Hệ quả

- Mỗi file khởi đầu một slide mới (HTML, PPTX); với DOCX dùng `--page-breaks` để mỗi
  file sang trang mới. Một file không có `---` là một slide, dài thì PPTX cần
  `--split-overflow`.
- `Config` thêm khoá `files` (khoá lạ vẫn là lỗi).
- `NodeId` và `Span` của các file sau không còn duy nhất/ý nghĩa trong tài liệu ghép;
  renderer không dùng chúng.

## Chưa làm

- Đổi link `.md` giữa các file thành link nội bộ.
- Mục lục sinh tự động; tiêu đề cấp cao theo thư mục.
