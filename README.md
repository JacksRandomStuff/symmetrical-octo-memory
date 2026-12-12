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

#![no_std]
#![no_main]
#![feature(offset_of)]

use libdragon::*;

use libdragon::display::{Resolution, BitDepth, Gamma, FilterOptions};
use libdragon::sprite::Sprite;
use libdragon::surface::{TexFormat, Surface};
use libdragon::rdpq::{TexParms, TexParmsST};

mod camera;
use camera::Camera;

mod cube;
use cube::Cube;

mod plane;
use plane::Plane;

mod decal;
use decal::Decal;

mod sphere;
use sphere::Sphere;

mod skinned;
use skinned::Skinned;

mod prim_test;
use prim_test::PrimTest;

use core_maths::*;

#[repr(C)]
struct Vertex {
    position: [f32; 3],
    texcoord: [f32; 2],
    normal  : [f32; 3],
    color   : u32,
}


static ENVIRONMENT_COLOR: [f32; 4] = [0.1, 0.03, 0.2, 1.0];

static LIGHT_POS: [[f32; 4]; 8] = [
    [  1.0, 0.0,  0.0, 0.0 ],
    [ -1.0, 0.0,  0.0, 0.0 ],
    [  0.0, 0.0,  1.0, 0.0 ],
    [  0.0, 0.0, -1.0, 0.0 ],
    [  8.0, 3.0,  0.0, 1.0 ],
    [ -8.0, 3.0,  0.0, 1.0 ],
    [  0.0, 3.0,  8.0, 1.0 ],
    [  0.0, 3.0, -8.0, 1.0 ],
];

static LIGHT_DIFFUSE: [[f32; 4]; 8] = [
    [ 1.0, 0.0, 0.0, 1.0 ],
    [ 0.0, 1.0, 0.0, 1.0 ],
    [ 0.0, 0.0, 1.0, 1.0 ],
    [ 1.0, 1.0, 0.0, 1.0 ],
    [ 1.0, 0.0, 1.0, 1.0 ],
    [ 0.0, 1.0, 1.0, 1.0 ],
    [ 1.0, 1.0, 1.0, 1.0 ],
    [ 1.0, 1.0, 1.0, 1.0 ],
];


struct App<'a> {
    camera: Camera,
    zbuffer: Surface<'a>,
    sprites: [Sprite<'a>; 4],
    textures: [u32; 4],
    texture_index: usize,
    frames: u64,
    animation: u32,

    sphere: Sphere,
    cube: Cube,
    plane: Plane,
    decal: Decal,
    skinned: Skinned,
    prim_test: PrimTest,
}

