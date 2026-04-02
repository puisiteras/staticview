use staticview::*;

#[derive(Debug, Clone, Copy)]
struct TestManual<'a> {
    name: &'a str,
    vector: &'a [u16],
    score: usize,
}

unsafe impl<'a> StaticView for TestManual<'a> {
    type Static = TestManual<'static>;

    fn static_view(&self) -> StaticBox<Self::Static> {
        let parts = [
            extract_slice_part::<str, u8>(&self.name),
            extract_slice_part::<[u16], u16>(&self.vector),
        ];

        unsafe {
            let (buf, layout, ptrs) = alloc_and_copy(&parts);

            let value = TestManual {
                name: core::str::from_utf8_unchecked(
                    core::slice::from_raw_parts(ptrs[0], parts[0].total_size / parts[0].elem_size)
                ),
                vector: core::slice::from_raw_parts(
                    ptrs[1] as *const u16, parts[1].total_size / parts[1].elem_size
                ),
                score: self.score,
            };

            build_static_box(buf, layout, core::mem::transmute(value))
        }
    }
}

#[test]
fn manual_impl() {
    let t = TestManual {
        name: "Tirtha Ahmad Nazuha",
        vector: &[30, 09, 2006],
        score: 99,
    };

    let boxed = t.static_view();
    // test Deref
    assert_eq!(boxed.name, "Tirtha Ahmad Nazuha");
    assert_eq!(boxed.vector, &[30, 09, 2006]);
    assert_eq!(boxed.score, 99);
}

#[test]
fn empty_slices() {
    let t = TestManual {
        name: "",
        vector: &[],
        score: 0,
    };
    let boxed = t.static_view();
    assert_eq!(boxed.name, "");
    assert_eq!(boxed.vector, &[] as &[u16]);
    assert_eq!(boxed.score, 0);
}