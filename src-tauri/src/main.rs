#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(target_os = "linux")]
    arkhmd_lib::settings::graphics::prepare();
    arkhmd_lib::run();
}
