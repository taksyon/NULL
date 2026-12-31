//! [`Batch`] collects corners, four per face, [`Mesh`] is a batch on the graphics card, and
//! [`Stream`] one that changes in every picture.
//!
//! CPU geometry is independent of GL. Upload once per mesh, then reuse it
//! across placements, views and passes. GL objects belong to the render thread.
use super::*;
use std::cell::{Cell, RefCell};
use std::mem::{align_of, offset_of, size_of, size_of_val};
use std::sync::Mutex;

#[path = "distant.rs"]
mod distant;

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

/// The same for things that never change, in 52 instead of 72 bytes. The graphics card
/// reads millions of these per picture, and how fast it can read is what slows it down.
/// Numbers with half the digits are enough for everything but places.
#[repr(C)]
struct Packed {
    position: [f32; 3],
    normal: [u16; 4],
    uv: [f32; 4],
    color: [u16; 4],
    /// The distances in metres, below zero to tell them from those in `Vertex`. "50 minus
    /// a little" would need all its digits.
    rim: [u16; 4],
}
impl Packed {
    fn new(v: &Vertex) -> Self {
        let [x, y, z] = v.normal.map(half);
        // The edge itself becomes the smallest number there is below zero.
        let far = |r: f32| if r <= 0. { 0 } else { half(r - 50.).max(0x8001) };
        // There are two kinds of zero, which are different numbers to whoever compares bits.
        let one = |x: f32| x + 0.;
        Self { position: v.position.map(one), normal: [x, y, z, 0], uv: v.uv.map(one), color: v.color.map(half), rim: v.rim.map(far) }
    }
    fn all(vertices: &[Vertex]) -> Vec<Self> {
        vertices.iter().map(Self::new).collect()
    }
    /// The same bits as plain numbers, to compare two of them quickly.
    fn words(&self) -> &[u32; 13] {
        const { assert!(size_of::<Packed>() == 52 && align_of::<Packed>() == 4) }
        unsafe { &*(self as *const Self).cast() }
    }
}
/// A number in 16 bits: one for the sign, five for the size, ten for the digits.
fn half(x: f32) -> u16 {
    let sign = ((x.to_bits() >> 16) & 0x8000) as u16;
    let x = x.abs();
    if x < 6.2e-5 {
        return 0; // as good as nothing
    }
    // Rounded to the nearest. The largest one is 65504.
    sign | (((x.min(65504.).to_bits() + 0x1000 - (112 << 23)) >> 13) as u16).min(0x7bff)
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
    /// All corners as plain bytes, to find out whether anything has changed (kept.rs).
    pub(super) fn bytes(&self) -> &[u8] {
        // A Vertex is nothing but numbers without gaps.
        unsafe { std::slice::from_raw_parts(self.vertices.as_ptr().cast(), std::mem::size_of_val(&self.vertices[..])) }
    }
    pub(super) fn color(&mut self, c: u32, a: f32) {
        self.template.color = [
            (c >> 16) as f32 / 255.,
            ((c >> 8) & 255) as f32 / 255.,
            (c & 255) as f32 / 255.,
            a,
        ];
    }
    /// The four colour values as they are: for shaders that use them their own way, and for
    /// light that is brighter than white.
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
    /// Take over everything from another batch, moved by `by`.
    pub(super) fn append(&mut self, other: Batch, by: V) {
        self.vertices.extend(other.vertices.into_iter().map(|mut v| {
            v.position = [v.position[0] + by.0, v.position[1] + by.1, v.position[2] + by.2];
            v
        }));
    }
    pub(super) fn count(&self) -> usize {
        self.vertices.len()
    }
    /// Cut off everything from vertex number `from` on.
    pub(super) fn cut_off(&mut self, from: usize) -> Batch {
        Batch { vertices: self.vertices.split_off(from), template: self.template }
    }
    /// Throw away the quads that lie completely `inside` of something.
    pub(super) fn clear_out(&mut self, inside: impl Fn(V) -> bool) {
        let place = |v: &Vertex| V(v.position[0], v.position[1], v.position[2]);
        let quads = self.vertices.chunks(4).filter(|quad| !quad.iter().all(|v| inside(place(v))));
        self.vertices = quads.flatten().copied().collect();
    }
    /// Take it apart into cubes of space, `side` metres wide. Every quad goes where its
    /// middle is, and keeps its place in the order.
    pub(super) fn split(self, side: f32) -> Vec<Batch> {
        let mut places: HashMap<[i32; 3], usize> = HashMap::new();
        let mut parts: Vec<Batch> = Vec::new();
        for quad in self.vertices.chunks(4) {
            let key = [0, 1, 2].map(|k| (quad.iter().map(|v| v.position[k]).sum::<f32>() / 4. / side).floor() as i32);
            let n = *places.entry(key).or_insert(parts.len());
            if n == parts.len() {
                parts.push(Batch::default());
            }
            parts[n].vertices.extend_from_slice(quad);
        }
        parts
    }
    /// Is there anything without a place on the lightmap?
    pub(super) fn unbaked(&self) -> bool {
        self.vertices.iter().any(|v| v.uv[3] >= 1.)
    }
    /// The smallest box around everything.
    pub(super) fn bounds(&self) -> (V, V) {
        self.vertices.iter().fold((V(9e9, 9e9, 9e9), V(-9e9, -9e9, -9e9)), |(a, b), v| {
            let [x, y, z] = v.position;
            (V(a.0.min(x), a.1.min(y), a.2.min(z)), V(b.0.max(x), b.1.max(y), b.2.max(z)))
        })
    }
    /// Position and colour values of one vertex, for tests.
    #[cfg(test)]
    pub(super) fn corner(&self, i: usize) -> (V, [f32; 4]) {
        (self.place(i), self.vertices[i].color)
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
    /// Every quad with its corners, the way it faces, its surface type, its colour, and the last
    /// of the numbers in `rims`. For gleam.rs, which looks for what shines.
    pub(super) fn quads(&self) -> impl Iterator<Item = ([V; 4], V, f32, [f32; 4], f32)> + '_ {
        self.vertices.chunks_exact(4).map(|q| {
            let place = |a: [f32; 3]| V(a[0], a[1], a[2]);
            let n = q.iter().fold(O, |sum, v| sum + place(v.normal)).unit();
            (std::array::from_fn(|k| place(q[k].position)), n, q[0].uv[0], q[0].color, 50. - q[0].rim[3])
        })
    }
    pub(super) fn quad(&mut self, p: V, u: V, v: V) {
        for q in [p, p + u, p + u + v, p + v] {
            self.vertex(q);
        }
    }
}

