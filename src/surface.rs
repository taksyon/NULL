//! Pictures on surfaces: loads the procedural and the photographed textures into their
//! units, and draws the mirror picture of the street for wet asphalt.
use super::*;
extern "C" {
    fn glTexImage2D(
        k: u32,
        l: i32,
        f: i32,
        w: i32,
        h: i32,
        b: i32,
        format: u32,
        ty: u32,
        data: *const u8,
    );
    fn glGenerateMipmap(k: u32);
    fn glUniform1i(loc: i32, i: i32);
    fn glActiveTexture(k: u32);
    fn glScissor(x: i32, y: i32, w: i32, h: i32);
    fn glScalef(x: f32, y: f32, z: f32);
}
// Periodic value noise keeps all mip levels seamless.
fn noise(x: f32, y: f32, f: u32) -> f32 {
    let x = x * f as f32;
    let y = y * f as f32;
    let hash = |a: u32, b: u32| {
        let mut z = (a % f + (b % f) * 1024).wrapping_mul(0x9e3779b1);
        z = (z ^ (z >> 16)).wrapping_mul(0x85ebca6b);
        (z ^ (z >> 13)) as f32 / u32::MAX as f32
    };
    let mix = |a: f32, b: f32, v: f32| a + (b - a) * v * v * (3. - 2. * v);
    let (i, j) = (x as u32, y as u32);
    mix(
        mix(hash(i, j), hash(i + 1, j), x.fract()),
        mix(hash(i, j + 1), hash(i + 1, j + 1), x.fract()),
        y.fract(),
    )
}
// Two metres per tile. Derive relief from the same stone / binder boundary
// used for albedo so a wet highlight follows the edge of each chip.
fn asphalt(size: usize) -> Vec<u8> {
    let mut heights = Vec::with_capacity(size * size);
    for j in 0..size {
        for i in 0..size {
            let x = i as f32 / size as f32;
            let y = j as f32 / size as f32;
            let grain = noise(x, y, 1024);
            let chip = noise(x, y, 214) * 0.59 + noise(x, y, 397) * 0.27 + grain * 0.14;
            let height =
                ((chip - 0.35) * 3.8).clamp(0., 1.) * 0.67 + grain * 0.18 + noise(x, y, 48) * 0.15;
            heights.push(height);
        }
    }
    pack_relief(&heights, size)
}
fn pack_relief(h: &[f32], size: usize) -> Vec<u8> {
    let read = |x: usize, y: usize| h[(y % size) * size + x % size];
    let mut out = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let dx = read(x + size - 1, y) - read(x + 1, y);
            let dy = read(x, y + size - 1) - read(x, y + 1);
            let chip = read(x, y);
            let rough = 0.82 - 0.45 * chip + 0.15 * (dx.abs() + dy.abs());
            for v in [0.5 + dx * 0.5, 0.5 + dy * 0.5, chip, rough] {
                out.push((v * 255.) as u8);
            }
        }
    }
    out
}
#[test]
fn relief_wraps_and_preserves_flat_surfaces() {
    let mut tile = [0.5; 16];
    tile[3] = 1.;
    let tex = pack_relief(&tile, 4);
    assert_eq!(tex.len(), 64);
    assert_eq!(tex[0], 191);
    assert_eq!(tex[4 * 2], 63);
    assert_eq!(&tex[32..34], &[127, 127]);
    assert!(tex[15] < tex[35]);
}
// Texture units 0..3 hold the lens, procedural wear, planar reflection and grit.
pub(super) unsafe fn upload(name: &str, unit: u32) {
    let bytes = assets::read(&format!("{name}.nmt"));
    let m = assets::material(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    for (i, layer) in m.layers.iter().enumerate() {
        let slot = unit + i as u32;
        glActiveTexture(33984 + slot);
        glBindTexture(3553, slot + 1);
        glTexImage2D(
            3553,
            0,
            0x8058,
            m.size,
            m.size,
            0,
            6408,
            5121,
            layer.as_ptr(),
        );
        glGenerateMipmap(3553);
        glTexParameteri(3553, 10241, 9987);
    }
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "upload failed for {name}");
}
pub(super) unsafe fn sampler(id: u32, name: &str, unit: i32) {
    let key = CString::new(name).unwrap();
    glUniform1i(glGetUniformLocation(id, key.as_ptr().cast()), unit);
}
pub(super) unsafe fn texture(id: u32, model: u32, imported: bool) {
    let mut map = Vec::with_capacity(1024 * 1024 * 4);
    for j in 0..1024 {
        for i in 0..1024 {
            let x = i as f32 / 1024.;
            let y = j as f32 / 1024.;
            let mut cloud = 0.;
            for (k, a) in [0.37, 0.25, 0.16, 0.1, 0.06, 0.04, 0.02].iter().enumerate() {
                cloud += noise(x, y, 8 << k) * a;
            }
            let grain = noise(x, y, 1024);
            let streak = noise(x * 16., y, 32) * 0.7 + noise(x * 8., y, 64) * 0.3;
            let grit = noise(x, y, 256);
            for v in [cloud, grain, streak, grit] {
                map.push((v * 255.) as u8)
            }
        }
    }
    glUseProgram(id);
    glActiveTexture(33985);
    glBindTexture(3553, 2);
    glTexImage2D(3553, 0, 6408, 1024, 1024, 0, 6408, 5121, map.as_ptr());
    glGenerateMipmap(3553);
    glTexParameteri(3553, 10241, 9987);
    glUniform1i(glGetUniformLocation(id, b"wear\0".as_ptr()), 1);
    glActiveTexture(33986);
    glBindTexture(3553, 3);
    glTexParameteri(3553, 10241, 9729);
    glTexParameteri(3553, 10242, 33071);
    glTexParameteri(3553, 10243, 33071);
    glUniform1i(glGetUniformLocation(id, b"mirror\0".as_ptr()), 2);
    let aggregate = asphalt(1024);
    glActiveTexture(33987);
    glBindTexture(3553, 4);
    glTexImage2D(3553, 0, 6408, 1024, 1024, 0, 6408, 5121, aggregate.as_ptr());
    glGenerateMipmap(3553);
    glTexParameteri(3553, 10241, 9987);
    glUniform1i(glGetUniformLocation(id, b"asphalt\0".as_ptr()), 3);
    glUniform1i(
        glGetUniformLocation(id, b"imported\0".as_ptr()),
        imported as i32,
    );
    for (i, (name, prefix)) in [
        ("asphalt_02", "road"),
        ("concrete_panels", "wall"),
        ("blue_metal_plate", "steel"),
    ]
    .iter()
    .enumerate()
    {
        let unit = 4 + i as u32 * 2;
        if imported {
            upload(name, unit);
        }
        sampler(id, &format!("{prefix}Color"), unit as i32);
        sampler(id, &format!("{prefix}Surface"), unit as i32 + 1);
    }
    glUseProgram(model);
    // Slots 10–13 hold the generator and barrel maps.
    if imported {
        upload("brown_leather", 14);
    }
    sampler(model, "hideColor", 14);
    sampler(model, "hideSurface", 15);
    glUniform1i(
        glGetUniformLocation(model, b"imported\0".as_ptr()),
        imported as i32,
    );
    glUniform1i(glGetUniformLocation(model, b"wear\0".as_ptr()), 1);
    glActiveTexture(33984);
    glUseProgram(0);
}
pub(super) unsafe fn reflect(
    size: &mut (i32, i32),
    id: u32,
    scene: &Scene,
    g: &Game,
    camera: &hall::Camera,
    w: i32,
    h: i32,
    on: bool,
) {
    let e = camera.eye;
    let pass = glGetUniformLocation(id, b"screen\0".as_ptr());
    let eye = glGetUniformLocation(id, b"eye\0".as_ptr());
    if on {
        glViewport(0, 0, w / 2, h / 2);
        // The road lies below the horizon, and wet.frag looks at most a sixth of the
        // picture's height away from it. Nobody will ever see what is above that.
        let high = ((camera.horizon() + 0.17).min(1.) * (h / 2) as f32).ceil() as i32;
        glScissor(0, 0, w / 2, high);
        glEnable(3089);
        glUseProgram(scene.reflection);
        glUniform3f(
            glGetUniformLocation(scene.reflection, b"eye\0".as_ptr()),
            e.0,
            -e.1,
            e.2,
        );
        glPushMatrix();
        glScalef(1., -1., 1.);
        let below = camera.below();
        scene.hall.mirrored(&below, scene.reflection);
        glTexCoord3f(0., 0., 0.);
        meter::mark("mirror props");
        props::draw(scene.props.as_ref(), g, &below);
        meter::mark("mirror city");
        scene.outside.draw(g, &below, hall::Eye::Road);
        meter::mark("mirror neon");
        scene.neon.draw(g, below.eye, false);
        meter::mark("mirror copy");
        glUseProgram(id);
        glPopMatrix();
        glDisable(3089);
        glActiveTexture(33986);
        copy_frame(size, w / 2, h / 2);
        glActiveTexture(33984);
        glClear(16640);
        glViewport(0, 0, w, h);
    }
    glUniform3f(
        pass,
        w as f32,
        h as f32,
        if on { 1. } else { 0. },
    );
    glUniform3f(eye, e.0, e.1, e.2);
}
#[test]
fn tile_edges_match() {
    for i in 0..128 {
        let y = i as f32 / 128.;
        assert_eq!(noise(0., y, 32), noise(1., y, 32));
        assert_eq!(noise(y, 0., 32), noise(y, 1., 32))
    }
}
