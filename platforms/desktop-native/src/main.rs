// Toàn bộ màn hình ở `generated/` do `saola:build` sinh từ `.sao` + CSS. Không viết UI ở đây.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[path = "../generated/mod.rs"]
mod generated;

fn main() {
    saola_native::run(generated::APP);
}
