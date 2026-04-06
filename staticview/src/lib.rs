#![no_std]

extern crate alloc;

use alloc::alloc::{Layout, alloc, dealloc};
use core::fmt;
use core::ops::Deref;

pub struct SlicePart {
    pub ptr: *const u8,
    pub align: usize,
    pub total_size: usize,
    pub elem_size: usize,
}

pub struct StaticBox<T> {
    inline_buf: *const u8,
    layout: Layout,
    value: T,
}

impl<T> AsRef<T> for StaticBox<T> {
    fn as_ref(&self) -> &T {
        &self.value
    }
}

impl<T> Deref for StaticBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
unsafe impl<T: 'static> StaticView for StaticBox<T> {
    type Static = T;

    fn static_view(self) -> StaticBox<Self::Static> {
        self
    }
}

unsafe impl<T: Send> Send for StaticBox<T> {}
unsafe impl<T: Sync> Sync for StaticBox<T> {}

impl<T: fmt::Debug> fmt::Debug for StaticBox<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.value, f)
    }
}

impl<T: fmt::Display> fmt::Display for StaticBox<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.value, f)
    }
}

impl<T> Drop for StaticBox<T> {
    fn drop(&mut self) {
        if self.layout.size() > 0 {
            unsafe {
                dealloc(self.inline_buf as *mut u8, self.layout);
            }
        }
    }
}

pub fn extract_slice_part<T, I>(data: &T) -> SlicePart
where
    I: Copy,
    T: AsRef<[I]> + ?Sized,
{
    let slice = data.as_ref();
    let elem_size = size_of::<I>();
    SlicePart {
        ptr: slice.as_ptr() as _,
        align: align_of::<I>(),
        total_size: elem_size * slice.len(),
        elem_size,
    }
}

fn padding_needed(offset: usize, align: usize) -> usize {
    let misalign = offset % align;
    if misalign == 0 { 0 } else { align - misalign }
}

/// Trait for types that can produce a `StaticBox` with `'static` lifetime.
///
/// # Safety
/// Implementors must ensure all slice/borrowed fields in `Static` are
/// reconstructed from pointers into the `StaticBox`'s owned allocation.
pub unsafe trait StaticView {
    type Static: 'static;
    fn static_view(self) -> StaticBox<Self::Static>;
}

/// Allocate a single buffer and copy `N` slice parts into it.
/// Returns (allocated pointer, layout, array of new pointers per part).
///
/// # Safety
/// Caller must use the returned pointers only to reconstruct slices
/// with the correct element type and length.
pub unsafe fn alloc_and_copy<const N: usize>(parts: &[SlicePart; N]) -> (*const u8, Layout, [*const u8; N]) {
    let max_align = parts.iter().map(|p| p.align).max().unwrap_or(1);

    let mut total = 0usize;
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            total += padding_needed(total, part.align);
        }
        total += part.total_size;
    }

    if total == 0 {
        let mut ptrs = [core::ptr::null(); N];
        for (i, part) in parts.iter().enumerate() {
            ptrs[i] = part.align as *const u8;
        }
        return (max_align as *const u8, Layout::from_size_align(0, max_align).unwrap(), ptrs);
    }

    let layout = Layout::from_size_align(total, max_align).unwrap();
    let allocated = unsafe { alloc(layout) };
    assert!(!allocated.is_null(), "allocation failed");

    let mut offset = 0usize;
    let mut ptrs = [core::ptr::null(); N];

    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            offset += padding_needed(offset, part.align);
        }
        let dst = unsafe { allocated.add(offset) };
        if part.total_size > 0 {
            unsafe { core::ptr::copy_nonoverlapping(part.ptr, dst, part.total_size) };
        }
        ptrs[i] = dst as *const u8;
        offset += part.total_size;
    }

    (allocated, layout, ptrs)
}

/// Build a `StaticBox` from the allocation result and value.
///
/// # Safety
/// `value` must contain only pointers into `buf` or owned data.
pub unsafe fn build_static_box<T: 'static>(buf: *const u8, layout: Layout, value: T) -> StaticBox<T> {
    StaticBox {
        inline_buf: buf,
        layout,
        value,
    }
}

#[cfg(feature = "derive")]
pub use staticview_derive::StaticView;

#[cfg(feature = "serde")]
impl<T: serde::Serialize> serde::Serialize for StaticBox<T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}