use roarel_domain::config::TargetAccent;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct EnglishLexicon {
	entries: HashMap<String, Vec<String>>,
	uk_entries: HashMap<String, Vec<String>>,
}

impl EnglishLexicon {
	pub fn load_cmudict(path: &Path) -> Result<Self, std::io::Error> {
		let content = std::fs::read_to_string(path)?;
		Ok(Self::parse_cmudict(&content))
	}

	pub fn parse_cmudict(content: &str) -> Self {
		let mut entries = HashMap::with_capacity(130_000);
		for line in content.lines() {
			let trimmed = line.trim();
			if trimmed.is_empty() || trimmed.starts_with(";;;") {
				continue;
			}
			let clean = trimmed.split('#').next().unwrap_or(trimmed).trim();
			let mut parts = clean.split_whitespace();
			let Some(raw_word) = parts.next() else {
				continue;
			};
			if raw_word.contains('(') {
				continue;
			}
			let phones: Vec<String> = parts.map(|p| p.to_string()).collect();
			if !phones.is_empty() {
				entries.insert(raw_word.to_ascii_lowercase(), phones);
			}
		}
		Self {
			entries,
			uk_entries: HashMap::new(),
		}
	}

	pub fn load_britfone(&mut self, path: &Path) -> Result<usize, std::io::Error> {
		let content = std::fs::read_to_string(path)?;
		let before = self.uk_entries.len();
		self.parse_britfone_into(&content);
		Ok(self.uk_entries.len().saturating_sub(before))
	}

	pub fn parse_britfone_into(&mut self, content: &str) {
		self.uk_entries.reserve(16_500);
		for line in content.lines() {
			let line = line.trim().trim_start_matches('\u{feff}');
			if line.is_empty() {
				continue;
			}
			let Some((raw_word, raw_ipa)) = line.split_once(',') else {
				continue;
			};
			let word_cleaned = strip_html_tags(raw_word.trim());
			let word_trimmed = word_cleaned.trim();
			if word_trimmed.is_empty() || word_trimmed.contains('_') {
				continue;
			}
			let (base_word, is_variant) = match word_trimmed.split_once('(') {
				Some((head, _)) => (head.trim(), true),
				None => (word_trimmed, false),
			};
			let key = base_word.to_ascii_lowercase();
			if key.is_empty() || (is_variant && self.uk_entries.contains_key(&key)) {
				continue;
			}
			let ipa_cleaned = strip_html_tags(raw_ipa.trim());
			let phones = convert_britfone_ipa_to_arpabet(&ipa_cleaned);
			if !phones.is_empty() {
				self.uk_entries.insert(key, phones);
			}
		}
	}

	pub fn lookup_arpabet(&self, word: &str) -> Vec<String> {
		self.lookup_arpabet_for_accent(word, TargetAccent::GeneralAmerican)
	}

	pub fn lookup_arpabet_for_accent(&self, word: &str, accent: TargetAccent) -> Vec<String> {
		if word.contains('-') {
			let mut combined = Vec::new();
			for part in word.split('-').filter(|p| !p.is_empty()) {
				combined.extend(self.lookup_arpabet_for_accent(part, accent));
			}
			if !combined.is_empty() {
				return combined;
			}
		}
		let cleaned: String = word
			.chars()
			.filter(|c| c.is_ascii_alphabetic() || *c == '\'')
			.collect::<String>()
			.to_ascii_lowercase();
		if cleaned.is_empty() {
			return Vec::new();
		}
		if accent == TargetAccent::BritishRp {
			if let Some(phones) = self.uk_entries.get(&cleaned) {
				return phones.clone();
			}
			if let Some(stem) = cleaned.strip_suffix("'s")
				&& let Some(phones) = self.uk_entries.get(stem).cloned()
			{
				return append_possessive_s(phones);
			}
		}
		if let Some(phones) = self.entries.get(&cleaned) {
			return phones.clone();
		}
		if let Some(phones) = conversational_contraction_arpabet(&cleaned) {
			return phones.iter().map(|s| (*s).to_string()).collect();
		}
		if let Some(stem) = cleaned.strip_suffix("'s")
			&& let Some(phones) = self.entries.get(stem).cloned()
		{
			return append_possessive_s(phones);
		}
		fallback_english_arpabet(&cleaned)
	}