/// The two triangles of a quad.
const QUAD: [[usize; 3]; 2] = [[0, 1, 3], [1, 2, 3]];
fn triangles(count: usize) -> Vec<u32> {
    assert_eq!(count % 4, 0, "incomplete quad");
    let end = u32::try_from(count).expect("mesh exceeds u32 index range");
    (0..end)
        .step_by(4)
        .flat_map(|i| QUAD.into_iter().flatten().map(move |k| i + k as u32))
        .collect()
}

/// Where things of a kind were put lately. It forgets some of them, which costs a little
/// space and nothing else.
struct Lately(Box<[u32; 4096]>);
impl Lately {
    fn new() -> Self {
        Self(Box::new([u32::MAX; 4096]))
    }
    /// The number that was noted for something with the same content, or nearly by accident
    /// for something else. Whoever asks has to compare.
    fn slot(&mut self, words: &[u32]) -> &mut u32 {
        let mix = |h: u32, w: &u32| (h ^ w).wrapping_mul(0x9e37_79b1).rotate_left(13);
        &mut self.0[(words.iter().fold(7, mix).wrapping_mul(0x85eb_ca6b) >> 20) as usize]
    }
}

/// One piece of scenery the way the graphics card gets it.
///
/// Neighbours on a round thing share their corners, and so do the triangles of a face. Each
/// corner is kept once. That halves what has to be stored and read, and a corner that comes
/// up again soon is not worked out again either.
#[derive(Default)]
struct Piece {
    vertices: Vec<Packed>,
    /// The same corners for puddles, in which only walls show.
    slim: Vec<Slim>,
    /// Three corners for every triangle.
    indices: Vec<u32>,
    /// The same shape with nothing but places. All faces of a box meet in the same ones.
    places: Vec<[f32; 3]>,
    corners: Vec<u32>,
}
impl Piece {
    /// `walls`: all of it has its final shape already. A raindrop has not: its four corners
    /// lie in one point until the shader unfolds it.
    fn new(vertices: &[Vertex], walls: bool) -> Self {
        assert_eq!(vertices.len() % 4, 0, "incomplete quad");
        let mut piece = Self::default();
        let (mut whole, mut bare) = (Lately::new(), Lately::new());
        // The numbers of the four corners among the vertices and among the places.
        let mut quad = [[0; 2]; 4];
        for (i, v) in vertices.iter().enumerate() {
            let packed = Packed::new(v);
            let known = whole.slot(packed.words());
            if piece.vertices.get(*known as usize).is_none_or(|old| old.words() != packed.words()) {
                *known = piece.vertices.len() as u32;
                piece.vertices.push(packed);
                if walls {
                    piece.slim.push(Slim::new(v));
                }
            }
            let place = piece.vertices[*known as usize].position;
            let there = bare.slot(&place.map(f32::to_bits));
            if piece.places.get(*there as usize).is_none_or(|old| *old != place) {
                *there = piece.places.len() as u32;
                piece.places.push(place);
            }
            quad[i % 4] = [*known, *there];
            if i % 4 == 3 {
                for triangle in QUAD {
                    let [whole, bare] = [0, 1].map(|n| triangle.map(|k| quad[k][n]));
                    // Things made of triangles repeat a corner. What is left has no area.
                    let [a, b, c] = if walls { bare } else { whole };
                    if a != b && b != c && c != a {
                        piece.indices.extend(whole);
                        piece.corners.extend(bare);
                    }
                }
            }
        }
        piece
    }
    /// Turn the order of the triangles around, but not that of their corners: otherwise the
    /// distances would come out differently in the last digit.
    fn turn(&mut self) {
        for list in [&mut self.indices, &mut self.corners] {
            *list = list.rchunks(3).flatten().copied().collect();
        }
    }
}

