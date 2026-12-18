# Understanding Fixed-Chunk File Reading in Rust

When reading files in fixed-size chunks in Rust, you will often see this pattern:

```rust
// Append newly read chunk onto any leftover partial line
carry.extend_from_slice(&chunk[..bytes_read]);
```

Think of this line like **pouring water from a measuring cup (`chunk`) into a mixing bowl (`carry`)**.

---

## 1. Why `chunk` Isn't Always Full

`chunk` is a fixed-size bucket with **65,536 slots** (`[u8; 65536]`). When your program asks the operating system (OS) to read from a file, it hands over this empty bucket.

* Most of the time, the OS fills all 65,536 slots.
* At the **very end of the file**, there might only be **200 bytes left**. The OS puts those 200 new bytes into the first 200 slots and leaves whatever old data was in the remaining 65,336 slots untouched.
* `bytes_read` is simply the number `200`—telling you how many slots actually got fresh data.

---

## 2. What `&chunk[..bytes_read]` Does

The `..` syntax creates a **window** (called a *slice* in Rust) that looks only at the fresh data from index `0` up to `bytes_read`.

* Instead of grabbing the whole 65,536-byte bucket (which includes stale leftover bytes at the end), `&chunk[..bytes_read]` says: *"Only look at the first 200 bytes that were just read."*

---

## 3. What `carry.extend_from_slice(...)` Does

Because you read a file in fixed chunks, a line of text often gets **chopped in half** at the edge of a chunk.

* **`carry`** (`Vec<u8>`) is your waiting room. It holds the unfinished half of a line from the previous read.
* **`extend_from_slice`** glues the fresh bytes from `chunk` directly onto the back of `carry` so the two halves become a complete line again.

---

## 4. A Simple Real-World Example

Suppose your file has the text `"cat\ndog\n"`, and your bucket (`chunk`) can only hold **5 letters** at a time:

1. **First Read (`bytes_read = 5`):**
   * `chunk` gets `['c', 'a', 't', '\n', 'd']`.
   * All 5 slots are glued into `carry` -> `"cat\nd"`.
   * Your code sees `"cat\n"` is a finished line, checks it for a match, and removes `"cat\n"` from `carry`.
   * The unfinished letter **`"d"`** stays behind in `carry`.

2. **Second Read (`bytes_read = 3`):**
   * Only 3 letters are left in the file (`'o'`, `'g'`, `'\n'`).
   * `chunk` now looks like `['o', 'g', '\n', '\n', 'd']`. Notice the last two slots still have old leftover bytes from Read 1!
   * `&chunk[..bytes_read]` ignores the leftover bytes and grabs only **`['o', 'g', '\n']`**.
   * `carry.extend_from_slice(...)` glues `"og\n"` onto `"d"`, giving you the complete word **`"dog\n"`**.