	pub fn len(&self) -> usize {
		self.entries.len()
	}

	pub fn uk_len(&self) -> usize {
		self.uk_entries.len()
	}

	pub fn is_empty(&self) -> bool {
		self.entries.is_empty() && self.uk_entries.is_empty()
	}
}

fn append_possessive_s(mut phones: Vec<String>) -> Vec<String> {
	let voiceless = phones
		.last()
		.map(|p| matches!(p.as_str(), "P" | "T" | "K" | "F" | "TH"))
		.unwrap_or(false);
	phones.push(if voiceless { "S".into() } else { "Z".into() });
	phones
}

fn strip_html_tags(input: &str) -> std::borrow::Cow<'_, str> {
	if !input.contains('<') {
		return std::borrow::Cow::Borrowed(input);
	}
	let mut out = String::with_capacity(input.len());
	let mut in_tag = false;
	for ch in input.chars() {
		match ch {
			'<' => in_tag = true,
			'>' => in_tag = false,
			_ if !in_tag => out.push(ch),
			_ => {}
		}
	}
	std::borrow::Cow::Owned(out)
}

fn convert_britfone_ipa_to_arpabet(ipa: &str) -> Vec<String> {
	let mut out = Vec::new();
	let mut pending_stress: Option<char> = None;

	for raw_tok in ipa.split_whitespace() {
		let mut tok = raw_tok.trim_matches('.');
		let mut tok_stress: Option<char> = None;
		loop {
			if let Some(rest) = tok.strip_prefix('ˈ') {
				tok_stress = Some('1');
				tok = rest;
			} else if let Some(rest) = tok.strip_prefix('ˌ') {
				tok_stress = Some('2');
				tok = rest;
			} else {
				break;
			}
		}
		if tok.is_empty() {
			if tok_stress.is_some() {
				pending_stress = tok_stress;
			}
			continue;
		}
		let clean_tok = if tok.contains('\u{0361}') || tok.contains('\u{035c}') {
			std::borrow::Cow::Owned(tok.replace(['\u{0361}', '\u{035c}'], ""))
		} else {
			std::borrow::Cow::Borrowed(tok)
		};

		let consonant = match clean_tok.as_ref() {
			"p" => Some("P"),
			"b" => Some("B"),
			"t" => Some("T"),
			"d" => Some("D"),
			"k" | "x" => Some("K"),
			"ɡ" | "g" => Some("G"),
			"tʃ" | "ʧ" => Some("CH"),
			"dʒ" | "ʤ" => Some("JH"),
			"f" => Some("F"),
			"v" => Some("V"),
			"θ" => Some("TH"),
			"ð" => Some("DH"),
			"s" => Some("S"),
			"z" => Some("Z"),
			"ʃ" => Some("SH"),
			"ʒ" => Some("ZH"),
			"h" => Some("HH"),
			"m" => Some("M"),
			"n" => Some("N"),
			"ŋ" => Some("NG"),
			"l" | "ɫ" => Some("L"),
			"ɹ" | "r" => Some("R"),
			"j" => Some("Y"),
			"w" => Some("W"),
			_ => None,
		};
		if let Some(c) = consonant {
			if tok_stress.is_some() {
				pending_stress = tok_stress;
			}
			out.push(c.to_string());
			continue;
		}

		let stress = tok_stress.or_else(|| pending_stress.take()).unwrap_or('0');
		let stressed_or_1 = if stress == '0' { '1' } else { stress };
		match clean_tok.as_ref() {
			"iː" => out.push(format!("IY{stress}")),
			"ɪ" | "i" => out.push(format!("IH{stress}")),
			"e" | "ɛ" => out.push(format!("EH{stress}")),
			"æ" | "a" => out.push(format!("AE{stress}")),
			"ɑː" | "ɑ" | "ɒ" => out.push(format!("AA{stress}")),
			"ɔː" | "ɔ" | "oː" | "o" => out.push(format!("AO{stress}")),
			"ʊ" => out.push(format!("UH{stress}")),
			"uː" | "u" => out.push(format!("UW{stress}")),
			"ʌ" => out.push(format!("AH{stressed_or_1}")),
			"ɜː" | "ɜ" => out.push(format!("ER{stressed_or_1}")),
			"ə" => out.push("AH0".to_string()),
			"eɪ" => out.push(format!("EY{stress}")),
			"aɪ" => out.push(format!("AY{stress}")),
			"ɔɪ" => out.push(format!("OY{stress}")),
			"əʊ" | "oʊ" => out.push(format!("OW{stress}")),
			"aʊ" => out.push(format!("AW{stress}")),
			"ɪə" => {
				out.push(format!("IH{stress}"));
				out.push("AH0".to_string());
			}
			"eə" | "ɛə" | "ɛː" => {
				out.push(format!("EH{stress}"));
				out.push("AH0".to_string());
			}
			"ʊə" => {
				out.push(format!("UH{stress}"));
				out.push("AH0".to_string());
			}
			"aɪə" => {
				out.push(format!("AY{stress}"));
				out.push("AH0".to_string());
			}
			"aʊə" => {
				out.push(format!("AW{stress}"));
				out.push("AH0".to_string());
			}
			"l̩" => {
				out.push("AH0".to_string());
				out.push("L".to_string());
			}
			"n̩" => {
				out.push("AH0".to_string());
				out.push("N".to_string());
			}
			"m̩" => {
				out.push("AH0".to_string());
				out.push("M".to_string());
			}
			_ => {}
		}
	}

	out
}