impl<'a> App<'a> {
    fn new() -> Self {
        let zbuffer = Surface::alloc(TexFormat::Rgba16, display::get_width(), display::get_height());

        let sprites = [
            Sprite::load(dfs::PathBuf::from("rom:/circle0.sprite")).unwrap(),
            Sprite::load(dfs::PathBuf::from("rom:/diamond0.sprite")).unwrap(),
            Sprite::load(dfs::PathBuf::from("rom:/pentagon0.sprite")).unwrap(),
            Sprite::load(dfs::PathBuf::from("rom:/triangle0.sprite")).unwrap(),
        ];

        let mut sphere = Sphere::new();
        sphere.make_sphere_mesh();

        let cube = Cube::new();
        let mut plane = Plane::new();
        plane.make_plane_mesh();

        let aspect_ratio = (display::get_width() as f64) / (display::get_height() as f64);
        let near_plane = 1.0;
        let far_plane = 50.0;

        gl::MatrixMode(gl::PROJECTION);
        gl::LoadIdentity();
        gl::Frustum(-near_plane*aspect_ratio, near_plane*aspect_ratio, -near_plane, near_plane, near_plane, far_plane);

        gl::MatrixMode(gl::MODELVIEW);
        gl::LoadIdentity();

        gl::LightModelfv(gl::LIGHT_MODEL_AMBIENT, &ENVIRONMENT_COLOR);
        gl::LightModeli(gl::LIGHT_MODEL_LOCAL_VIEWER, gl::TRUE);

        let light_radius = 10.0;
        for i in 0..8 as i32 {
            gl::Enable(gl::LIGHT0 + i);
            gl::Lightfv(gl::LIGHT0 + i, gl::DIFFUSE, &LIGHT_DIFFUSE[i as usize]);
            gl::Lightf(gl::LIGHT0 + i, gl::LINEAR_ATTENUATION, 2.0 / light_radius);
            gl::Lightf(gl::LIGHT0 + i, gl::QUADRATIC_ATTENUATION, 1.0 / (light_radius * light_radius));
        }

        let mat_diffuse = [1.0, 1.0, 1.0, 1.0];
        gl::Materialfv(gl::FRONT_AND_BACK, gl::AMBIENT_AND_DIFFUSE, &mat_diffuse);

        gl::Fogf(gl::FOG_START, 5.0);
        gl::Fogf(gl::FOG_END, 20.0);
        gl::Fogfv(gl::FOG_COLOR, &ENVIRONMENT_COLOR);

        gl::Enable(gl::MULTISAMPLE_ARB);

        let mut textures = [0u32; 4];
        gl::GenTextures(&mut textures);

        let min_filter = gl::LINEAR; // gl::LINEAR_MIPMAP_LINEAR
        for i in 0..4 {
            gl::BindTexture(gl::TEXTURE_2D, textures[i]);

            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::NEAREST);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, min_filter);

            gl::SpriteTextureN64(gl::TEXTURE_2D, &sprites[i], TexParms {
                s: TexParmsST {
                    repeats: rdpq::REPEAT_INFINITE,
                    ..Default::default()
                },
                t: TexParmsST {
                    repeats: rdpq::REPEAT_INFINITE,
                    ..Default::default()
                },
                ..Default::default()
            });
        }

        rspq::profile_start();

        Self {
            camera: Camera {
                distance: -10.0,
                rotation: 0.0,
            },
            zbuffer: zbuffer,
            sprites: sprites, // can't let sprites memory be dropped, as they contain the texture data
            textures: textures,
            texture_index: 0,
            frames: 0,
            animation: 3283,

            sphere: sphere,
            cube: cube,
            plane: plane,
            decal: Decal::new(),
            skinned: Skinned::new(),
            prim_test: PrimTest::new(),
        }
    }

    fn set_light_positions(&self, rotation: f32) {
        gl::PushMatrix();
        gl::Rotatef(rotation*5.43, 0.0, 1.0, 0.0);
        for i in 0..8 as i32 {
            gl::Lightfv(gl::LIGHT0 + i, gl::POSITION, &LIGHT_POS[i as usize]);
        }
        gl::PopMatrix();
    }

    fn render(&mut self) {
        let disp = display::get();
        rdpq::attach(&disp, Some(&self.zbuffer));

        gl::context_begin();

        gl::ClearColor(ENVIRONMENT_COLOR[0], ENVIRONMENT_COLOR[1], ENVIRONMENT_COLOR[2], ENVIRONMENT_COLOR[3]);
        gl::Clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);

        gl::MatrixMode(gl::MODELVIEW);
        self.camera.transform();

        let rotation = (self.animation as f32) * 0.5;
        self.set_light_positions(rotation);

        gl::Enable(gl::LIGHTING);
        gl::Enable(gl::NORMALIZE);
        gl::Enable(gl::DEPTH_TEST);
        gl::Enable(gl::CULL_FACE);

        gl::Enable(gl::TEXTURE_2D);
        gl::BindTexture(gl::TEXTURE_2D, self.textures[self.texture_index]);

        self.plane.render();
        self.decal.render();
        self.cube.render();
        self.skinned.render(&self.camera, self.animation as f32);

        gl::BindTexture(gl::TEXTURE_2D, self.textures[(self.texture_index + 1) % self.textures.len()]);
        self.sphere.render(rotation);

        gl::Disable(gl::TEXTURE_2D);
        gl::Disable(gl::LIGHTING);
        self.prim_test.render(rotation);

        // Draw a primitive with GL_RDPQ_TEXTURING_N64
        gl::Enable(gl::RDPQ_TEXTURING_N64);
        gl::Enable(gl::RDPQ_MATERIAL_N64);

        // When rendering with GL_RDPQ_TEXTURING_N64 we need to manualy specify the
        // tile size and if a 0.5 offset should be used since the ucode itself cannot
        // determine these. Here we set the tile size to be 32x32 and we apply an offset
        // since we are using bilinear texture filtering
        gl::TexSizeN64(32, 32);
        rdpq::sprite_upload(rdpq::Tile(0), &self.sprites[0], rdpq::TexParms {
            s: rdpq::TexParmsST { repeats: rdpq::REPEAT_INFINITE, ..Default::default() },
            t: rdpq::TexParmsST { repeats: rdpq::REPEAT_INFINITE, ..Default::default() },
            ..Default::default()
        });
        rdpq::set_mode_standard();
        rdpq::mode_filter(rdpq::Filter::Bilinear);

        gl::Begin(gl::TRIANGLE_FAN);
            gl::TexCoord2f(0.0, 0.0);
            gl::Vertex3f(-5.5, 1.0, -1.0);

            gl::TexCoord2f(0.0, 1.0);
            gl::Vertex3f(-5.5, 1.0, 1.0);

            gl::TexCoord2f(1.0, 1.0);
            gl::Vertex3f(-3.5, 1.0, 1.0);

            gl::TexCoord2f(1.0, 0.0);
            gl::Vertex3f(-3.5, 1.0, -1.0);
        gl::End();

        gl::Disable(gl::RDPQ_TEXTURING_N64);
        gl::Disable(gl::RDPQ_MATERIAL_N64);

        gl::context_end();

        rdpq::detach_show();

        rspq::profile_next_frame();

        self.frames += 1;
        if (self.frames % 60) == 0 {
            rspq::profile_dump();
            rspq::profile_reset();
            eprintln!("frame {}", self.frames);
        }
    }
}

