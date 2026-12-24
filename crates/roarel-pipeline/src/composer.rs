#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextInputState {
	text: String,
	cursor_byte: usize,
}

impl TextInputState {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn text(&self) -> &str {
		&self.text
	}

	pub fn is_empty(&self) -> bool {
		self.text.is_empty()
	}

	pub fn cursor_byte(&self) -> usize {
		self.cursor_byte
	}

	pub fn before_cursor(&self) -> &str {
		&self.text[..self.cursor_byte]
	}

	pub fn after_cursor(&self) -> &str {
		&self.text[self.cursor_byte..]
	}

	pub fn insert_str(&mut self, s: &str) {
		if s.is_empty() {
			return;
		}
		let cleaned = s.replace("\r\n", "\n").replace('\r', "\n");
		self.text.insert_str(self.cursor_byte, &cleaned);
		self.cursor_byte += cleaned.len();
	}

	pub fn backspace(&mut self) -> bool {
		if self.cursor_byte == 0 {
			return false;
		}
		let prev = self.prev_char_boundary(self.cursor_byte);
		self.text.drain(prev..self.cursor_byte);
		self.cursor_byte = prev;
		true
	}

	pub fn delete_forward(&mut self) -> bool {
		if self.cursor_byte >= self.text.len() {
			return false;
		}
		let next = self.next_char_boundary(self.cursor_byte);
		self.text.drain(self.cursor_byte..next);
		true
	}

	pub fn move_left(&mut self) {
		if self.cursor_byte > 0 {
			self.cursor_byte = self.prev_char_boundary(self.cursor_byte);
		}
	}

	pub fn move_right(&mut self) {
		if self.cursor_byte < self.text.len() {
			self.cursor_byte = self.next_char_boundary(self.cursor_byte);
		}
	}

	pub fn move_home(&mut self) {
		self.cursor_byte = 0;
	}

	pub fn move_end(&mut self) {
		self.cursor_byte = self.text.len();
	}

	pub fn take_trimmed(&mut self) -> Option<String> {
		let trimmed = self.text.trim().to_string();
		if trimmed.is_empty() {
			return None;
		}
		self.text.clear();
		self.cursor_byte = 0;
		Some(trimmed)
	}

	pub fn clear(&mut self) {
		self.text.clear();
		self.cursor_byte = 0;
	}

	fn prev_char_boundary(&self, idx: usize) -> usize {
		self.text[..idx]
			.char_indices()
			.next_back()
			.map(|(i, _)| i)
			.unwrap_or(0)
	}

	fn next_char_boundary(&self, idx: usize) -> usize {
		self.text[idx..]
			.chars()
			.next()
			.map(|c| idx + c.len_utf8())
			.unwrap_or(self.text.len())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn inserts_moves_and_deletes_utf8_characters_safely() {
		let mut input = TextInputState::new();
		input.insert_str("Hello");
		input.insert_str(" 世界");
		assert_eq!(input.text(), "Hello 世界");
		assert_eq!(input.before_cursor(), "Hello 世界");
		assert_eq!(input.after_cursor(), "");

		input.move_left();
		assert_eq!(input.before_cursor(), "Hello 世");
		assert_eq!(input.after_cursor(), "界");

		input.insert_str("!");
		assert_eq!(input.text(), "Hello 世!界");

		assert!(input.backspace());
		assert_eq!(input.text(), "Hello 世界");

		assert!(input.delete_forward());
		assert_eq!(input.text(), "Hello 世");

		input.move_home();
		assert_eq!(input.cursor_byte(), 0);
		input.insert_str("> ");
		assert_eq!(input.text(), "> Hello 世");

		input.move_end();
		assert_eq!(input.cursor_byte(), input.text().len());
	}

	#[test]
	fn take_trimmed_rejects_whitespace_and_resets_cursor() {
		let mut input = TextInputState::new();
		input.insert_str("   \n ");
		assert_eq!(input.take_trimmed(), None);
		assert!(!input.is_empty());

		input.clear();
		input.insert_str("  I quit my job yesterday.  ");
		assert_eq!(
			input.take_trimmed().as_deref(),
			Some("I quit my job yesterday.")
		);
		assert!(input.is_empty());
		assert_eq!(input.cursor_byte(), 0);
	}
}