fn conversational_contraction_arpabet(lower: &str) -> Option<&'static [&'static str]> {
	Some(match lower {
		"gonna" => &["G", "AA1", "N", "AH0"],
		"wanna" => &["W", "AA1", "N", "AH0"],
		"gotta" => &["G", "AA1", "T", "AH0"],
		"kinda" => &["K", "AY1", "N", "D", "AH0"],
		"sorta" => &["S", "AO1", "R", "T", "AH0"],
		"lemme" => &["L", "EH1", "M", "IY0"],
		"should've" => &["SH", "UH1", "D", "AH0", "V"],
		"would've" => &["W", "UH1", "D", "AH0", "V"],
		"could've" => &["K", "UH1", "D", "AH0", "V"],
		"might've" => &["M", "AY1", "T", "AH0", "V"],
		"must've" => &["M", "AH1", "S", "T", "AH0", "V"],
		"that'll" => &["DH", "AE1", "T", "AH0", "L"],
		"it'll" => &["IH1", "T", "AH0", "L"],
		"there'll" => &["DH", "EH1", "R", "AH0", "L"],
		_ => return None,
	})
}

/// Maps ARPAbet phone symbols to standard IPA for display/coaching reports.
pub fn arpabet_phone_to_ipa(phone: &str, accent: TargetAccent) -> &'static str {
	let base = phone.trim_end_matches(|c: char| c.is_ascii_digit());
	match (base, accent) {
		("AA", TargetAccent::BritishRp) => "ɑː",
		("AA", _) => "ɑ",
		("AE", _) => "æ",
		("AH", _) if phone.ends_with('0') => "ə",
		("AH", _) => "ʌ",
		("AO", TargetAccent::BritishRp) => "ɔː",
		("AO", _) => "ɔ",
		("AW", _) => "aʊ",
		("AY", _) => "aɪ",
		("B", _) => "b",
		("CH", _) => "ʧ",
		("D", _) => "d",
		("DH", _) => "ð",
		("EH", _) => "ɛ",
		("ER", TargetAccent::BritishRp) if phone.ends_with('0') => "ə",
		("ER", TargetAccent::BritishRp) => "ɜː",
		("ER", _) if phone.ends_with('0') => "ɚ",
		("ER", _) => "ɜɹ",
		("EY", _) => "eɪ",
		("F", _) => "f",
		("G", _) => "ɡ",
		("HH", _) => "h",
		("IH", _) => "ɪ",
		("IY", _) => "i",
		("JH", _) => "ʤ",
		("K", _) => "k",
		("L", _) => "l",
		("M", _) => "m",
		("N", _) => "n",
		("NG", _) => "ŋ",
		("OW", TargetAccent::BritishRp) => "əʊ",
		("OW", _) => "oʊ",
		("OY", _) => "ɔɪ",
		("P", _) => "p",
		("R", _) => "ɹ",
		("S", _) => "s",
		("SH", _) => "ʃ",
		("T", _) => "t",
		("TH", _) => "θ",
		("UH", _) => "ʊ",
		("UW", _) => "u",
		("V", _) => "v",
		("W", _) => "w",
		("Y", _) => "j",
		("Z", _) => "z",
		("ZH", _) => "ʒ",
		_ => "",
	}
}

