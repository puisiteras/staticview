#![cfg(feature = "derive")]

use staticview::StaticView;

#[derive(Debug, Clone, Copy, StaticView)]
struct TestDerive<'a> {
    name: &'a str,
    vector: &'a [u16],
    score: usize,
}

#[test]
fn derive_basic() {
    let t = TestDerive {
        name: "Tirtha Ahmad Nazuha",
        vector: &[30, 09, 2006],
        score: 99,
    };

    let boxed = t.static_view();
    // Deref lets us access fields directly
    assert_eq!(boxed.name, "Tirtha Ahmad Nazuha");
    assert_eq!(boxed.vector, &[30, 09, 2006]);
    assert_eq!(boxed.score, 99);
}

#[test]
fn derive_empty_slices() {
    let t = TestDerive {
        name: "",
        vector: &[],
        score: 0,
    };
    let boxed = t.static_view();
    assert_eq!(boxed.name, "");
    assert_eq!(boxed.vector, &[] as &[u16]);
    assert_eq!(boxed.score, 0);
}

#[derive(Debug, Clone, Copy, StaticView)]
struct OnlySlices<'a> {
    a: &'a [u64],
    b: &'a str,
    c: &'a [u8],
}

#[test]
fn derive_mixed_alignment() {
    let t = OnlySlices {
        a: &[1u64, 2, 3],
        b: "hello",
        c: &[10u8, 20, 30, 40],
    };
    let boxed = t.static_view();
    assert_eq!(boxed.a, &[1u64, 2, 3]);
    assert_eq!(boxed.b, "hello");
    assert_eq!(boxed.c, &[10u8, 20, 30, 40]);
}
