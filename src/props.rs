//! Barrels and generators: photographed models that stand in the street until they explode.
use super::*;

pub(super) struct Props {
    pub(super) program: u32,
    slots: lamps::Slots,
    meshes: [Mesh; Prop::ALL.len()],
}
const FIRST_SLOT: u32 = 10;

pub(super) unsafe fn load(legacy: bool) -> Props {
    let program = shader(include_str!("prop.frag"));
    let meshes = std::array::from_fn(|i| {
        let kind = Prop::ALL[i];
        surface::upload(kind.name(), FIRST_SLOT + i as u32 * 2);
        let bytes = assets::read(&format!("{}.nms", kind.name()));
        let data = assets::mesh(&bytes).expect("invalid packed prop mesh");
        Mesh::imported(legacy, &data)
    });
    Props { slots: lamps::Slots::find(program), program, meshes }
}

/// Barrels and generators that still stand. Exploded ones are gone.
pub(super) unsafe fn draw(props: Option<&Props>, g: &Game, camera: &hall::Camera) {
    let Some(props) = props else { return };
    let program = props.program;
    glUseProgram(program);
    let origin = glGetUniformLocation(program, b"origin\0".as_ptr());
    let view = glGetUniformLocation(program, b"localEye\0".as_ptr());
    for (i, kind) in Prop::ALL.into_iter().enumerate() {
        let slot = (FIRST_SLOT + i as u32 * 2) as i32;
        surface::sampler(program, "paint", slot);
        surface::sampler(program, "finish", slot + 1);
        for (n, &(object, p)) in PROPS.iter().enumerate() {
            // None of them is taller than 2 m.
            if object != kind || !g.props[n] || !camera.sees(p + Y * 0.9, 1.6) {
                continue;
            }
            props.slots.set(g, &lamps::at(g, p + Y * 0.6));
            let e = camera.eye - p;
            glUniform3f(origin, p.0, p.1, p.2);
            glUniform3f(view, e.0, e.1, e.2);
            glPushMatrix();
            glTranslatef(p.0, p.1, p.2);
            props.meshes[i].draw();
            glPopMatrix();
        }
    }
    glTexCoord3f(0., 0., 0.);
}

impl Props {
    pub(super) unsafe fn casters(&self, g: &Game) {
        for (i, kind) in Prop::ALL.into_iter().enumerate() {
            for (n, &(object, p)) in PROPS.iter().enumerate() {
                if object == kind && g.props[n] {
                    glPushMatrix();
                    glTranslatef(p.0, p.1, p.2);
                    self.meshes[i].draw();
                    glPopMatrix();
                }
            }
        }
    }
}
