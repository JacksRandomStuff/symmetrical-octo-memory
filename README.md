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

/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/gl.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/model64.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/dfs.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/allocator.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/lib.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/surface.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/audio/wav64.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/audio/ym64.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/audio/xm64.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/audio/mod.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/audio/mixer.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/audio/samplebuffer.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/dlfcn.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/exception.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/backtrace.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/console.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/usb.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/cop1.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/rdp.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/rsp.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/eeprom.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/debug.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/asset.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/dma.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/cop0.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/mempak.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/rdpq.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/eepromfs.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/timer.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/sprite.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/mpeg2.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/glu.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/joybus.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/graphics.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/yuv.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/joypad.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/rtc.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/rspq.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/throttle.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/display.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/src/panic.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-sys/src/lib.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-sys/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-build/src/lib.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/plane.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/cube.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/sphere.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/decal.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/camera.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/prim_test.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/src/skinned.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/gldemo/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/dfstest/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/dfstest/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/audioplayer/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/audioplayer/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/test/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/test/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/a440/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/a440/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/mixertest/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/mixertest/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/joypadtest/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/joypadtest/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/customfont/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/customfont/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/spritemap/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/spritemap/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/rdpqtest/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/rdpqtest/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/rspqdemo/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/rspqdemo/src/vec.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/rspqdemo/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/vtest/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/vtest/build.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/fontdemo/src/main.rs
/home/kelvin/.cargo/git/checkouts/libdragon-rs-bc6125b73fdc1124/63ca182/libdragon-examples/fontdemo/build.rs