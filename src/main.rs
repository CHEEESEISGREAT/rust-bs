use macroquad::prelude::*;

#[macroquad::main("If you see a cube spinning, it means you are a wizard, harry")]
async fn main() {
    let mut distance: f32 = 12.0;

    const ARM: [(f32, f32, f32, f32); 2] = [
        (2.0, 0.0, 2.0, 1.0),
        (3.0, -2.0, 1.0, 2.0),
    ];

    loop {
        clear_background(BLACK);

        let (_wheel_x, wheel_y) = mouse_wheel();
        if wheel_y.abs() > 0.1 {
            distance = (distance - wheel_y.signum() * 0.5).clamp(4.0, 25.0);
        }

        let t = get_time() as f32;
        let color = macroquad::color::hsl_to_rgb((t * 0.2) % 1.0, 1.0, 0.5);

        set_camera(&Camera3D {
            position: vec3(0.0, 0.0, distance),
            target: vec3(0.0, 0.0, 0.0),
            up: vec3(0.0, 1.0, 0.0),
            ..Default::default()
        });

        let rot = Mat4::from_rotation_z(-t * 1.5);

        for a in 0..4 {
            let m = rot * Mat4::from_rotation_z(a as f32 * std::f32::consts::FRAC_PI_2);
            unsafe {
                get_internal_gl().quad_gl.push_model_matrix(m);
            }
            for (cx, cy, hx, hy) in ARM.iter() {
                draw_cube(
                    vec3(*cx, *cy, 0.0),
                    vec3(hx * 2.0, hy * 2.0, 2.0),
                    None,
                    color,
                );
            }
            unsafe {
                get_internal_gl().quad_gl.pop_model_matrix();
            }
        }

        next_frame().await;
    }
}