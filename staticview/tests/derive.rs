#![cfg(feature = "derive")]
#[cfg(test)]
mod derive {
    use std::{borrow::Cow, println};
    
    use staticview::{StaticBox, StaticView};
    
    #[derive(Debug, Clone, StaticView)]
    struct TestDerive<'a> {
        name: Cow<'a, str>,
        vector: &'a [u16],
        owned_data: String,
        score: usize,
    }
    
    #[test]
    fn derive_basic() {
        let t = TestDerive {
            name: Cow::Borrowed("Tirtha Ahmad Nazuha"),
            vector: &[30, 09, 2006],
            owned_data: "yee".to_string(),
            score: 99,
        };
    
        let boxed = t.static_view();
        // Deref lets us access fields directly
        assert_eq!(boxed.name, "Tirtha Ahmad Nazuha");
        assert_eq!(boxed.vector, &[30, 09, 2006]);
        assert_eq!(boxed.score, 99);

        println!("{:?}", boxed);
    }
    
    #[test]
    fn derive_empty_slices() {
        let t = TestDerive {
            name: Cow::Owned("".to_string()),
            vector: &[],
            owned_data: "".to_string(),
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

    #[derive(Debug, StaticView)]
    struct MultiLayerStaticView<'a> {
        name: &'a str,
        inner: StaticBox<OnlySlices<'static>>,
    }

    fn create_multi_layer_data() -> StaticBox<MultiLayerStaticView<'static>> {
        let t = MultiLayerStaticView {
            name: "Hello",
            inner: OnlySlices { a: &[1u64, 2, 3], b: "hello", c: &[10u8, 20, 30] }.static_view()
        };
        t.static_view()
    }

    #[test]
    fn derive_multi_layer_static_view() {
        println!("{:?}", create_multi_layer_data());
    }

    struct RecursivedAndRefData<'a> {
        name: &'a str,
        inner: OnlySlices<'a>,
        ref_inner: &'a OnlySlices<'a>
    }

    #[test]
    fn derive_recursived_and_ref_data() {
        todo!("tolong impelement testnya juga")
    }
}

