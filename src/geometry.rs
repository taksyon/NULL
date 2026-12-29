//! CPU geometry is independent of GL. Upload once per mesh, then reuse it
//! across placements, views and passes. GL objects belong to the render thread.
use super::*;
use std::mem::{offset_of, size_of, size_of_val};

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    /// Meaning depends on the shader. For scenery drawn by hall.rs: surface type,
    /// shelter, and the place on the lightmap.
    uv: [f32; 4],
    color: [f32; 4],
    /// For faces of boxes: how far it is to each of the four edges, as 50 minus the
    /// distance in metres. 0 means there is no edge anywhere near (see hall.frag).
    rim: [f32; 4],
}

pub(super) struct Batch {
    vertices: Vec<Vertex>,
    template: Vertex,
}
impl Default for Batch {
    fn default() -> Self {
        Self {
            vertices: Vec::new(),
            template: Vertex {
                position: [0.; 3],
                normal: [0., 0., 1.],
                uv: [0., 0., 0., 1.],
                color: [1.; 4],
                rim: [0.; 4],
            },
        }
    }
}
impl Batch {
    pub(super) fn color(&mut self, c: u32, a: f32) {
        self.template.color = [
            (c >> 16) as f32 / 255.,
            ((c >> 8) & 255) as f32 / 255.,
            (c & 255) as f32 / 255.,
            a,
        ];
    }
    /// The four colour values as they are, for shaders that use them their own way.
    pub(super) fn tint(&mut self, c: [f32; 4]) {
        self.template.color = c;
    }
    pub(super) fn normal(&mut self, x: f32, y: f32, z: f32) {
        self.template.normal = [x, y, z];
    }
    pub(super) fn tex(&mut self, x: f32, y: f32, z: f32) {
        // The last component stays 1 until the vertex gets a place on the lightmap.
        self.template.uv = [x, y, z, 1.];
    }
    /// All four numbers at once, for shaders that use them their own way.
    pub(super) fn tag(&mut self, t: [f32; 4]) {
        self.template.uv = t;
    }
    /// Tell the last quad how far each of its corners is from the edges of the face.
    pub(super) fn rims(&mut self, corners: [[f32; 4]; 4]) {
        let from = self.vertices.len() - 4;
        for (v, rim) in self.vertices[from..].iter_mut().zip(corners) {
            v.rim = rim.map(|d| (50. - d).max(0.));
        }
    }
    pub(super) fn count(&self) -> usize {
        self.vertices.len()
    }
    /// Position of one vertex.
    pub(super) fn place(&self, i: usize) -> V {
        let [x, y, z] = self.vertices[i].position;
        V(x, y, z)
    }
    /// Change the fourth colour value of every vertex from number `from` on.
    pub(super) fn gloss(&mut self, from: usize, a: f32) {
        for v in &mut self.vertices[from..] {
            v.color[3] = a;
        }
    }
    /// Point a vertex at its texel on the lightmap (see bake.rs).
    pub(super) fn baked(&mut self, i: usize, spot: [f32; 2]) {
        self.vertices[i].uv[2..].copy_from_slice(&spot);
    }
    pub(super) fn vertex(&mut self, p: V) {
        self.vertices.push(Vertex {
            position: [p.0, p.1, p.2],
            ..self.template
        });
    }
    /// Position, normal and colour of every corner, four per quad. Lets actor.rs
    /// copy armour built with the usual helpers into a skinned mesh.
    pub(super) fn corners(&self) -> impl Iterator<Item = ([f32; 3], [f32; 3], [f32; 4])> + '_ {
        self.vertices
            .iter()
            .map(|v| (v.position, v.normal, v.color))
    }
    pub(super) fn quad(&mut self, p: V, u: V, v: V) {
        for q in [p, p + u, p + u + v, p + v] {
            self.vertex(q);
        }
    }
}

fn triangles(count: usize) -> Vec<u32> {
    assert_eq!(count % 4, 0, "incomplete quad");
    let end = u32::try_from(count).expect("mesh exceeds u32 index range");
    (0..end)
        .step_by(4)
        .flat_map(|i| [i, i + 1, i + 3, i + 1, i + 2, i + 3])
        .collect()
}

