# Todo native cho Windows và Linux, biên dịch từ `.sao`

Không có màn hình nào viết tay ở đây. `generated/` do `rust-saoc native-build --emit=rust` sinh từ
`resources/saola/mobile/views/**/*.sao`, CSS trong `mobile/assets/css` và `storage/saola/dist-runtime.json`.
`src/main.rs` chỉ là vỏ; runtime (dịch vụ `App.*`, widget) nằm ở crate `saola-native` (feature `desktop`, trong vỏ app mang tên `saolakit`).

## Build

Đích khai trong `sao.config.json` (`linux`, `windows`, `macos` với `"engine": "native"`). Đứng ở `saola-example`:

```bash
(cd ../saola-compiler && cargo build --bin rust-saoc)
```

```bash
cargo run -- saola:build macos
```

Lệnh này sinh `generated/`, chạy `cargo build` ở đây rồi chép binary vào `build/desktop-native/`.
Trên Linux dùng `linux`, trên Windows dùng `windows` (không biên dịch chéo). Chỉ sinh mã: thêm `--codegen-only`.

## Chạy

Server: `cargo run -- serve` (cổng 8000). Tài khoản mẫu nằm trong `database/seeders/mod.rs`.

```bash
./build/desktop-native/saola-todo-desktop
```

Địa chỉ API lấy từ `apiUrl` của đích lúc build; `SAOLA_API_URL` ghi đè lúc chạy.

- **Linux:** cần `libgtk-4-dev libadwaita-1-dev libssl-dev libdbus-1-dev pkg-config`; GTK ≥ 4.12, libadwaita ≥ 1.5.
- **macOS** (để xem bản GTK): `brew install gtk4 libadwaita pkgconf`.
- **Windows:** Rust (MSVC) và Windows App Runtime.

## Đã kiểm (12/12/2026)

- Linux (container Debian trixie arm64, Xvfb): đăng nhập, sai mật khẩu, danh sách, thêm, đánh dấu/bỏ, xoá,
  tự cập nhật qua SSE, đăng xuất, sáng và tối.
- Linux (13/12, gnome-keyring): đóng rồi mở lại app vẫn còn đăng nhập; đăng xuất rồi mở lại thì về màn đăng nhập.
- Windows: **chỉ** `clippy` cho `x86_64-pc-windows-msvc` từ macOS. Chưa link, chưa chạy.
- macOS: `saola:build macos` (13/12) ra binary, mở lên không sập; chưa thao tác trong cửa sổ.

## Chưa hỗ trợ

Trình biên dịch mới phủ đủ cho hai view này.

- Báo lỗi lúc biên dịch: `@include`, component, `@useBlock`, `@for`, `@submit`/`<form>`, sự kiện ngoài `@click`,
  `<select>`, `<textarea>`, `<img>`, `<table>`, checkbox/radio, `declare function`, i18n `text()`.
- Bỏ qua không báo: thuộc tính CSS bộ dựng không đọc (`justify-content`, `position`, grid…).
- Runtime: chuyển màn chưa có ngăn xếp quay lại,
  Enter trong ô nhập không gửi, chưa đóng gói `.deb`/`.msi`.
- WinUI: gạch ngang chữ là đường kẻ (đúng với chữ một dòng), sáng/tối đọc một lần lúc mở,
  ô mật khẩu theo kiểu mặc định của Windows.
