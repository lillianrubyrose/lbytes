//! Reads and writes numbers and strings, big endian, on everything that is [`Read`] or [`Write`].
//!
//! ```
//! use lbytes::{BytesReadExt, BytesWriteExt};
//!
//! let mut buffer = Vec::new();
//! buffer.write_u16(1337)?;
//! buffer.write_string("meow")?;
//!
//! let mut reader = buffer.as_slice();
//! assert_eq!(reader.read_u16()?, 1337);
//! assert_eq!(reader.read_string()?, "meow");
//! # Ok::<(), lbytes::Error>(())
//! ```

use std::{
	io::{self, ErrorKind, Read, Write},
	string::FromUtf8Error,
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
	#[error("IO Error: {0}")]
	IO(#[from] io::Error),
	#[error("Utf8: {0}")]
	FromUtf8(#[from] FromUtf8Error),
}

macro_rules! define_read {
	($($name:ident -> $ty:ty),* $(,)?) => {
		$(fn $name(&mut self) -> Result<$ty, Error> {
			Ok(<$ty>::from_be_bytes(self.read_n_bytes()?))
		})*
	};
}

macro_rules! define_write {
	($($name:ident($ty:ty)),* $(,)?) => {
		$(fn $name(&mut self, value: $ty) -> Result<(), Error> {
			Ok(self.write_all(&value.to_be_bytes())?)
		})*
	};
}

pub trait BytesReadExt: Read {
	define_read! {
		read_i8 -> i8,
		read_u8 -> u8,
		read_i16 -> i16,
		read_u16 -> u16,
		read_i32 -> i32,
		read_u32 -> u32,
		read_i64 -> i64,
		read_u64 -> u64,
		read_i128 -> i128,
		read_u128 -> u128,
		read_f32 -> f32,
		read_f64 -> f64,
	}

	fn read_to_vec(&mut self) -> Result<Vec<u8>, Error> {
		let mut buf = Vec::new();
		self.read_to_end(&mut buf)?;
		Ok(buf)
	}

	fn read_n_bytes<const N: usize>(&mut self) -> Result<[u8; N], Error> {
		let mut bytes = [0u8; N];
		self.read_exact(&mut bytes)?;
		Ok(bytes)
	}

	/// Memory is only taken for bytes that arrive, so `amount` may come from somebody you don't trust. It doesn't limit how
	/// many may arrive.
	fn read_n_bytes_vec(&mut self, amount: usize) -> Result<Vec<u8>, Error> {
		let mut bytes = Vec::new();
		let read = Read::take(self, amount as u64).read_to_end(&mut bytes)?;
		if read < amount {
			return Err(io::Error::from(ErrorKind::UnexpectedEof).into());
		}
		Ok(bytes)
	}

	/// Reads what [`BytesWriteExt::write_string`] wrote. For its length the same goes as in
	/// [`read_n_bytes_vec`](Self::read_n_bytes_vec).
	fn read_string(&mut self) -> Result<String, Error> {
		let len = usize::try_from(self.read_u64()?).map_err(|err| io::Error::new(ErrorKind::InvalidData, err))?;
		Ok(String::from_utf8(self.read_n_bytes_vec(len)?)?)
	}
}

pub trait BytesWriteExt: Write {
	define_write! {
		write_i8(i8),
		write_u8(u8),
		write_i16(i16),
		write_u16(u16),
		write_i32(i32),
		write_u32(u32),
		write_i64(i64),
		write_u64(u64),
		write_i128(i128),
		write_u128(u128),
		write_f32(f32),
		write_f64(f64),
	}

	/// Writes the length in bytes as a `u64`, then the string.
	fn write_string<S: AsRef<str>>(&mut self, value: S) -> Result<(), Error> {
		let value = value.as_ref();
		self.write_u64(value.len() as u64)?;
		self.write_all(value.as_bytes())?;
		Ok(())
	}
}

impl<R: Read> BytesReadExt for R {}
impl<W: Write> BytesWriteExt for W {}

#[cfg(test)]
mod tests {
	use super::*;

	fn is_eof<T>(result: Result<T, Error>) -> bool {
		matches!(result, Err(Error::IO(err)) if err.kind() == ErrorKind::UnexpectedEof)
	}

	#[test]
	fn string() {
		const CONTENTS: &str = "Hello World. Trans Rights 🏳️‍⚧️ 🏳️‍⚧️ 🏳️‍⚧️ 🦀 🦀 🦀";
		let mut buffer = Vec::new();
		buffer.write_string(CONTENTS).expect("Error when writing");
		let mut reader = buffer.as_slice();
		assert_eq!(CONTENTS, reader.read_string().expect("Error when reading"));
		assert!(reader.is_empty());
	}

	#[test]
	fn a_length_that_lies_is_an_error() {
		for len in [2, u64::from(u32::MAX), i64::MAX as u64, u64::MAX] {
			let bytes = [len.to_be_bytes().as_slice(), b"a"].concat();
			assert!(is_eof(bytes.as_slice().read_string()), "{len}");
		}
		assert!(is_eof([1u8, 2].as_slice().read_n_bytes_vec(3)));
		assert!(is_eof([1u8].as_slice().read_u16()));
	}

	#[test]
	fn reads_only_what_was_asked_for() {
		let mut reader = [1u8, 2, 3, 4].as_slice();
		assert_eq!(reader.read_n_bytes_vec(2).unwrap(), [1, 2]);
		assert_eq!(reader.read_n_bytes_vec(0).unwrap(), []);
		assert_eq!(reader.read_to_vec().unwrap(), [3, 4]);
	}

	#[test]
	fn works_behind_dyn() {
		let mut source = [0u8, 7].as_slice();
		let mut reader: &mut dyn Read = &mut source;
		assert_eq!(reader.read_u16().unwrap(), 7);
	}

	macro_rules! define_test {
		($($ty:ident $write:ident $read:ident),* $(,)?) => {
			$(#[test]
			fn $ty() {
				for v in [$ty::MAX, $ty::MIN, 69 as $ty] {
					let mut buffer = Vec::new();
					buffer.$write(v).expect("Error when writing");
					assert_eq!(buffer, v.to_be_bytes());
					assert_eq!(v, buffer.as_slice().$read().expect("Error when reading"));
				}
			})*
		};
	}

	define_test! {
		i8 write_i8 read_i8,
		u8 write_u8 read_u8,
		i16 write_i16 read_i16,
		u16 write_u16 read_u16,
		i32 write_i32 read_i32,
		u32 write_u32 read_u32,
		i64 write_i64 read_i64,
		u64 write_u64 read_u64,
		i128 write_i128 read_i128,
		u128 write_u128 read_u128,
		f32 write_f32 read_f32,
		f64 write_f64 read_f64,
	}
}