#[no_mangle]
extern "C" fn main() -> ! {
    debug::init(debug::FEATURE_LOG_ISVIEWER | debug::FEATURE_LOG_USB);

    dfs::init(None).unwrap_or_else(|e| panic!("Could not initialize filesystem: {:?}", e));

    display::init(Resolution::_320x240, BitDepth::Bpp16, 3, Gamma::None, FilterOptions::ResampleAntialiasDedither);

    rdpq::init();
    gl::init();

    rdpq::debug_start();

    let mut app = App::new();

    joypad::init();

    let mut shade_model = gl::SMOOTH;
    let mut fog_enabled = false;

    loop {
        joypad::poll();
        let port = joypad::Port::get_port_1();
        let pressed = port.get_buttons_pressed();
        let held    = port.get_buttons_held();
        let inputs  = port.get_inputs();

        if held.a {
            app.animation += 1;
        }

        if held.b {
            app.animation -= 1;
        }

        if pressed.start {
            eprintln!("{}", app.animation);
        }

        if pressed.r {
            shade_model = if shade_model == gl::SMOOTH { gl::FLAT } else { gl::SMOOTH };
            gl::ShadeModel(shade_model);
        }

        if pressed.l {
            fog_enabled = !fog_enabled;
            if fog_enabled { gl::Enable(gl::FOG) } else { gl::Disable(gl::FOG) }
        }

        if pressed.c_up {
            app.sphere.increment_rings();
            app.sphere.increment_segments();
            app.sphere.make_sphere_mesh();
        }

        if pressed.c_down {
            app.sphere.decrement_rings();
            app.sphere.decrement_segments();
            app.sphere.make_sphere_mesh();
        }

        if pressed.c_right {
            app.texture_index = (app.texture_index + 1) % app.textures.len();
        }

        let y = (inputs.stick_y as f32) / 128.0;
        let x = (inputs.stick_x as f32) / 128.0;
        let mag = x*x + y*y;

        if mag.abs() > 0.01 {
            app.camera.distance += y * 0.2;
            app.camera.rotation = app.camera.rotation - x * 1.2;
        }

        app.render();
    }
}

