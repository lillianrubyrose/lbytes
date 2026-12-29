# lbytes

Incredibly simple byte read/write library: numbers and strings, big endian, on everything that is `Read` or `Write`.

```rust
use lbytes::{BytesReadExt, BytesWriteExt};

let mut buffer = Vec::new();
buffer.write_u16(1337)?;
buffer.write_string("meow")?;

let mut reader = buffer.as_slice();
assert_eq!(reader.read_u16()?, 1337);
assert_eq!(reader.read_string()?, "meow");
```

## Where it lives

The main repository is [vcs.peoni.es/puppy/lbytes](https://vcs.peoni.es/puppy/lbytes), and
[github.com/lillianrubyrose/lbytes](https://github.com/lillianrubyrose/lbytes) is a mirror of it. Found a bug, or want something?
[Open an issue on GitHub](https://github.com/lillianrubyrose/lbytes/issues).

## License

MIT or Apache-2.0, as you like.
