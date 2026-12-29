//! Every simulation type declares its layout once through `data!`. The same
//! declaration drives cloning, quicksaves and the on-disk format, so a new
//! field cannot be forgotten by the save system.
//!
//! Example: `data! { struct Door { open: f32 } }` creates a normal public struct
//! that also knows how to write itself to bytes and read itself back.

pub trait Store: Sized {
    /// Append this value to `out` as bytes.
    fn put(&self, out: &mut Vec<u8>);
    /// Read a value from the front of `data` and move past it. `None` if the
    /// bytes run out or make no sense.
    fn get(data: &mut &[u8]) -> Option<Self>;
    /// Layout text. Saves from a different layout are rejected by its hash.
    fn shape(out: &mut String);
}

macro_rules! data {
    // First form: a struct. Each field is stored in the order it is declared.
    ($(#[$m:meta])* struct $n:ident { $($(#[$fm:meta])* $f:ident : $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone)]
        pub struct $n { $($(#[$fm])* pub $f: $t),* }
        #[cfg(test)]
        impl $n {
            /// Every field by its name, as it goes into a save. Tests compare two states.
            #[allow(dead_code)]
            pub fn parts(&self) -> Vec<(&'static str, Vec<u8>)> {
                vec![$((stringify!($f), {
                    let mut out = Vec::new();
                    $crate::store::Store::put(&self.$f, &mut out);
                    out
                })),*]
            }
        }
        impl $crate::store::Store for $n {
            fn put(&self, out: &mut Vec<u8>) {
                $($crate::store::Store::put(&self.$f, out);)*
            }
            fn get(data: &mut &[u8]) -> Option<Self> {
                Some(Self { $($f: $crate::store::Store::get(data)?),* })
            }
            fn shape(out: &mut String) {
                out.push_str(concat!(stringify!($n), "{"));
                $(
                    out.push_str(concat!(stringify!($f), ":"));
                    <$t as $crate::store::Store>::shape(out);
                    out.push(',');
                )*
                out.push('}');
            }
        }
    };
    // Second form: a list of plain names. Stored as one byte, its position.
    ($(#[$m:meta])* enum $n:ident { $($(#[$vm:meta])* $v:ident),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $n { $($(#[$vm])* $v),* }
        impl $n {
            #[allow(dead_code)]
            pub const ALL: &'static [Self] = &[$(Self::$v),*];
        }
        impl $crate::store::Store for $n {
            fn put(&self, out: &mut Vec<u8>) {
                out.push(*self as u8);
            }
            fn get(data: &mut &[u8]) -> Option<Self> {
                let i = u8::get(data)? as usize;
                Self::ALL.get(i).copied()
            }
            fn shape(out: &mut String) {
                out.push_str(concat!(stringify!($n), "[", $(stringify!($v), " "),*, "]"));
            }
        }
    };
}

// Numbers are stored as their raw little-endian bytes.
macro_rules! plain {
    ($($t:ty),*) => {$(
        impl Store for $t {
            fn put(&self, out: &mut Vec<u8>) {
                out.extend(self.to_le_bytes());
            }
            fn get(data: &mut &[u8]) -> Option<Self> {
                let (head, tail) = data.split_at_checked(size_of::<$t>())?;
                *data = tail;
                Some(Self::from_le_bytes(head.try_into().ok()?))
            }
            fn shape(out: &mut String) {
                out.push_str(stringify!($t));
            }
        }
    )*};
}
plain!(u8, u16, u32, i32, f32, u64);

impl Store for bool {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(*self as u8);
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        Some(u8::get(data)? != 0)
    }
    fn shape(out: &mut String) {
        out.push('b');
    }
}
// Lists and indices never approach four billion, so 32 bits are plenty.
impl Store for usize {
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u32).put(out);
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        Some(u32::get(data)? as usize)
    }
    fn shape(out: &mut String) {
        out.push('u');
    }
}
impl Store for crate::V {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
        self.2.put(out);
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        Some(crate::V(f32::get(data)?, f32::get(data)?, f32::get(data)?))
    }
    fn shape(out: &mut String) {
        out.push('V');
    }
}
// Text and lists are stored as a length followed by the contents.
impl Store for String {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend(self.as_bytes());
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        let n = usize::get(data)?;
        let (head, tail) = data.split_at_checked(n)?;
        *data = tail;
        String::from_utf8(head.into()).ok()
    }
    fn shape(out: &mut String) {
        out.push('S');
    }
}
impl<T: Store> Store for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        for v in self {
            v.put(out);
        }
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        let n = usize::get(data)?;
        // Every element takes at least one byte. Refuse absurd counts early.
        if n > data.len() {
            return None;
        }
        (0..n).map(|_| T::get(data)).collect()
    }
    fn shape(out: &mut String) {
        out.push('*');
        T::shape(out);
    }
}
impl<T: Store> Store for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_some().put(out);
        if let Some(v) = self {
            v.put(out);
        }
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        Some(if bool::get(data)? {
            Some(T::get(data)?)
        } else {
            None
        })
    }
    fn shape(out: &mut String) {
        out.push('?');
        T::shape(out);
    }
}
impl<T: Store, const N: usize> Store for [T; N] {
    fn put(&self, out: &mut Vec<u8>) {
        for v in self {
            v.put(out);
        }
    }
    fn get(data: &mut &[u8]) -> Option<Self> {
        let all: Option<Vec<T>> = (0..N).map(|_| T::get(data)).collect();
        all?.try_into().ok()
    }
    fn shape(out: &mut String) {
        out.push_str(&format!("[{N}]"));
        T::shape(out);
    }
}
// Small tuples such as (V, f32) store their parts in order.
macro_rules! tuple {
    ($($t:ident $i:tt),*) => {
        impl<$($t: Store),*> Store for ($($t,)*) {
            fn put(&self, out: &mut Vec<u8>) {
                $(self.$i.put(out);)*
            }
            fn get(data: &mut &[u8]) -> Option<Self> {
                Some(($($t::get(data)?,)*))
            }
            fn shape(out: &mut String) {
                $($t::shape(out);)*
            }
        }
    };
}
tuple!(A 0, B 1);
tuple!(A 0, B 1, C 2);
tuple!(A 0, B 1, C 2, D 3);