use libdragon::gl;
use libdragon::glu;

pub struct Camera {
    pub distance: f32,
    pub rotation: f32
}

impl Camera {
    pub fn transform(&self) {
        gl::LoadIdentity();
        glu::LookAt(0.0, -self.distance, -self.distance,
                    0.0,            0.0,            0.0,
                    0.0,            1.0,            0.0);
        gl::Rotatef(self.rotation, 0.0, 1.0, 0.0);
    }
}

use libdragon::*;

use crate::Vertex;

use ::core::mem::offset_of;

const PLANE_SIZE: f32 = 20.0;
const PLANE_SEGMENTS: usize = 16;

pub struct Plane {
    plane_buffers: [u32; 2],
    plane_array: u32,
    plane_index_count: usize,
}

impl Plane {
    pub fn new() -> Self {
        let mut plane_buffers = [0u32; 2];
        gl::GenBuffersARB(&mut plane_buffers);

        let mut plane_array = [0u32; 1];
        gl::GenVertexArrays(&mut plane_array);
        gl::BindVertexArray(plane_array[0]);

        gl::EnableClientState(gl::VERTEX_ARRAY);
        gl::EnableClientState(gl::TEXTURE_COORD_ARRAY);
        gl::EnableClientState(gl::NORMAL_ARRAY);

        gl::BindBufferARB(gl::ARRAY_BUFFER_ARB, plane_buffers[0]);

        let stride = core::mem::size_of::<Vertex>();
        gl::VertexPointer(3, gl::FLOAT, stride, offset_of!(Vertex, position) as *const f32);
        gl::TexCoordPointer(2, gl::FLOAT, stride, offset_of!(Vertex, texcoord) as *const f32);
        gl::NormalPointer(gl::FLOAT, stride, offset_of!(Vertex, normal) as *const f32);

        gl::BindBufferARB(gl::ARRAY_BUFFER_ARB, 0);
        gl::BindVertexArray(0);

        Self {
            plane_buffers: plane_buffers,
            plane_array: plane_array[0],
            plane_index_count: 0,
        }
    }

    pub fn make_plane_mesh(&mut self) {
        let plane_vertex_count = (PLANE_SEGMENTS + 1) * (PLANE_SEGMENTS + 1);

        let vtsize = core::mem::size_of::<Vertex>();
        gl::BindBufferARB(gl::ARRAY_BUFFER_ARB, self.plane_buffers[0]);
        gl::BufferDataARB(gl::ARRAY_BUFFER_ARB, plane_vertex_count * vtsize, ::core::ptr::null::<u8>(), gl::STATIC_DRAW_ARB);

        let p0 = - PLANE_SIZE / 2.0;
        let incr = PLANE_SIZE / (PLANE_SEGMENTS as f32);

        let vertex_data = gl::MapBufferARB::<Vertex>(gl::ARRAY_BUFFER_ARB, gl::WRITE_ONLY_ARB);
        let vertices: &mut [Vertex] = unsafe { ::core::slice::from_raw_parts_mut(vertex_data, plane_vertex_count) };

        for y in 0..(PLANE_SEGMENTS + 1) {
            for x in 0..(PLANE_SEGMENTS + 1) {
                let i = y * (PLANE_SEGMENTS + 1) + x;
                let v = &mut vertices[i];

                v.position[0] = p0 + incr * (x as f32);
                v.position[1] = 0.0;
                v.position[2] = p0 + incr * (y as f32);

                v.normal[0] = 0.0;
                v.normal[1] = 1.0;
                v.normal[2] = 0.0;

                v.texcoord[0] = x as f32;
                v.texcoord[1] = y as f32;
            }
        }

        gl::UnmapBufferARB(gl::ARRAY_BUFFER_ARB);
        gl::BindBufferARB(gl::ARRAY_BUFFER_ARB, 0);

        self.plane_index_count = PLANE_SEGMENTS * PLANE_SEGMENTS * 6;

        gl::BindBufferARB(gl::ELEMENT_ARRAY_BUFFER_ARB, self.plane_buffers[1]);
        gl::BufferDataARB(gl::ELEMENT_ARRAY_BUFFER_ARB, self.plane_index_count * ::core::mem::size_of::<u16>(),
                          ::core::ptr::null::<u8>(), gl::STATIC_DRAW_ARB);

        let index_data = gl::MapBufferARB::<u16>(gl::ELEMENT_ARRAY_BUFFER_ARB, gl::WRITE_ONLY_ARB);
        let indices: &mut [u16] = unsafe { ::core::slice::from_raw_parts_mut(index_data, self.plane_index_count) };

        for y in 0..PLANE_SEGMENTS {
            for x in 0..PLANE_SEGMENTS {
                let i = (y * PLANE_SEGMENTS + x) * 6;

                let row_start = y * (PLANE_SEGMENTS + 1);
                let next_row_start = (y + 1) * (PLANE_SEGMENTS + 1);

                indices[i + 0] = (x + row_start) as u16;
                indices[i + 1] = (x + next_row_start) as u16;
                indices[i + 2] = (x + row_start + 1) as u16;
                indices[i + 3] = (x + next_row_start) as u16;
                indices[i + 4] = (x + next_row_start + 1) as u16;
                indices[i + 5] = (x + row_start + 1) as u16;
            }
        }

        gl::UnmapBufferARB(gl::ELEMENT_ARRAY_BUFFER_ARB);
        gl::BindBufferARB(gl::ELEMENT_ARRAY_BUFFER_ARB, 0);
    }