/// Finds a safe sentence-ending byte index in streaming or complete English text,
/// skipping abbreviations (`Mr.`, `Dr.`, `U.S.`, `e.g.`, `i.e.`, `vs.`) and decimals (`1.5`).
pub fn find_safe_sentence_boundary(buf: &str) -> Option<usize> {
	let bytes = buf.as_bytes();
	for (idx, ch) in buf.char_indices() {
		if ch == '\n' {
			if idx >= 4 {
				return Some(idx);
			}
			continue;
		}
		if !matches!(ch, '.' | '!' | '?') {
			continue;
		}
		if idx < 6 {
			continue;
		}
		if ch == '.' {
			let prev_digit = idx > 0 && bytes[idx - 1].is_ascii_digit();
			let next_digit = idx + 1 < bytes.len() && bytes[idx + 1].is_ascii_digit();
			if prev_digit && next_digit {
				continue;
			}
			if idx + 1 < bytes.len()
				&& !matches!(bytes[idx + 1], b' ' | b'\n' | b'\r' | b'"' | b'\'' | b')')
			{
				continue;
			}
			let prefix = &buf[..idx];
			let last_word = prefix
				.split_whitespace()
				.next_back()
				.unwrap_or("")
				.trim_start_matches(|c: char| !c.is_ascii_alphabetic())
				.to_ascii_lowercase();
			if matches!(
				last_word.as_str(),
				"mr" | "mrs" | "ms" | "dr" | "prof" | "sr" | "jr" | "st" | "vs" | "etc" | "u.s" | "u.k" | "e.g" | "i.e"
			) {
				continue;
			}
		}
		return Some(idx);
	}
	None
}

pub fn find_first_clause_boundary(buf: &str) -> Option<usize> {
	let sentence_cut = find_safe_sentence_boundary(buf);
	let bytes = buf.as_bytes();
	let mut clause_cut = None;
	for (idx, ch) in buf.char_indices() {
		if !matches!(ch, ',' | ';' | '—') {
			continue;
		}
		if idx < 26 {
			continue;
		}
		let after_idx = idx + ch.len_utf8();
		if after_idx >= bytes.len() || !matches!(bytes[after_idx], b' ' | b'\n' | b'\r') {
			continue;
		}
		if ch == ',' && idx > 0 && bytes[idx - 1].is_ascii_digit() {
			continue;
		}
		let word_count = buf[..idx].split_whitespace().count();
		if word_count >= 5 {
			clause_cut = Some(idx + ch.len_utf8() - 1);
			break;
		}
	}
	match (sentence_cut, clause_cut) {
		(Some(s), Some(c)) => Some(s.min(c)),
		(Some(s), None) => Some(s),
		(None, Some(c)) => Some(c),
		(None, None) => None,
	}
}

pub fn split_sentences_smart(text: &str) -> Vec<String> {
	let mut sentences = Vec::new();
	let mut rem = text.trim();
	while !rem.is_empty() {
		if let Some(cut) = find_safe_sentence_boundary(rem) {
			let head = rem[..=cut].trim();
			if !head.is_empty() {
				sentences.push(head.to_string());
			}
			rem = rem[cut + 1..].trim();
		} else {
			sentences.push(rem.to_string());
			break;
		}
	}
	sentences
}

