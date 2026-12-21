# Bé Bông

Cô thỏ trắng sang chảnh, hay làm nũng, nhảy nhót trên màn hình máy Mac của bạn.

![Bé Bông](docs/be-bong.gif)

## [Tải Bé Bông cho Mac](https://github.com/LilEnstein/bunny-pet/releases/latest/download/Be-Bong.dmg)

Dùng được trên macOS 11 trở lên, chip Apple và Intel.

1. Mở file `Be-Bong.dmg` vừa tải, kéo Bé Bông vào **Applications**.
2. Mở **Be Bong** trong Applications. macOS sẽ chặn vì app chưa được Apple xác nhận: bấm **Done**.
3. Vào **System Settings > Privacy & Security**, kéo xuống dưới, bấm **Open Anyway**. Chỉ cần làm một lần.

## Chơi với Bé Bông

- Bấm: bé làm nũng, e thẹn hoặc bắn tim.
- Trỏ chuột vào bé một chút: hiện nút tròn bên cạnh. Bấm vào để đổi màu (lăn chuột), gõ câu bạn muốn bé nói, hoặc cất bớt khi có nhiều hơn một bé.
- Giữ và kéo: nhấc bé đi, thả ra thì bé rơi xuống.
- Bấm đúp: thêm một bé thỏ, tối đa 6.
- Chuột phải vào bé, hoặc bấm hình thỏ trên thanh menu: to lên, nhỏ lại, ẩn tạm, tự chạy khi mở máy, tắt.

## Gỡ cài đặt

Trong menu, bỏ tích "Tự chạy khi mở máy" nếu đang bật, chọn "Tắt Bé Bông", rồi kéo app từ Applications vào thùng rác.

## Riêng tư

App không kết nối mạng và không xin quyền nào. App chỉ xem vị trí con trỏ chuột để mắt bé nhìn theo.

## Tự build

Cần máy Mac có Rust, Python 3 và công cụ dòng lệnh của Xcode: `bash pet-mac/build.sh`, kết quả ở `pet-mac/dist/Be-Bong.dmg`.
