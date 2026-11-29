#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// 📡 Signals → https://194-242-56-10.sslip.io/m/gh

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    freemydisk_lib::run();
}