const ARRAY: u32 = 0x8892;
const ELEMENT: u32 = 0x8893;
const FLOAT: u32 = 0x1406;
const STATIC: u32 = 0x88e4;
const STREAM: u32 = 0x88e0;
extern "C" {
    fn glGenVertexArrays(n: i32, ids: *mut u32);
    fn glBindVertexArray(id: u32);
    fn glDeleteVertexArrays(n: i32, ids: *const u32);
    fn glGenBuffers(n: i32, ids: *mut u32);
    fn glBindBuffer(target: u32, id: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glDeleteBuffers(n: i32, ids: *const u32);
    fn glEnableClientState(array: u32);
    fn glClientActiveTexture(unit: u32);
    fn glVertexPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glNormalPointer(kind: u32, stride: i32, ptr: *const c_void);
    fn glTexCoordPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glColorPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glDrawElements(mode: u32, count: i32, kind: u32, indices: *const c_void);
    fn glTexCoord4f(s: f32, t: f32, r: f32, q: f32);
    fn glGenLists(range: i32) -> u32;
    fn glDeleteLists(first: u32, count: i32);
}

struct Buffers {
    vao: u32,
    buffers: [u32; 2],
    count: i32,
    capacity: usize,
}
impl Buffers {
    unsafe fn new() -> Self {
        let mut gpu = Self {
            vao: 0,
            buffers: [0; 2],
            count: 0,
            capacity: 0,
        };
        glGenVertexArrays(1, &mut gpu.vao);
        glGenBuffers(2, gpu.buffers.as_mut_ptr());
        glBindVertexArray(gpu.vao);
        glBindBuffer(ARRAY, gpu.buffers[0]);
        glBindBuffer(ELEMENT, gpu.buffers[1]);
        // Use compatibility inputs until the world shader drops built-ins.
        let stride = size_of::<Vertex>() as i32;
        for attr in [0x8074, 0x8075, 0x8076, 0x8078] {
            glEnableClientState(attr);
        }
        glVertexPointer(
            3,
            FLOAT,
            stride,
            offset_of!(Vertex, position) as *const c_void,
        );
        glNormalPointer(FLOAT, stride, offset_of!(Vertex, normal) as *const c_void);
        glTexCoordPointer(4, FLOAT, stride, offset_of!(Vertex, uv) as *const c_void);
        glColorPointer(4, FLOAT, stride, offset_of!(Vertex, color) as *const c_void);
        // The distances to the edges travel as a second set of texture coordinates.
        glClientActiveTexture(0x84c1);
        glEnableClientState(0x8078);
        glTexCoordPointer(4, FLOAT, stride, offset_of!(Vertex, rim) as *const c_void);
        glClientActiveTexture(0x84c0);
        glBindVertexArray(0);
        glBindBuffer(ARRAY, 0);
        assert_eq!(glGetError(), 0, "vertex array setup failed");
        gpu
    }
    unsafe fn upload(&mut self, vertices: &[Vertex], indices: Option<&[u32]>, usage: u32) {
        glBindVertexArray(self.vao);
        glBindBuffer(ARRAY, self.buffers[0]);
        glBufferData(
            ARRAY,
            size_of_val(vertices) as isize,
            vertices.as_ptr().cast(),
            usage,
        );
        if let Some(indices) = indices {
            glBufferData(
                ELEMENT,
                size_of_val(indices) as isize,
                indices.as_ptr().cast(),
                STATIC,
            );
            self.capacity = indices.len();
            self.count = indices.len().try_into().unwrap();
        }
        glBindVertexArray(0);
        glBindBuffer(ARRAY, 0);
    }
    unsafe fn draw(&self) {
        glBindVertexArray(self.vao);
        glDrawElements(4, self.count, 0x1405, std::ptr::null());
        glBindVertexArray(0);
    }
}
impl Drop for Buffers {
    fn drop(&mut self) {
        unsafe {
            glDeleteVertexArrays(1, &self.vao);
            glDeleteBuffers(2, self.buffers.as_ptr());
        }
    }
}

unsafe fn immediate(vertices: impl Iterator<Item = Vertex>, mode: u32) {
    glBegin(mode);
    for v in vertices {
        let [x, y, z] = v.position;
        let [nx, ny, nz] = v.normal;
        let [u, w, s, q] = v.uv;
        let [r, g, b, a] = v.color;
        glColor4f(r, g, b, a);
        glNormal3f(nx, ny, nz);
        glTexCoord4f(u, w, s, q);
        glVertex3f(x, y, z);
    }
    glEnd();
}

pub(super) struct Mesh {
    gpu: Option<Buffers>,
    list: u32,
}
impl Mesh {
    pub(super) unsafe fn build(legacy: bool, make: impl FnOnce(&mut Batch)) -> Self {
        let mut batch = Batch::default();
        make(&mut batch);
        Self::upload(legacy, &batch.vertices, None)
    }
    pub(super) unsafe fn imported(legacy: bool, data: &assets::Mesh) -> Self {
        let vertices: Vec<_> = data
            .vertices
            .iter()
            .map(|&[x, y, z, a, b, c, u, v]| Vertex {
                position: [x, y, z],
                normal: [a, b, c],
                uv: [u, v, 0., 1.],
                color: [1.; 4],
                rim: [0.; 4],
            })
            .collect();
        Self::upload(legacy, &vertices, Some(&data.indices))
    }
    /// A piece of furniture. The third texture coordinate is the picture's number.
    pub(super) unsafe fn furniture(legacy: bool, item: &assets::Item) -> Self {
        let vertices: Vec<_> = item
            .vertices
            .iter()
            .map(|&[x, y, z, a, b, c, u, v, layer]| Vertex {
                position: [x, y, z],
                normal: [a, b, c],
                uv: [u, v, layer, 1.],
                color: [1.; 4],
                rim: [0.; 4],
            })
            .collect();
        Self::upload(legacy, &vertices, Some(&item.indices))
    }
    unsafe fn upload(legacy: bool, vertices: &[Vertex], indices: Option<&[u32]>) -> Self {
        if legacy {
            let list = glGenLists(1);
            assert_ne!(list, 0);
            glNewList(list, 4864);
            match indices {
                Some(i) => immediate(i.iter().map(|&j| vertices[j as usize]), 4),
                None => immediate(vertices.iter().copied(), 7),
            }
            glEndList();
            Self { gpu: None, list }
        } else {
            let mut gpu = Buffers::new();
            let quads;
            let indices = if let Some(i) = indices {
                i
            } else {
                quads = triangles(vertices.len());
                &quads
            };
            gpu.upload(vertices, Some(indices), STATIC);
            assert_eq!(glGetError(), 0, "geometry upload failed");
            Self {
                gpu: Some(gpu),
                list: 0,
            }
        }
    }
    pub(super) unsafe fn draw(&self) {
        match &self.gpu {
            Some(gpu) => gpu.draw(),
            None => glCallList(self.list),
        }
    }
}
impl Drop for Mesh {
    fn drop(&mut self) {
        if self.list != 0 {
            unsafe { glDeleteLists(self.list, 1) }
        }
    }
}

// Only changing effects, loot, and aim markers need a per-frame upload.
#[derive(Default)]
pub(super) struct Stream {
    pub batch: Batch,
    gpu: Option<Buffers>,
}
impl Stream {
    pub(super) unsafe fn flush(&mut self, legacy: bool) {
        let vertices = &mut self.batch.vertices;
        if vertices.is_empty() {
            return;
        }
        if legacy {
            immediate(vertices.iter().copied(), 7);
        } else {
            let gpu = self.gpu.get_or_insert_with(|| Buffers::new());
            assert_eq!(vertices.len() % 4, 0);
            let count = vertices.len() / 4 * 6;
            let indices =
                (count > gpu.capacity).then(|| triangles(vertices.len().next_power_of_two()));
            gpu.upload(vertices, indices.as_deref(), STREAM);
            gpu.count = count.try_into().unwrap();
            gpu.draw();
        }
        vertices.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quads_keep_winding_and_do_not_share_edges() {
        assert_eq!(triangles(8), [0, 1, 3, 1, 2, 3, 4, 5, 7, 5, 6, 7]);
    }
    #[test]
    fn skinned_guard_has_ground_contact_throughout_walk() {
        let data = assets::read("cesium.nsk");
        let poses = super::super::skin::walk_batches(&data);
        let mut last = None;
        for b in poses {
            let foot = b
                .vertices
                .iter()
                .map(|v| v.position[1])
                .fold(f32::MAX, f32::min);
            assert!(foot.abs() < 0.001, "floor offset {foot}");
            assert!(b
                .vertices
                .iter()
                .all(|v| v.position.iter().all(|x| x.is_finite() && x.abs() < 1.4)));
            let ankle = b.vertices[0].position;
            assert_ne!(last, Some(ankle));
            last = Some(ankle);
        }
    }
    #[test]
    fn vertices_preserve_surface_tags() {
        let mut b = Batch::default();
        b.color(0xff0080, 0.25);
        b.quad(O, X, Y);
        assert_eq!(b.vertices[0].color, [1., 0., 128. / 255., 0.25]);
        assert_eq!(b.vertices[3].uv, [0., 0., 0., 1.]);
    }
}
