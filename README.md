# staticview

**Erase lifetimes. Keep the data. One allocation.**

Turn any borrowed struct into a self-owning `'static` version — all slice data packed into a single heap allocation, no cloning strings into `String`, no `Vec` overhead. Just raw, flat memory.

## The Problem

You have a struct full of borrowed slices:

```rust
struct Packet<'a> {
    header: &'a str,
    payload: &'a [u8],
    tags: &'a [u32],
    seq: u64,
}
```

You need to send it across threads, store it in a collection, or return it from a function — but the lifetime `'a` won't let you. The typical fix? Clone everything into owned types (`String`, `Vec<u8>`, `Vec<u32>`). That's **3 separate allocations** for one struct.

## The Solution

`static-view` copies all slice data into **one contiguous allocation** and gives you back a `StaticBox<Packet<'static>>` that owns everything:

```rust
use static_view::StaticView;

#[derive(StaticView)]
struct Packet<'a> {
    header: &'a str,
    payload: &'a [u8],
    tags: &'a [u32],
    seq: u64,
}

let packet = Packet {
    header: "ACK",
    payload: &[0xFF, 0x01],
    tags: &[1, 2, 3],
    seq: 42,
};

let owned = packet.static_view();
// owned: StaticBox<Packet<'static>>
// all slice data lives in a single heap allocation
// access fields directly via Deref
assert_eq!(owned.header, "ACK");
assert_eq!(owned.seq, 42);
```

**1 struct, N slices, 1 allocation. Done.**

## Features

| Feature | What it does |
|---------|-------------|
| Single allocation | All borrowed slices packed into one aligned heap block |
| `#[derive(StaticView)]` | Auto-generates the implementation — just annotate your struct |
| `Deref` access | Use `boxed.field` directly, no `.as_ref()` needed |
| `no_std` compatible | Only requires `alloc`, no `std` dependency |
| Correct alignment | Proper padding between differently-aligned slice data |
| Zero overhead for owned fields | Non-slice fields (`usize`, `bool`, etc.) are just copied |

## Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
staticview = { version = "0.1.0", features = ["derive"] }
```

or run command: `cargo add staticview --features="derive"`

Annotate any struct that has one lifetime and borrowed slice fields:

```rust
use static_view::StaticView;

#[derive(StaticView)]
struct MyView<'a> {
    name: &'a str,
    data: &'a [u8],
    scores: &'a [f64],
    id: u64,          // owned fields just get copied
}
```

Call `.static_view()` to get a `StaticBox<MyView<'static>>`:

```rust
let view = MyView {
    name: "hello",
    data: &[1, 2, 3],
    scores: &[9.5, 8.0],
    id: 7,
};

let owned = view.static_view();
// `owned` is 'static — send it anywhere
assert_eq!(owned.name, "hello");
assert_eq!(owned.scores, &[9.5, 8.0]);
```

## How It Works

1. **Extract** — each `&str` / `&[T]` field is measured for size and alignment
2. **Allocate** — one heap block is allocated with correct total size and max alignment, padding inserted between differently-aligned regions
3. **Copy** — all slice data is `memcpy`'d into the block
4. **Reconstruct** — a new struct is built with slices pointing into the owned block
5. **Wrap** — the struct + allocation are bundled in `StaticBox`, which deallocates on drop

## Supported Field Types

| Type | Behavior |
|------|----------|
| `&'a str` | Copied into allocation, reconstructed as `&'static str` |
| `&'a [T]` | Copied into allocation, reconstructed as `&'static [T]` |
| `usize`, `bool`, `f64`, ... | Copied directly (no allocation needed) |

## License

MIT