    fn draw(&self) {
        gl::BindBufferARB(gl::ELEMENT_ARRAY_BUFFER_ARB, self.plane_buffers[1]);
        gl::BindVertexArray(self.plane_array);

        gl::DrawElements(gl::TRIANGLES, self.plane_index_count, gl::UNSIGNED_SHORT, ::core::ptr::null::<u8>());

        gl::BindVertexArray(0);
        gl::BindBufferARB(gl::ELEMENT_ARRAY_BUFFER_ARB, 0);
    }

    pub fn render(&self) {
        rdpq::debug_log_msg("Plane");

        self.draw();
    }
}

use libdragon_build::{Result, Build};

fn main() -> Result<()> {
    Build::new()
        .set_env_file(".libdragon-env")
        .set_just_file(".libdragon-just")
        .set_game_name("TEMPLATE")
        .set_rom_compression_level(1)
        .build()
}

set dotenv-filename := ".libdragon-env"
import? '.libdragon-just'

default:
    @echo Nothing to do

build:
    cargo build
    @just lb-finish-rom

build-release:
    cargo build --release
    @just lb-finish-rom

build-release-verbose:
    cargo build --release --verbose
    @just lb-finish-rom

    pub fn Scalef(x: f32, y: f32, z: f32) { unsafe { libdragon_sys::glScalef(x, y, z) } }
#[inline(always)]
pub fn Scaled(x: f64, y: f64, z: f64) { unsafe { libdragon_sys::glScaled(x, y, z) } }
#[inline(always)]
pub fn Frustum(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64) { unsafe { libdragon_sys::glFrustum(l, r, b, t, n, f) } }
#[inline(always)]
pub fn Ortho(l: f64, r: f64, b: f64, t: f64, n: f64, f: f64) { unsafe { libdragon_sys::glOrtho(l, r, b, t, n, f) } }
#[inline(always)]
pub fn PushMatrix() { unsafe { libdragon_sys::glPushMatrix() } }
#[inline(always)]
pub fn PopMatrix() { unsafe { libdragon_sys::glPopMatrix() } }

803:pub fn Color4f(r: f32, g: f32, b: f32, a: f32) { unsafe { libdragon_sys::glColor4f(r, g, b, a) } }
835:pub fn Color4fv(v: &[f32]) { unsafe { libdragon_sys::glColor4fv(v.as_ptr()) } }