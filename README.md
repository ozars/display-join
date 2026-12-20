# display-join

A small helper for formatting iterables as joined display output.

## Usage

```rust
use display_join::DisplayJoinExt;

let values = vec![1, 2, 3];

assert_eq!(values.display_join().to_string(), "1, 2, 3");
assert_eq!(values.display_join().separator(" | ").trailing().to_string(), "1 | 2 | 3 | ");
```

## `RefCell` note

`DisplayJoin` uses `RefCell` so the iterator can be advanced inside `std::fmt::Display::fmt`, which only takes `&self`.

Implications:

- A `DisplayJoin` value is not `Sync`.
- Formatting it exhausts the iterator.
- Formatting the same `DisplayJoin` value again produces an empty string.
- It is not meant to be formatted more than once.
