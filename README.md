[package]
name = "libdragon-rs-template"
version = "0.1.0"
edition = "2021"
build = "build.rs"
rust-version = "1.75.0"

[dependencies]
libdragon = { git = "https://github.com/sarchar/libdragon-rs.git" }

[build-dependencies]
libdragon-build = { git = "https://github.com/sarchar/libdragon-rs.git" }
#![no_std]
#![no_main]

use libdragon::*;

#[no_mangle]
extern "C" fn main() -> ! {
    // enable ISViewer, so eprintln calls are displayed there
    debug::init(debug::FEATURE_LOG_ISVIEWER | debug::FEATURE_LOG_USB);

    console::init();
    console::set_debug(true);

    println!("Hello, Rust on N64!");

    loop {}
}