const MAGIC: &[u8; 8] = b"NULLSAV2";
/// Fingerprint of a type's fields (FNV-1a hash of its layout text).
fn layout<T: Store>() -> u64 {
    let mut text = String::new();
    T::shape(&mut text);
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}
/// Turn a value into a save file: marker, layout fingerprint, contents.
pub fn encode<T: Store>(value: &T) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    layout::<T>().put(&mut out);
    value.put(&mut out);
    out
}
/// Returns nothing for truncated, foreign or older-layout data.
pub fn decode<T: Store>(mut data: &[u8]) -> Option<T> {
    data = data.strip_prefix(MAGIC)?;
    if u64::get(&mut data)? != layout::<T>() {
        return None;
    }
    let value = T::get(&mut data)?;
    data.is_empty().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    data! {
        #[derive(PartialEq, Debug)]
        struct Old { hp: f32, rounds: Vec<i32> }
    }
    data! {
        #[derive(PartialEq, Debug)]
        struct New { hp: f32, rounds: Vec<i32>, flux: f32 }
    }
    #[test]
    fn a_save_of_another_build_or_half_a_save_is_refused_and_nothing_breaks() {
        let old = Old { hp: 80., rounds: vec![3, 4] };
        let data = encode(&old);
        assert_eq!(decode::<Old>(&data), Some(old));
        assert_eq!(decode::<New>(&data), None);
        // Cut off anywhere, with something behind it, or something else altogether.
        assert!((0..data.len()).all(|n| decode::<Old>(&data[..n]).is_none()));
        assert_eq!(decode::<Old>(&[&data[..], &[0]].concat()), None);
        assert_eq!(decode::<Old>(b"not a save"), None);
    }
}
