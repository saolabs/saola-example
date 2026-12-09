# Saola Example

Ứng dụng Todo được khởi tạo bằng Laravel CLI 0.5.1 với `laravel new saola-example --rust`. Project dùng Laravel for Rust 0.2, Saola Kit 0.3.1 và SQLite. Giao diện web là view `.sao` do Saola render. Hai app SwiftUI dành cho macOS và iOS Simulator dùng chung API với web.

## Chạy web và API

Cần Rust 1.99+, Node.js 22.12+ và `rust-saoc`. Mặc định script tìm compiler ở `../saola-compiler/target/debug/rust-saoc`; đặt `SAOLA_COMPILER` thành đường dẫn tới binary nếu cài ở nơi khác.

```sh
cp -n .env.example .env
npm ci
npm run build
cargo run -- key:generate
cargo run -- migrate
cargo run -- serve --host 127.0.0.1 --port 8000
```

Mở http://127.0.0.1:8000. Cơ sở dữ liệu ở `storage/app/todos.sqlite`. Đây là một danh sách chung dùng để thử nghiệm trên loopback, chưa có đăng nhập.

## Chạy app native

Dùng Xcode với SDK macOS và iOS Simulator. Nếu có nhiều bản Xcode, đặt `DEVELOPER_DIR` tới `Contents/Developer` của bản cần dùng. Giữ Laravel chạy ở cổng 8000.

```sh
bash scripts/build-native.sh macos
open build/macos/SaolaTodo.app

bash scripts/build-native.sh ios
# Sau khi khởi động iPhone trong Simulator:
xcrun simctl install booted build/ios/SaolaTodo.app
xcrun simctl launch booted org.saolabs.example.todo
```

SwiftUI đóng gói giao diện trong app và dùng `URLSession` gọi API trên máy đang chạy Laravel. Mở lại hoặc bấm **Tải lại danh sách** để thấy thay đổi từ client khác.

## Chạy bản đóng gói (Tauri, WebView)

Dự án Tauri 2 ở `platforms/tauri/src-tauri` mang bản dist của giao diện `.sao` và gọi API Laravel bằng `fetch` của WebView (CORS do máy chủ cấp). Cùng một view `todo.sao` với web, không sửa nguồn. Token đăng nhập (khi ví dụ có đăng nhập) nằm trong keychain nhờ crate `saola-native`; ba lệnh `secure_get/set/delete` đăng ký ở `platforms/tauri/src-tauri/src/lib.rs`.

```sh
npm ci
npm run desktop                                   # dev: cần Laravel đang chạy (mặc định http://127.0.0.1:8000 theo .env.app)
npm run desktop:build                             # bộ cài cho máy đang build
cd platforms/tauri && npx tauri ios dev "iPhone 17"     # iOS Simulator (cần Xcode và package.json có script "tauri")
```

- `npm run dist:app` dựng `build/tauri/web` (Tauri đọc thư mục này) bằng `sao-dist --mode app`: router `hash`, Bearer, `apiUrl` lấy từ `SAOLA_DIST_API_URL`.
- Đã chạy thật vòng ghi/đọc/xoá token qua keychain trên macOS (`.app`), iOS Simulator và emulator Android 15 (`platforms/tauri/src-tauri/gen/android`). Chưa chạy: máy thật, Windows, Linux.
- Chưa có: màn hình đăng nhập trong ví dụ, lưu cục bộ khi mất mạng, CSP chặt (`csp: null`).

## Thư mục

Biên dịch ghi mã nguồn của từng nền tảng vào `platforms/<tên>/`; build ghi đầu ra vào `build/<tên>/` (xem `.agents/saola/project-layout.md`).

| Thư mục | Vai trò |
|---|---|
| `resources/saola/` | thứ bạn viết: view `.sao`, script, CSS |
| `platforms/web/generated/` | mã biên dịch từ `.sao` (JS/TS client, template server); gitignore |
| `platforms/tauri/src-tauri/` | dự án Tauri (desktop, iOS, Android qua WebView) |
| `platforms/ios/` | app SwiftUI viết tay |
| `build/web/` | `npm run dist`: SPA cho web |
| `build/tauri/web/` | `npm run dist:app`: SPA cho Tauri (Bearer, API tuyệt đối) |
| `build/macos`, `build/ios` | `scripts/build-native.sh` |

## Cấu trúc

- `src/app.rs` giữ cấu hình Laravel và đăng ký Saola với hai context `web` và `api`.
- `src/modules/todos/` khai báo route, xử lý HTTP và giữ truy vấn trong service. API hỗ trợ GET/POST `/api/todos` và PATCH/DELETE `/api/todos/{id}`.
- `resources/saola/web/themes/default/` chứa view và tài nguyên nguồn. Script build sinh Jinja và view TypeScript từ cùng file `.sao`. Laravel render danh sách qua `SaolaPage`. Saola Client nhận DOM đã render và gắn sự kiện cho form, nút hoàn thành và nút xóa. Sau khi ghi qua API thành công, trang tải lại danh sách từ server.
- `platforms/ios/` chứa màn hình SwiftUI và client HTTP. Đây là client mẫu viết tay để đối chiếu với hướng sinh UI từ `.sao` sau này.
- `.agents/` chứa hướng dẫn Laravel do installer sinh và hướng dẫn Saola do lệnh `cargo run -- saola:agents` cài vào project.

```sh
cargo fmt --check
cargo test
```

## Phạm vi đóng gói

macOS và iOS Simulator có bản SwiftUI. Android, Windows và Linux là các đích dự kiến của client Compose, hiện chưa có bộ build. Các client cài đặt mang theo giao diện và chạy cùng API Todo.