fn fallback_english_arpabet(word: &str) -> Vec<String> {
	let bytes = word.as_bytes();
	let mut out: Vec<String> = Vec::new();
	let mut i = 0;
	while i < bytes.len() {
		let pair = if i + 1 < bytes.len() {
			&word[i..i + 2]
		} else {
			""
		};
		match pair {
			"th" => {
				out.push("TH".into());
				i += 2;
				continue;
			}
			"sh" => {
				out.push("SH".into());
				i += 2;
				continue;
			}
			"ch" => {
				out.push("CH".into());
				i += 2;
				continue;
			}
			"ng" => {
				out.push("NG".into());
				i += 2;
				continue;
			}
			"ee" | "ea" => {
				out.push("IY1".into());
				i += 2;
				continue;
			}
			"oo" => {
				out.push("UW1".into());
				i += 2;
				continue;
			}
			_ => {}
		}
		let phone = match bytes[i] as char {
			'a' => "AE0",
			'b' => "B",
			'c' | 'k' | 'q' => "K",
			'd' => "D",
			'e' => "EH0",
			'f' => "F",
			'g' => "G",
			'h' => "HH",
			'i' => "IH0",
			'j' => "JH",
			'l' => "L",
			'm' => "M",
			'n' => "N",
			'o' => "AA0",
			'p' => "P",
			'r' => "R",
			's' => "S",
			't' => "T",
			'u' => "AH0",
			'v' => "V",
			'w' => "W",
			'x' => "K",
			'y' => "Y",
			'z' => "Z",
			_ => {
				i += 1;
				continue;
			}
		};
		out.push(phone.into());
		i += 1;
	}
	if let Some(first_v) = out.iter_mut().find(|p| p.ends_with('0')) {
		let len = first_v.len();
		first_v.replace_range(len - 1..len, "1");
	}
	out
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_cmudict_contractions_possessives_and_maps_arpabet_to_ipa() {
		let dict = EnglishLexicon::parse_cmudict(
			";;; comment\nthink TH IH1 NG K\nhello HH AH0 L OW1\nbetter B EH1 T ER0\ncat K AE1 T\nremote R IH0 M OW1 T\nfirst F ER1 S T\n",
		);
		assert_eq!(dict.len(), 6);
		assert!(!dict.is_empty());
		assert_eq!(dict.lookup_arpabet("Think!"), vec!["TH", "IH1", "NG", "K"]);
		assert_eq!(dict.lookup_arpabet("cat's"), vec!["K", "AE1", "T", "S"]);
		assert_eq!(dict.lookup_arpabet("gonna"), vec!["G", "AA1", "N", "AH0"]);
		assert_eq!(
			dict.lookup_arpabet("remote-first"),
			vec!["R", "IH0", "M", "OW1", "T", "F", "ER1", "S", "T"]
		);

		assert_eq!(
			arpabet_phone_to_ipa("OW1", TargetAccent::GeneralAmerican),
			"oʊ"
		);
		assert_eq!(arpabet_phone_to_ipa("OW1", TargetAccent::BritishRp), "əʊ");
		assert_eq!(
			arpabet_phone_to_ipa("ER0", TargetAccent::GeneralAmerican),
			"ɚ"
		);
		assert_eq!(arpabet_phone_to_ipa("ER0", TargetAccent::BritishRp), "ə");
		assert_eq!(
			arpabet_phone_to_ipa("TH", TargetAccent::GeneralAmerican),
			"θ"
		);
	}

	#[test]
	fn split_sentences_smart_preserves_abbreviations_and_decimals() {
		let parts = split_sentences_smart("Dr. Smith lives in the U.S. with 1.5 cats. How are you?");
		assert_eq!(parts.len(), 2, "got: {parts:?}");
		assert_eq!(parts[0], "Dr. Smith lives in the U.S. with 1.5 cats.");
		assert_eq!(parts[1], "How are you?");
	}

	#[test]
	fn first_clause_boundary_splits_long_opening_clause_only_at_safe_break() {
		let short = "Oh nice, I love that too.";
		let cut_short = find_first_clause_boundary(short).expect("should find sentence end");
		assert_eq!(&short[..=cut_short], short);

		let long = "Honestly skipping the morning commute saves so much energy, and I get way more done.";
		let cut_long = find_first_clause_boundary(long).expect("should split on first long clause comma");
		assert_eq!(
			&long[..=cut_long],
			"Honestly skipping the morning commute saves so much energy,"
		);

		let numeric = "We saved over 1,200 dollars on transit last year alone.";
		let cut_num = find_first_clause_boundary(numeric).expect("must ignore digit comma");
		assert_eq!(&numeric[..=cut_num], numeric);

		let em_dash = "Honestly skipping the morning commute saves energy— and I get way more done.";
		let cut_dash = find_first_clause_boundary(em_dash).expect("must handle multi-byte em-dash safely");
		assert_eq!(
			&em_dash[..=cut_dash],
			"Honestly skipping the morning commute saves energy—"
		);
	}

	#[test]
	fn parses_britfone_rp_and_routes_accent_with_cmudict_fallback() {
		let mut dict = EnglishLexicon::parse_cmudict(
			"bath B AE1 TH\ncar K AA1 R\nwater W AO1 T ER0\nschedule S K EH1 JH UW0 L\nadvertisement AE2 D V ER0 T AY1 Z M AH0 N T\nnear N IH1 R\nonlyus OW1 N L IY0 AH1 S\n",
		);
		dict.parse_britfone_into(
			"\u{feff}BATH,b ˈɑː θ\n\
			CAR,k ˈɑː\n\
			WATER,w ˈɔː t ə\n\
			RAINBOW,ɹ ˈeɪ n b ˌəʊ\n\
			SCHEDULE,ʃ ˈe dʒ uː l\n\
			ADVERTISEMENT,ə d v ˈɜː t ɪ s m ə n t\n\
			RALEIGH(1),ɹ ˈɑː l i\n\
			RALEIGH(2),ɹ ˈɔː l i\n\
			NEAR,n ˈɪə\n\
			A_LOT,ə l ˈɒ t\n\
			<i>CUP</i>,k ˈʌ p\n",
		);

		assert_eq!(dict.uk_len(), 9);
		assert_eq!(
			dict.lookup_arpabet_for_accent("bath", TargetAccent::BritishRp),
			vec!["B", "AA1", "TH"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("bath", TargetAccent::GeneralAmerican),
			vec!["B", "AE1", "TH"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("car", TargetAccent::BritishRp),
			vec!["K", "AA1"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("car", TargetAccent::GeneralAmerican),
			vec!["K", "AA1", "R"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("water", TargetAccent::BritishRp),
			vec!["W", "AO1", "T", "AH0"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("rainbow", TargetAccent::BritishRp),
			vec!["R", "EY1", "N", "B", "OW2"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("schedule", TargetAccent::BritishRp),
			vec!["SH", "EH1", "JH", "UW0", "L"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("advertisement", TargetAccent::BritishRp),
			vec!["AH0", "D", "V", "ER1", "T", "IH0", "S", "M", "AH0", "N", "T"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("raleigh", TargetAccent::BritishRp),
			vec!["R", "AA1", "L", "IH0"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("near", TargetAccent::BritishRp),
			vec!["N", "IH1", "AH0"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("cup", TargetAccent::BritishRp),
			vec!["K", "AH1", "P"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("car's", TargetAccent::BritishRp),
			vec!["K", "AA1", "Z"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("bath-water", TargetAccent::BritishRp),
			vec!["B", "AA1", "TH", "W", "AO1", "T", "AH0"]
		);
		assert_eq!(
			dict.lookup_arpabet_for_accent("onlyus", TargetAccent::BritishRp),
			vec!["OW1", "N", "L", "IY0", "AH1", "S"]
		);
		assert_eq!(dict.lookup_arpabet("car"), vec!["K", "AA1", "R"]);
	}
}