/// Do the same with everything on a list, on all cores. The results keep their order.
fn side_by_side<A: Send, B: Send>(list: Vec<A>, work: impl Fn(A) -> B + Sync) -> Vec<B> {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(12);
    let (waiting, done) = (Mutex::new(list.into_iter().enumerate()), Mutex::new(Vec::new()));
    std::thread::scope(|all| {
        for _ in 0..workers {
            all.spawn(|| loop {
                let Some((i, item)) = waiting.lock().unwrap().next() else { break };
                let result = work(item);
                done.lock().unwrap().push((i, result));
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, result)| result).collect()
}

const ARRAY: u32 = 0x8892;
const ELEMENT: u32 = 0x8893;
const FLOAT: u32 = 0x1406;
const HALF: u32 = 0x140B;
const STATIC: u32 = 0x88e4;
const STREAM: u32 = 0x88e0;
extern "C" {
    fn glGenVertexArrays(n: i32, ids: *mut u32);
    fn glBindVertexArray(id: u32);
    fn glDeleteVertexArrays(n: i32, ids: *const u32);
    fn glGenBuffers(n: i32, ids: *mut u32);
    fn glBindBuffer(target: u32, id: u32);
    fn glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    fn glBufferSubData(target: u32, offset: isize, size: isize, data: *const c_void);
    fn glDeleteBuffers(n: i32, ids: *const u32);
    fn glEnableClientState(array: u32);
    fn glClientActiveTexture(unit: u32);
    fn glVertexPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glNormalPointer(kind: u32, stride: i32, ptr: *const c_void);
    fn glTexCoordPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glColorPointer(size: i32, kind: u32, stride: i32, ptr: *const c_void);
    fn glMultiDrawElements(mode: u32, count: *const i32, kind: u32, first: *const *const c_void, draws: i32);
    fn glDrawElements(mode: u32, count: i32, kind: u32, indices: *const c_void);
    fn glTexCoord4f(s: f32, t: f32, r: f32, q: f32);
    fn glGenLists(range: i32) -> u32;
    fn glDeleteLists(first: u32, count: i32);
}

/// Fill the buffer that is bound with one part of all pieces, one behind the other.
unsafe fn fill<T>(target: u32, pieces: &[Piece], part: impl Fn(&Piece) -> &Vec<T>) {
    let size = |p: &Piece| size_of_val(&part(p)[..]) as isize;
    glBufferData(target, pieces.iter().map(size).sum(), std::ptr::null(), STATIC);
    let mut at = 0;
    for p in pieces.iter().filter(|p| !part(p).is_empty()) {
        glBufferSubData(target, at, size(p), part(p).as_ptr().cast());
        at += size(p);
    }
}

struct Buffers {
    vao: u32,
    buffers: [u32; 2],
    count: i32,
    capacity: usize,
}
impl Buffers {
    unsafe fn empty() -> Self {
        let mut gpu = Self {
            vao: 0,
            buffers: [0; 2],
            count: 0,
            capacity: 0,
        };
        glGenVertexArrays(1, &mut gpu.vao);
        glGenBuffers(2, gpu.buffers.as_mut_ptr());
        gpu
    }
    /// `packed`: for `Packed` vertices instead of plain ones.
    unsafe fn new(packed: bool) -> Self {
        let gpu = Self::empty();
        glBindVertexArray(gpu.vao);
        glBindBuffer(ARRAY, gpu.buffers[0]);
        glBindBuffer(ELEMENT, gpu.buffers[1]);
        // Use compatibility inputs until the world shader drops built-ins.
        let stride = if packed { size_of::<Packed>() } else { size_of::<Vertex>() } as i32;
        let (small, normal, uv, color, rim) = if packed {
            (HALF, offset_of!(Packed, normal), offset_of!(Packed, uv), offset_of!(Packed, color), offset_of!(Packed, rim))
        } else {
            (FLOAT, offset_of!(Vertex, normal), offset_of!(Vertex, uv), offset_of!(Vertex, color), offset_of!(Vertex, rim))
        };
        for attr in [0x8074, 0x8075, 0x8076, 0x8078] {
            glEnableClientState(attr);
        }
        glVertexPointer(
            3,
            FLOAT,
            stride,
            offset_of!(Vertex, position) as *const c_void,
        );
        glNormalPointer(small, stride, normal as *const c_void);
        glTexCoordPointer(4, FLOAT, stride, uv as *const c_void);
        glColorPointer(4, small, stride, color as *const c_void);
        // The distances to the edges travel as a second set of texture coordinates.
        glClientActiveTexture(0x84c1);
        glEnableClientState(0x8078);
        glTexCoordPointer(4, small, stride, rim as *const c_void);
        glClientActiveTexture(0x84c0);
        glBindVertexArray(0);
        glBindBuffer(ARRAY, 0);
        assert_eq!(glGetError(), 0, "vertex array setup failed");
        gpu
    }
    /// `T` is `Packed` or `Vertex`, as it was said in `new`.
    unsafe fn upload<T>(&mut self, vertices: &[T], indices: Option<&[u32]>, usage: u32) {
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
        // Some drivers complain about a buffer with nothing in it.
        if self.count == 0 {
            return;
        }
        meter::drew(1, self.count);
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
    /// A piece of furniture. The third texture coordinate is the picture's number: large ones
    /// count from 0, small ones from 1000. In a file both start afresh (small ones at 100), so
    /// `before` says how many of each lie on the graphics card already.
    pub(super) unsafe fn furniture(legacy: bool, item: &assets::Item, before: [usize; 2]) -> Self {
        let vertices: Vec<_> = item
            .vertices
            .iter()
            .map(|&[x, y, z, a, b, c, u, v, layer]| Vertex {
                position: [x, y, z],
                normal: [a, b, c],
                uv: [u, v, if layer < 100. { layer + before[0] as f32 } else { layer + 900. + before[1] as f32 }, 1.],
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
            let mut gpu = Buffers::new(true);
            if let Some(indices) = indices {
                gpu.upload(&Packed::all(vertices), Some(indices), STATIC);
            } else {
                let piece = Piece::new(vertices, false);
                gpu.upload(&piece.vertices, Some(&piece.indices), STATIC);
            }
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

/// How much of a vertex a pass has to read. The less, the faster.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Form {
    /// Positions alone.
    Bare,
    /// With the normal and the colour, for the blurred image in puddles.
    Plain,
    Full,
}
/// A vertex of the second kind.
#[repr(C)]
struct Slim {
    position: [f32; 3],
    normal: [i8; 4],
    color: [u8; 4],
}
impl Slim {
    fn new(v: &Vertex) -> Self {
        let [x, y, z] = v.normal.map(|x| (x * 127.).round() as i8);
        Self { position: v.position, normal: [x, y, z, 0], color: v.color.map(|x| (x * 255.).round() as u8) }
    }
}

/// Many pieces of scenery in one place. Switching from one mesh to another is what costs
/// the processor most, so all of them share the same buffers, and passes that treat every
/// piece alike draw them with a single command.
#[derive(Default)]
pub(super) struct Depot {
    /// With --legacy-geometry there is one display list per piece instead.
    lists: Vec<Mesh>,
    legacy: bool,
    /// Turn the order of the triangles around, for pieces whose distances are known before
    /// they are drawn (`Hidden::lay`). Where two faces share a place, the last one drawn
    /// wins then instead of the first one.
    backwards: bool,
    /// Pieces that are not on the graphics card yet. With their patches if they also get a
    /// simple version.
    waiting: Vec<(Batch, Option<Vec<bake::Patch>>)>,
    parts: Vec<Part>,
    /// Who is looking, and from how many metres on the simple version is good enough.
    view: Cell<Option<(V, f32)>>,
    whole: Option<Buffers>,
    /// The same shapes once more with nothing but positions, for passes that only ask how
    /// far away something is. Much less for the graphics card to read.
    bare: Option<Buffers>,
    /// And with little more than that, using the indices of the whole.
    plain: Option<Buffers>,
}
/// Where a piece begins in the indices, and how many it has.
struct Part {
    full: (usize, i32),
    /// The same for the way it looks from afar (distant.rs).
    simple: Option<(usize, i32)>,
    bounds: (V, V),
}
impl Depot {
    pub(super) fn new(legacy: bool, backwards: bool) -> Self {
        Self { legacy, backwards, ..Self::default() }
    }
    /// The next piece. They are numbered from 0.
    pub(super) unsafe fn add(&mut self, batch: Batch) {
        if self.legacy {
            return self.lists.push(Mesh::upload(true, &batch.vertices, None));
        }
        self.waiting.push((batch, None));
    }
    /// The same for a piece that is also seen from afar. The patches tell what belongs together.
    pub(super) unsafe fn add_large(&mut self, batch: Batch, patches: Vec<bake::Patch>) {
        if self.legacy {
            return self.add(batch);
        }
        self.waiting.push((batch, Some(patches)));
    }
    /// From now on somebody looks from `eye`: pieces with a simple version are drawn that way
    /// if they are far enough away. `wide`: tangent of half the field of view, 0 if the
    /// simple version always does. Everything that belongs to one picture has to be drawn with
    /// the same choice, or its parts do not fit together.
    pub(super) fn look(&self, eye: V, wide: f32) {
        self.view.set(Some((eye, if wide > 0. { distant::AFAR / wide } else { 0. })));
    }
    /// Where the indices of a piece begin, and how many it has, for whoever is looking.
    fn part(&self, i: usize) -> (usize, i32) {
        let part = &self.parts[i];
        match (part.simple, self.view.get()) {
            (Some(simple), Some((eye, afar))) if lamps::gap(eye, part.bounds.0, part.bounds.1) >= afar => simple,
            _ => part.full,
        }
    }
    /// Send everything to the graphics card. Nothing can be added after that.
    pub(super) unsafe fn finish(&mut self) {
        if self.legacy {
            return;
        }
        // Only scenery that is drawn backwards also shows in puddles this way.
        let backwards = self.backwards;
        let done = side_by_side(std::mem::take(&mut self.waiting), |(batch, patches)| {
            let weld = |batch: &Batch| {
                let mut piece = Piece::new(&batch.vertices, backwards);
                if backwards {
                    piece.turn();
                }
                piece
            };
            (weld(&batch), patches.map(|patches| weld(&distant::simple(&batch, &patches))), batch.bounds())
        });
        // All pieces lie behind each other, so their corners get new numbers.
        let (mut vertices, mut places, mut indices) = (0, 0, 0);
        let mut line_up = |piece: &mut Piece| {
            piece.indices.iter_mut().for_each(|i| *i += vertices);
            piece.corners.iter_mut().for_each(|i| *i += places);
            let part = (indices, piece.indices.len() as i32);
            vertices = u32::try_from(vertices as usize + piece.vertices.len()).expect("too much scenery");
            places += piece.places.len() as u32;
            indices += piece.indices.len();
            part
        };
        let mut pieces = Vec::new();
        for (mut full, mut simple, bounds) in done {
            self.parts.push(Part { full: line_up(&mut full), simple: simple.as_mut().map(&mut line_up), bounds });
            pieces.push(full);
            pieces.extend(simple);
        }
        let whole = Buffers::new(true);
        glBindVertexArray(whole.vao);
        glBindBuffer(ARRAY, whole.buffers[0]);
        fill(ARRAY, &pieces, |p| &p.vertices);
        fill(ELEMENT, &pieces, |p| &p.indices);
        let bare = Buffers::empty();
        glBindVertexArray(bare.vao);
        glBindBuffer(ARRAY, bare.buffers[0]);
        glBindBuffer(ELEMENT, bare.buffers[1]);
        glEnableClientState(0x8074);
        glVertexPointer(3, FLOAT, 12, std::ptr::null());
        fill(ARRAY, &pieces, |p| &p.places);
        fill(ELEMENT, &pieces, |p| &p.corners);
        if backwards {
            let plain = Buffers::empty();
            glBindVertexArray(plain.vao);
            glBindBuffer(ARRAY, plain.buffers[0]);
            glBindBuffer(ELEMENT, whole.buffers[1]);
            for part in [0x8074, 0x8075, 0x8076] {
                glEnableClientState(part);
            }
            glVertexPointer(3, FLOAT, 20, std::ptr::null());
            glNormalPointer(0x1400, 20, 12 as *const c_void);
            glColorPointer(4, 0x1401, 20, 16 as *const c_void);
            fill(ARRAY, &pieces, |p| &p.slim);
            self.plain = Some(plain);
        }
        glBindVertexArray(0);
        glBindBuffer(ARRAY, 0);
        assert_eq!(glGetError(), 0, "scenery upload failed");
        self.whole = Some(whole);
        self.bare = Some(bare);
    }
    /// Get ready for `draw` and `draw_all`, with as much as the program asks for. Until
    /// `close`, no other mesh may be drawn.
    pub(super) unsafe fn open(&self, form: Form) {
        let buffers = match form {
            Form::Bare => &self.bare,
            Form::Plain if self.plain.is_some() => &self.plain,
            _ => &self.whole,
        };
        if let Some(b) = buffers {
            glBindVertexArray(b.vao);
        }
    }
    pub(super) unsafe fn close(&self) {
        glBindVertexArray(0);
    }
    /// Several pieces that need nothing set in between.
    pub(super) unsafe fn draw_all(&self, list: &[usize]) {
        if self.legacy {
            return list.iter().for_each(|i| self.lists[*i].draw());
        }
        // Hundreds of calls a picture: the two lists are kept, not made anew each time.
        thread_local! {
            static LISTS: RefCell<(Vec<*const c_void>, Vec<i32>)> = const { RefCell::new((Vec::new(), Vec::new())) };
        }
        LISTS.with_borrow_mut(|(first, count)| {
            first.clear();
            count.clear();
            for part in list.iter().map(|i| self.part(*i)) {
                first.push((part.0 * 4) as *const c_void);
                count.push(part.1);
            }
            meter::drew(1, count.iter().sum());
            glMultiDrawElements(4, count.as_ptr(), 0x1405, first.as_ptr(), list.len() as i32);
        });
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
            let gpu = self.gpu.get_or_insert_with(|| Buffers::new(false));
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
    fn half_as_many_digits_are_enough() {
        let back = |h: u16| {
            let (size, digits) = ((h >> 10 & 31) as i32, (h & 1023) as f32);
            let x = if size == 0 { digits / 1024. * 2f32.powi(-14) } else { (1. + digits / 1024.) * 2f32.powi(size - 15) };
            if h & 0x8000 != 0 { -x } else { x }
        };
        for x in [0., 1., -1., 0.5, 2.5, 1. / 255., 0.7071, -3.003, 49.99, 6000.] {
            assert!((back(half(x)) - x).abs() <= x.abs() * 0.0005, "{x} became {}", back(half(x)));
        }
        assert_eq!([half(1.), half(-1.), half(0.)], [0x3c00, 0xbc00, 0]);
        assert_eq!(back(half(1e9)), 65504.);
    }
    #[test]
    fn distances_to_an_edge_survive_packing() {
        let mut b = Batch::default();
        b.quad(O, X, Y);
        b.rims([[0., 0.02, 3., 50.]; 4]);
        let p = Packed::new(&b.vertices[0]);
        assert_eq!(p.rim[3], 0, "no edge");
        // Even the edge itself is below zero, or it would count as no edge.
        assert!(p.rim[..3].iter().all(|r| r & 0x8000 != 0 && r & 0x7fff != 0));
        assert_eq!(p.rim[0], 0x8001);
        assert!((p.rim[1] & 0x7fff).abs_diff(half(0.02)) < 2);
    }
    #[test]
    fn only_what_lies_inside_is_cleared_out() {
        let mut b = Batch::default();
        box_faces(&mut b, O, V(1., 1., 1.));
        box_faces(&mut b, X * 3., V(1., 1., 1.));
        // One box is gone, and of the other the side that reaches in.
        b.clear_out(|p| p.0 < 2.8);
        assert_eq!(b.count(), 20);
    }
    #[test]
    fn splitting_loses_nothing() {
        let mut b = Batch::default();
        for i in 0..9 {
            box_faces(&mut b, V(i as f32 * 7., 0., 3.), V(1., 1., 1.));
        }
        let all = b.count();
        let parts = b.split(20.);
        assert!(parts.len() > 2);
        assert_eq!(parts.iter().map(Batch::count).sum::<usize>(), all);
        for p in &parts {
            let (low, high) = p.bounds();
            assert!((high - low).0 < 22., "{low:?} {high:?}");
        }
    }
    #[test]
    fn welded_shapes_keep_their_triangles() {
        let mut b = Batch::default();
        box_faces(&mut b, V(1., 2., 3.), V(1., 1., 1.));
        box_faces(&mut b, V(5., 2., 3.), V(2., 1., 1.));
        let piece = Piece::new(&b.vertices, true);
        assert_eq!((piece.vertices.len(), piece.slim.len(), piece.places.len()), (48, 48, 16));
        for ((i, j), k) in triangles(b.vertices.len()).into_iter().zip(&piece.indices).zip(&piece.corners) {
            let v = &b.vertices[i as usize];
            assert_eq!(Packed::new(v).words(), piece.vertices[*j as usize].words());
            assert_eq!(v.position, piece.places[*k as usize]);
        }
    }
    #[test]
    fn round_things_share_their_corners_and_have_no_empty_triangles() {
        // A cone: every quad ends in its tip, so half of its triangles have no area.
        let (mut cone, mut pipe) = (Batch::default(), Batch::default());
        let at = |i: i32| (i as f32 * 0.5).sin_cos();
        for i in 0..12 {
            for (batch, top) in [(&mut cone, 0.), (&mut pipe, 1.)] {
                for (k, r, y) in [(i, 1., 0.), (i + 1, 1., 0.), (i + 1, top, 1.), (i, top, 1.)] {
                    let (x, z) = at(k);
                    batch.normal(x, 0., z);
                    batch.vertex(V(x * r, y, z * r));
                }
            }
        }
        let (cone, pipe) = (Piece::new(&cone.vertices, true), Piece::new(&pipe.vertices, true));
        assert_eq!((pipe.vertices.len(), pipe.indices.len()), (26, 72));
        assert_eq!((cone.places.len(), cone.indices.len(), cone.corners.len()), (14, 36, 36));
        let mut turned = Piece { indices: vec![0, 1, 2, 3, 4, 5], ..Piece::default() };
        turned.turn();
        assert_eq!(turned.indices, [3, 4, 5, 0, 1, 2]);
    }
    #[test]
    fn raindrops_that_unfold_later_are_not_mistaken_for_nothing() {
        let mut drops = Batch::default();
        for i in 0..5 {
            for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                drops.normal(x, y, 0.);
                drops.vertex(V(i as f32, 2., 3.));
            }
        }
        assert_eq!(Piece::new(&drops.vertices, false).indices.len(), 30);
        assert_eq!(Piece::new(&drops.vertices, true).indices.len(), 0);
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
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
