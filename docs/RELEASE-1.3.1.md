# Kịch bản phát hành Zalux 1.3.1

Tài liệu này là bản nháp để duyệt trước khi phát hành. Chưa có bước nào trong tài liệu này được tự động thực hiện.

## Bản 1.3.1 có gì mới cho người dùng

* Xem ảnh và video ở cửa sổ riêng, phóng to thu nhỏ và kéo ảnh thoải mái. Cửa sổ nhớ vị trí và kích thước lần mở trước.
* Khi đang xem ảnh, trả lời ngay trong cửa sổ đó. Các tin đã trả lời ảnh sẽ tự hiện thêm vào khi có người gửi mới.
* Gửi sticker và emoji ngay trong khung trả lời, gửi xong chọn tiếp được ngay.
* Tin nhắn của mình hiện đúng giờ của người nhận, kể cả khi đồng hồ trên máy tính bị lệch.
* Gửi file âm thanh đính kèm được bình thường. Khi file quá lớn, thông báo ghi rõ dung lượng file và giới hạn cho phép.
* Ghim được nhóm Tin nhắn từ người lạ lên đầu danh sách. Tên gợi nhớ đồng bộ ở mọi nơi và khi tag sẽ dùng tên gợi nhớ.
* Tag tên trong nhóm có thông báo cho người được tag, kể cả khi tên nằm trong chú thích của ảnh.
* Bong bóng tin nhắn ôm sát chữ, hết khoảng trống thừa bên phải không đều nhau.
* Trên máy Mac: thông báo hiện đúng, bấm vào thông báo mở đúng hội thoại, có đủ phím tắt cửa sổ như các ứng dụng Mac khác.
* Trên Windows và Linux: thêm phím tắt toàn màn hình và thoát ứng dụng có hỏi xác nhận bằng cách bấm hai lần.
* Ứng dụng tự đi theo cách vào mạng của máy tính (proxy của hệ điều hành hoặc biến môi trường) nếu mạng bắt buộc phải đi qua proxy, giúp đăng nhập được ở những mạng trước đây hay bị treo.

## Chưa có trong bản này

* Đọc nội dung tin nhắn mã hoá đầu cuối vẫn đang chờ kiểm chứng với tài khoản thật. Bản này mới có phần nhận diện và gom gọn các tin mã hoá đó.
* Gói sticker tự tạo vẫn chưa làm.
* Nâng giới hạn gửi file lớn hơn 100 MB vẫn đang xem xét theo giới hạn phía máy chủ, chưa hứa hẹn trong bản này.

## Việc cần làm trước khi phát hành

1. Số phiên bản đã được nâng lên 1.3.1 trong tệp cấu hình chính của dự án.
2. Chạy đủ các kiểm tra tự động: kiểm tra biên dịch, chạy toàn bộ bài kiểm tra, kiểm tra độ sạch của thường lệ lập trình. Tất cả phải xanh.
3. Kiểm tra bằng tay trên máy thật ba hệ điều hành:
   * Đăng nhập bằng mã QR trên một tài khoản mới.
   * Gửi và nhận tin nhắn chữ, ảnh, file âm thanh và sticker.
   * Mở ảnh ở cửa sổ riêng, trả lời nhanh, xem phản hồi liên quan tự thêm tin mới.
   * Gọi thoại và gọi video một đối một, xoay màn hình giữa cuộc gọi.
   * Cập nhật thử từ bản 1.3.0 lên bản mới này bằng cơ chế tự cập nhật trong ứng dụng.
4. Đọc lại ghi chú phát hành bên dưới cho dễ hiểu, không dùng từ chuyên môn khó hiểu.

## Cách phát hành

1. Đẩy nhánh chính lên máy chủ và chờ kiểm tra tự động xanh hết.
2. Tạo nhãn phiên bản `v1.3.1` tại đúng dòng mã sẽ phát hành rồi đẩy nhãn lên.
3. Hệ thống tự build cho cả ba hệ điều hành, ký gói cập nhật, tạo trang phát hành kèm các file tải xuống và tệp thông tin cập nhật để các bản cũ tự nhận ra bản mới.
4. Mở trang phát hành, kiểm tra đủ các file tải xuống quen thuộc của các bản trước: bản cài cho Windows, bản zip cho Windows không cần cài, bản cho máy Mac dùng chip mới và chip cũ, các bản cho Linux, kèm tệp tổng hợp chữ ký và mã kiểm tra của từng file.
5. Công khai trang phát hành.
6. Mở một bản 1.3.0 cũ và xác nhận ứng dụng tự báo có bản cập nhật 1.3.1, tải về và khởi động lại thành công.

## Ghi chú phát hành dự kiến

Zalux 1.3.1 tập trung vào các sửa lỗi và hoàn thiện trải nghiệm hằng ngày:

* Ảnh và video mở ở cửa sổ riêng, có thể trả lời ngay và xem phản hồi liên quan cập nhật theo thời gian thực.
* Tin nhắn hết lệch giờ so với người nhận. Các lỗi đã sửa gồm tin đã xoá hiện lại, tick đã nhận không bị mất, tên gợi nhớ không đồng bộ và sticker không gửi được trong hội thoại tự huỷ.
* Gửi file âm thanh được bình thường với thông báo dung lượng rõ ràng. Nhóm người lạ ghim được lên đầu. Link mời nhóm mở xem trước và tham gia ngay trong ứng dụng.
* Cuộc gọi ổn định hơn trên Windows. Trên macOS thông báo hiện đúng và bấm vào mở đúng hội thoại. Ứng dụng cũng tự đi theo proxy của hệ điều hành khi mạng yêu cầu, giúp đăng nhập được ở nhiều mạng khó tính hơn.

## Sau khi phát hành

1. Comment vào các vấn đề đã sửa để mời người báo lỗi kiểm tra lại trên bản 1.3.1.
2. Theo dõi lỗi mới phát sinh trong vài ngày đầu. Nếu có lỗi nặng, phát hành bản vá nhỏ 1.3.2 thay vì sửa lại bản 1.3.1 đã phát hành.
3. Các vấn đề còn mở như đọc tin mã hoá đầu cuối, gói sticker riêng và giới hạn file lớn tiếp tục xử lý ở các đợt sau.
