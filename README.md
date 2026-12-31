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

Mở http://127.0.0.1:8000. Cơ sở dữ liệu ở `storage/app/todos.sqlite`. Mỗi tài khoản sở hữu danh sách công việc riêng; chạy `cargo run -- db:seed` để tạo sẵn tài khoản thử nghiệm `alice@example.test` và `bob@example.test` (mật khẩu `password`), hoặc tự đăng ký trực tiếp trên giao diện.

## Chạy app native (SwiftUI & Jetpack Compose sinh từ `.sao`)

Dùng Xcode với SDK macOS và iOS Simulator (nếu có nhiều bản Xcode, đặt `DEVELOPER_DIR` tới `Contents/Developer` của bản cần dùng); bản Android cần JDK và Android SDK. Giữ Laravel chạy ở cổng 8000.

```sh
bash scripts/build-native.sh macos
open build/macos/SaolaTodo.app

bash scripts/build-native.sh ios
# Sau khi khởi động iPhone trong Simulator:
xcrun simctl install booted build/ios/SaolaTodo.app
xcrun simctl launch booted org.saolabs.example.todo

bash scripts/build-native.sh android
adb install -r build/android/SaolaTodo.apk
adb reverse tcp:8000 tcp:8000          # máy ảo gọi được Laravel ở cổng 8000 của máy
```

Script tự chạy `saola export-dist`, gọi `rust-saoc native-build` biên dịch `resources/saola/mobile/views/modules/todos/index.sao` + `resources/saola/mobile/assets/css/app.css` ra SwiftUI/Compose (dùng chung `SaolaNative`), và đóng gói bản macOS/iOS mà không cần viết logic HTTP/Auth bằng tay.

## Chạy bản đóng gói (Tauri, WebView)

Dự án Tauri 2 ở `platforms/tauri/src-tauri` mang bản dist của giao diện `.sao` và gọi API Laravel bằng `fetch` của WebView (CORS do máy chủ cấp). Cùng cấu trúc view `modules/todos/index.sao`. Token đăng nhập (khi ví dụ có đăng nhập) nằm trong keychain nhờ crate `saola-tauri`; ba lệnh `secure_get/set/delete` đăng ký ở `platforms/tauri/src-tauri/src/lib.rs`.

```sh
npm ci
npm run desktop                                   # dev: cần Laravel đang chạy (mặc định http://127.0.0.1:8000 theo .env.app)
npm run desktop:build                             # bộ cài cho máy đang build
cd platforms/tauri && npx tauri ios dev "iPhone 17"     # iOS Simulator (cần Xcode và package.json có script "tauri")
```

- `npm run dist:app` dựng `build/tauri/app` từ context `app` (`saola dist --app main:desktop --mode app`): router `hash`, Bearer, `apiUrl` lấy từ `SAOLA_DIST_API_URL`.
- Đã chạy thật vòng ghi/đọc/xoá token qua keychain trên macOS (`.app`), iOS Simulator và emulator Android 15 (`platforms/tauri/src-tauri/gen/android`). Chưa chạy: máy thật, Windows, Linux.
- Chưa có: lưu cục bộ khi mất mạng, CSP chặt (`csp: null`).

## Thư mục

Biên dịch ghi mã nguồn của từng nền tảng vào `platforms/<tên>/`; build ghi đầu ra vào `build/<tên>/` (xem `.agents/saola/project-layout.md`).

| Thư mục | Vai trò |
|---|---|
| `resources/saola/web/themes/default/` | context `web` dạng theme hệ thống (`{app,assets,views,lang}`) |
| `resources/saola/app/` | context `app` dạng view trực tiếp (`{app,assets/css/app.css,views}`) cho Desktop Tauri |
| `resources/saola/mobile/` | context `mobile` dạng view trực tiếp (`{app,assets/css/app.css,views}`) cho SwiftUI & Compose |
| `platforms/web/generated/` | mã biên dịch cho web |
| `platforms/tauri/src-tauri/` | dự án Tauri cho desktop (tải `build/tauri/app`) |
| `platforms/apple/` | dự án Xcode chung cho iOS và macOS: entrypoint `SaolaNativeApp.swift`, `Info*.plist`, `Config.xcconfig` + mã sinh `generated/` |
| `platforms/android/` | entrypoint `SaolaNativeActivity.kt` + mã Compose sinh `generated/` |
| `build/web/` | `npm run dist`: SPA cho `web` |
| `build/tauri/app/` | `npm run dist:app`: SPA cho Tauri desktop (`app`) |
| `build/macos`, `build/ios` | `scripts/build-native.sh` (liên kết `SaolaNative` + mã `.sao` biên dịch) |

## Thử thư viện component saolaui

Trang `modules/ui/index.sao` chỉ dùng component `@use saolaui::…` (crate `saola-ui` khai báo trong `Cargo.toml`), có hai bản giống nhau cho `web` và `mobile`.

- Web: `bash scripts/build-web.sh` rồi mở `/ui`. Script tìm thư viện qua `cargo metadata`, biên dịch view của thư viện và chép CSS/font vào `public/saolaui/`.
- macOS / iOS / Android: `npm run native:macos` (hoặc `native:ios`, `native:android`), trong app bấm «Thử tính năng thiết bị» → «saolaui».

## Cấu trúc

- `src/app.rs` giữ cấu hình Laravel và đăng ký 4 context `web`, `app`, `mobile`, `api`.
- `src/modules/todos/` khai báo route, xử lý HTTP và giữ truy vấn trong service. API hỗ trợ GET/POST `/api/todos` và PATCH/DELETE `/api/todos/{id}`.
- `resources/saola/web/themes/default/` là ví dụ context dùng theme (`assets/css/app.css`, `views/modules/todos/index.sao`); `app/` và `mobile/` là ví dụ context view trực tiếp (`standalone`). `_common/` là mã dùng chung, nhập bằng `@common/…`. `saola dist` tự phát hiện `assets/css/app.css` của từng context/theme mà không cần cấu hình tay.
- `platforms/apple/` và `platforms/android/` chỉ giữ entrypoint mỏng; toàn bộ màn hình và logic client sinh từ `.sao`.
- `.agents/` chứa hướng dẫn Laravel do installer sinh và hướng dẫn Saola do lệnh `saola agents` cài vào project.

```sh
cargo fmt --check
cargo test
saola check            # view và mã dùng chung; thêm đường dẫn để kiểm web/, mobile/
```

## Phạm vi đóng gói

- **Build tất cả trên máy hiện tại**: `npm run build:all` (`saola build all`)
- **Desktop (Tauri — macOS / Windows / Linux)**: `npm run desktop:build` → `build/desktop/` (`.app` + `.dmg`, `.msi`/`*-setup.exe`, `.deb`/`.AppImage`/`.rpm`)
- **Native macOS / iOS / Android**: `npm run native:macos` (`build/macos/SaolaTodo.app` + `.dmg`), `npm run native:ios` (`build/ios/SaolaTodo.app`, thêm `-- --device` để đóng gói `.ipa`), `npm run native:android` (`build/android/SaolaTodo.apk`)
- **CI đa hệ điều hành**: `npm run ci:init` (`saola ci:init`) sinh `.github/workflows/saola-release.yml` chạy trên `macos-latest`, `windows-latest`, `ubuntu-latest`.
