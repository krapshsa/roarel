#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiffOp {
	Equal(String),
	Delete(String),
	Insert(String),
}

/// Computes word-level LCS diff between original learner utterance and grammar-corrected sentence.
pub fn diff_words(original: &str, corrected: &str) -> Vec<DiffOp> {
	let a: Vec<&str> = original.split_whitespace().collect();
	let b: Vec<&str> = corrected.split_whitespace().collect();
	let n = a.len();
	let m = b.len();

	let cols = m + 1;
	let mut dp = vec![0u32; (n + 1) * cols];
	for i in (0..n).rev() {
		for j in (0..m).rev() {
			if a[i].eq_ignore_ascii_case(b[j]) {
				dp[i * cols + j] = dp[(i + 1) * cols + (j + 1)] + 1;
			} else {
				dp[i * cols + j] = dp[(i + 1) * cols + j].max(dp[i * cols + (j + 1)]);
			}
		}
	}

	let mut ops = Vec::with_capacity(n + m);
	let mut i = 0usize;
	let mut j = 0usize;
	while i < n && j < m {
		if a[i].eq_ignore_ascii_case(b[j]) {
			ops.push(DiffOp::Equal(b[j].to_string()));
			i += 1;
			j += 1;
		} else if dp[(i + 1) * cols + j] >= dp[i * cols + (j + 1)] {
			ops.push(DiffOp::Delete(a[i].to_string()));
			i += 1;
		} else {
			ops.push(DiffOp::Insert(b[j].to_string()));
			j += 1;
		}
	}
	while i < n {
		ops.push(DiffOp::Delete(a[i].to_string()));
		i += 1;
	}
	while j < m {
		ops.push(DiffOp::Insert(b[j].to_string()));
		j += 1;
	}
	ops
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn highlights_deleted_and_inserted_grammar_words() {
		let ops = diff_words("I very like this movie", "I really enjoy this movie");
		assert_eq!(
			ops,
			vec![
				DiffOp::Equal("I".into()),
				DiffOp::Delete("very".into()),
				DiffOp::Delete("like".into()),
				DiffOp::Insert("really".into()),
				DiffOp::Insert("enjoy".into()),
				DiffOp::Equal("this".into()),
				DiffOp::Equal("movie".into()),
			]
		);
	}

	#[test]
	fn handles_identical_and_empty_inputs() {
		assert_eq!(
			diff_words("Hello world", "hello world"),
			vec![DiffOp::Equal("hello".into()), DiffOp::Equal("world".into())]
		);
		assert_eq!(diff_words("", "Hi"), vec![DiffOp::Insert("Hi".into())]);
	}
}
