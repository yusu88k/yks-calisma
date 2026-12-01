// Release'te ekstra konsol penceresi acilmasin
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    yks_app_lib::run()
}
