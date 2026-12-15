#![no_std]
#![no_main]

use libdragon::*;

#[no_mangle]
extern "C" fn main() -> ! {
    debug::init(debug::FEATURE_LOG_ISVIEWER | debug::FEATURE_LOG_USB);

    display::init(
        display::Resolution::_320x240,
        display::BitDepth::Bpp16,
        3,
        display::Gamma::None,
        display::FilterOptions::ResampleAntialiasDedither,
    );

    rdpq::init();
    gl::init();

    let zbuffer = surface::Surface::alloc(
        surface::TexFormat::Rgba16,
        display::get_width(),
        display::get_height(),
    );

    loop {
        let disp = display::get();

        rdpq::attach(&disp, Some(&zbuffer));

        gl::context_begin();

        gl::ClearColor(0.05, 0.08, 0.16, 1.0);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        gl::MatrixMode(gl::PROJECTION);
        gl::LoadIdentity();
        gl::Ortho(-6.0, 6.0, -4.5, 4.5, 1.0, 100.0);

        gl::MatrixMode(gl::MODELVIEW);
        gl::LoadIdentity();

        glu::LookAt(
            10.0, 10.0, 10.0,
            0.0, 0.0, 0.0,
            0.0, 1.0, 0.0,
        );

        gl::Color4f(0.0, 0.8, 1.0, 1.0);

        gl::Begin(gl::TRIANGLE_FAN);
        gl::Vertex3f(-3.0, 0.0, -3.0);
        gl::Vertex3f(3.0, 0.0, -3.0);
        gl::Vertex3f(3.0, 0.0, 3.0);
        gl::Vertex3f(-3.0, 0.0, 3.0);
        gl::End();

        gl::context_end();
        rdpq::detach_show();
    }
}
