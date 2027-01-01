//! Bounded NBT cursor for small Minecraft files, so no NBT dependency is needed.
pub(crate) const BYTE: u8 = 1;
pub(crate) const INT: u8 = 3;
pub(crate) const LONG: u8 = 4;
pub(crate) const STRING: u8 = 8;
pub(crate) const LIST: u8 = 9;
pub(crate) const COMPOUND: u8 = 10;
const MAX_DEPTH: usize = 64;

/// Cursor over uncompressed big-endian NBT. Every read is bounds-checked.
pub(crate) struct Nbt<'a>(pub &'a [u8]);
impl<'a> Nbt<'a> {
	pub(crate) fn bytes(&mut self, count: usize) -> Option<&'a [u8]> {
		let (head, tail) = self.0.split_at_checked(count)?;
		self.0 = tail;
		Some(head)
	}
	pub(crate) fn byte(&mut self) -> Option<u8> {
		Some(self.bytes(1)?[0])
	}
	pub(crate) fn int(&mut self) -> Option<i32> {
		Some(i32::from_be_bytes(self.bytes(4)?.try_into().ok()?))
	}
	pub(crate) fn length(&mut self) -> Option<usize> {
		usize::try_from(self.int()?).ok()
	}
	pub(crate) fn string(&mut self) -> Option<String> {
		let length = u16::from_be_bytes(self.bytes(2)?.try_into().ok()?);
		Some(String::from_utf8_lossy(self.bytes(length.into())?).into_owned())
	}
	pub(crate) fn skip(&mut self, tag: u8, depth: usize) -> Option<()> {
		if depth > MAX_DEPTH {
			return None;
		}
		let fixed = match tag {
			BYTE => 1,
			2 => 2,
			INT | 5 => 4,
			LONG | 6 => 8,
			7 => self.length()?,
			STRING => u16::from_be_bytes(self.bytes(2)?.try_into().ok()?).into(),
			LIST => {
				let item = self.byte()?;
				let count = self.length()?;
				if item == 0 {
					return Some(());
				}
				for _ in 0..count {
					self.skip(item, depth + 1)?;
				}
				return Some(());
			}
			COMPOUND => loop {
				let item = self.byte()?;
				if item == 0 {
					return Some(());
				}
				self.string()?;
				self.skip(item, depth + 1)?;
			},
			11 => self.length()?.checked_mul(4)?,
			12 => self.length()?.checked_mul(8)?,
			_ => return None,
		};
		self.bytes(fixed)?;
		Some(())
	}
}
