//! Pictures on surfaces: loads the procedural and the photographed textures into their units.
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
// Texture units 0 and 1 hold the lens and procedural wear, 6 to 15 what is loaded here.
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
    glUniform1i(
        glGetUniformLocation(id, b"imported\0".as_ptr()),
        imported as i32,
    );
    for (i, (name, prefix)) in [("concrete_panels", "wall"), ("blue_metal_plate", "steel")].iter().enumerate() {
        let unit = 6 + i as u32 * 2;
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
#[test]
fn tile_edges_match() {
    for i in 0..128 {
        let y = i as f32 / 128.;
        assert_eq!(noise(0., y, 32), noise(1., y, 32));
        assert_eq!(noise(y, 0., 32), noise(y, 1., 32))
    }
}
