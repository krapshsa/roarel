use roarel_domain::config::TargetAccent;
use std::collections::HashMap;
use std::path::Path;

/// Offline English pronunciation lexicon backed by CMUdict with Misaki-compatible
/// Kokoro-82M v1.0 IPA mapping, natural weak forms, flap-T, and number normalization.
#[derive(Debug, Clone, Default)]
pub struct EnglishLexicon {
	entries: HashMap<String, Vec<String>>,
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
		Self { entries }
	}

	pub fn lookup_arpabet(&self, word: &str) -> Vec<String> {
		if word.contains('-') {
			let mut combined = Vec::new();
			for part in word.split('-').filter(|p| !p.is_empty()) {
				combined.extend(self.lookup_arpabet(part));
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
		if let Some(phones) = self.entries.get(&cleaned) {
			return phones.clone();
		}
		if let Some(phones) = conversational_contraction_arpabet(&cleaned) {
			return phones.iter().map(|s| (*s).to_string()).collect();
		}
		if let Some(stem) = cleaned.strip_suffix("'s")
			&& let Some(mut phones) = self.entries.get(stem).cloned()
		{
			let voiceless = phones
				.last()
				.map(|p| matches!(p.as_str(), "P" | "T" | "K" | "F" | "TH"))
				.unwrap_or(false);
			phones.push(if voiceless { "S".into() } else { "Z".into() });
			return phones;
		}
		fallback_english_arpabet(&cleaned)
	}

	fn starts_with_vowel_sound(&self, token: &str) -> bool {
		let core = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '\'');
		if core.is_empty() {
			return false;
		}
		let phones = self.lookup_arpabet(core);
		phones.first().map(|p| is_vowel_phone(p)).unwrap_or(false)
	}

	/// Converts natural English text (including numbers, percentages, currency, and weak forms)
	/// into Kokoro-82M v1.0 Misaki IPA with natural stress-timed English rhythm.
	pub fn text_to_kokoro_ipa(&self, text: &str, accent: TargetAccent) -> String {
		let normalized = normalize_text_for_tts(text);
		let raw_tokens: Vec<&str> = normalized.split_whitespace().collect();
		let mut out = String::new();

		for (idx, token) in raw_tokens.iter().enumerate() {
			let leading: String = token
				.chars()
				.take_while(|c| !c.is_ascii_alphanumeric())
				.collect();
			let trailing: String = token
				.chars()
				.rev()
				.take_while(|c| !c.is_ascii_alphanumeric())
				.collect::<String>()
				.chars()
				.rev()
				.collect();
			let core = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '\'');
			if !out.is_empty() {
				out.push(' ');
			}
			out.push_str(&leading);
			if !core.is_empty() {
				let lower = core.to_ascii_lowercase();
				let next_token = raw_tokens.get(idx + 1).copied();
				let next_starts_vowel = next_token
					.map(|nt| self.starts_with_vowel_sound(nt))
					.unwrap_or(false);
				let is_clause_final = next_token.is_none()
					|| trailing
						.chars()
						.any(|c| matches!(c, '.' | '!' | '?' | ',' | ';' | ':' | '—'));

				let block_weak_at_clause_end = is_clause_final
					&& matches!(
						lower.as_str(),
						"to" | "for"
							| "of" | "at"
							| "from" | "that"
							| "than" | "as"
							| "but" | "was"
							| "were" | "can"
							| "and" | "or"
					);

				if !block_weak_at_clause_end
					&& let Some(weak) = function_word_weak_ipa(&lower, accent, next_starts_vowel)
				{
					out.push_str(weak);
				} else if accent == TargetAccent::BritishRp
					&& let Some(uk_ipa) = british_rp_word_ipa(&lower)
				{
					out.push_str(uk_ipa);
				} else if core.contains('-') {
					let parts: Vec<String> = core
						.split('-')
						.filter(|p| !p.is_empty())
						.map(|part| {
							let p_lower = part.to_ascii_lowercase();
							if accent == TargetAccent::BritishRp
								&& let Some(uk_ipa) = british_rp_word_ipa(&p_lower)
							{
								uk_ipa.to_string()
							} else {
								let phones = self.lookup_arpabet(part);
								arpabet_to_misaki_ipa(&phones, accent, true)
							}
						})
						.collect();
					out.push_str(&parts.join(" "));
				} else {
					let phones = self.lookup_arpabet(core);
					let emit_stress = is_clause_final || !is_unstressed_helper(&lower);
					out.push_str(&arpabet_to_misaki_ipa(&phones, accent, emit_stress));
				}
			}
			out.push_str(&trailing);
		}
		out
	}

	pub fn len(&self) -> usize {
		self.entries.len()
	}

	pub fn is_empty(&self) -> bool {
		self.entries.is_empty()
	}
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

fn function_word_weak_ipa(
	lower: &str,
	accent: TargetAccent,
	next_starts_vowel: bool,
) -> Option<&'static str> {
	let us = accent == TargetAccent::GeneralAmerican;
	Some(match lower {
		"the" => {
			if next_starts_vowel {
				"ði"
			} else {
				"ðə"
			}
		}
		"a" => "ə",
		"an" => "ən",
		"to" => {
			if next_starts_vowel {
				"tu"
			} else {
				"tə"
			}
		}
		"for" => {
			if us {
				"fɚ"
			} else {
				"fə"
			}
		}
		"of" => "əv",
		"and" => "ən",
		"or" => {
			if us {
				"ɚ"
			} else {
				"ɔː"
			}
		}
		"at" => "ət",
		"from" => "fɹəm",
		"that" => "ðət",
		"than" => "ðən",
		"as" => "əz",
		"but" => "bət",
		"was" => "wəz",
		"were" => {
			if us {
				"wɚ"
			} else {
				"wə"
			}
		}
		"can" => "kən",
		"i" => "I",
		"you" => "ju",
		"your" => {
			if us {
				"jʊɹ"
			} else {
				"jɔː"
			}
		}
		"her" => {
			if us {
				"hɚ"
			} else {
				"hə"
			}
		}
		"his" => "hɪz",
		"our" => {
			if us {
				"Wɚ"
			} else {
				"Wə"
			}
		}
		"their" => {
			if us {
				"ðɛɹ"
			} else {
				"ðɛə"
			}
		}
		"in" => "ɪn",
		"on" => {
			if us {
				"ɑn"
			} else {
				"ɒn"
			}
		}
		"with" => "wɪð",
		"by" => "bI",
		"if" => "ɪf",
		"is" => "ɪz",
		"it" => "ɪt",
		"he" => "hi",
		"she" => "ʃi",
		"we" => "wi",
		"they" => "ðA",
		"my" => "mI",
		"me" => "mi",
		"us" => "əs",
		"them" => "ðəm",
		"him" => "hɪm",
		"into" => "ɪntə",
		"about" => "əbWt",
		_ => return None,
	})
}

const BRITISH_RP_WORD_OVERRIDES: &[(&str, &str)] = &[
	// TRAP-BATH words
	("can't", "kˈɑːnt"),
	("ask", "ˈɑːsk"),
	("asked", "ˈɑːskt"),
	("asking", "ˈɑːskɪŋ"),
	("bath", "bˈɑːθ"),
	("class", "klˈɑːs"),
	("glass", "ɡlˈɑːs"),
	("grass", "ɡɹˈɑːs"),
	("fast", "fˈɑːst"),
	("last", "lˈɑːst"),
	("past", "pˈɑːst"),
	("half", "hˈɑːf"),
	("path", "pˈɑːθ"),
	("after", "ˈɑːftə"),
	("answer", "ˈɑːnsə"),
	("chance", "ʧˈɑːns"),
	("dance", "dˈɑːns"),
	("example", "ɪɡzˈɑːmpəl"),
	("laugh", "lˈɑːf"),
	("plant", "plˈɑːnt"),
	("branch", "bɹˈɑːnʧ"),
	("castle", "kˈɑːsəl"),
	("staff", "stˈɑːf"),
	("draft", "dɹˈɑːft"),
	("master", "mˈɑːstə"),
	("afternoon", "ˌɑːftənˈuːn"),
	// LOT /ɒ/ words
	("hot", "hˈɒt"),
	("lot", "lˈɒt"),
	("not", "nˈɒt"),
	("got", "ɡˈɒt"),
	("stop", "stˈɒp"),
	("top", "tˈɒp"),
	("job", "ʤˈɒb"),
	("box", "bˈɒks"),
	("dog", "dˈɒɡ"),
	("coffee", "kˈɒfi"),
	("office", "ˈɒfɪs"),
	("possible", "pˈɒsəbəl"),
	("problem", "pɹˈɒbləm"),
	("common", "kˈɒmən"),
	("modern", "mˈɒdən"),
	("doctor", "dˈɒktə"),
	("model", "mˈɒdəl"),
	("project", "pɹˈɒʤɛkt"),
	("probably", "pɹˈɒbəbli"),
	("watch", "wˈɒʧ"),
	("want", "wˈɒnt"),
	("what", "wˈɒt"),
	("wash", "wˈɒʃ"),
	("holiday", "hˈɒlɪdA"),
	("honest", "ˈɒnɪst"),
	("sorry", "sˈɒɹi"),
	("tomorrow", "təmˈɒɹQ"),
	// Iconic UK lexical, yod-retention, and crisp-T words
	("schedule", "ʃˈɛdjuːl"),
	("vitamin", "vˈɪtəmɪn"),
	("privacy", "pɹˈɪvəsi"),
	("tomato", "təmˈɑːtQ"),
	("either", "ˈIðə"),
	("neither", "nˈIðə"),
	("leisure", "lˈɛʒə"),
	("mobile", "mˈQbIl"),
	("route", "ɹˈuːt"),
	("new", "njˈuː"),
	("news", "njˈuːz"),
	("due", "djˈuː"),
	("duty", "djˈuːti"),
	("tune", "tjˈuːn"),
	("student", "stjˈuːdənt"),
	("tuesday", "tjˈuːzdA"),
	("water", "wˈɔːtə"),
	("better", "bˈɛtə"),
	("little", "lˈɪtəl"),
	("matter", "mˈætə"),
	("butter", "bˈʌtə"),
	("party", "pˈɑːti"),
	("world", "wˈɜːld"),
	("work", "wˈɜːk"),
	("first", "fˈɜːst"),
	("word", "wˈɜːd"),
	("garage", "ɡˈæɹɑːʒ"),
	("often", "ˈɒfən"),
];

fn british_rp_word_ipa(lower: &str) -> Option<&'static str> {
	BRITISH_RP_WORD_OVERRIDES
		.iter()
		.find(|&&(word, _)| word == lower)
		.map(|&(_, ipa)| ipa)
}

fn is_unstressed_helper(lower: &str) -> bool {
	matches!(
		lower,
		"am" | "are"
			| "be"
			| "been"
			| "has"
			| "have"
			| "had"
			| "do"
			| "does"
			| "did"
			| "will"
			| "would"
			| "could"
			| "should"
			| "may"
			| "might"
			| "must"
			| "shall"
			| "so"
			| "just"
			| "this"
			| "these"
			| "those"
			| "what"
			| "who"
			| "how"
			| "when"
			| "where"
			| "which"
	)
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

fn arpabet_phone_to_misaki(phone: &str, accent: TargetAccent) -> &'static str {
	let base = phone.trim_end_matches(|c: char| c.is_ascii_digit());
	match (base, accent) {
		("EY", _) => "A",
		("AY", _) => "I",
		("OW", TargetAccent::BritishRp) => "Q",
		("OW", _) => "O",
		("AW", _) => "W",
		("OY", _) => "Y",
		("ER", TargetAccent::BritishRp) if phone.ends_with('0') => "ə",
		("ER", TargetAccent::BritishRp) => "ɜː",
		("ER", _) if phone.ends_with('0') => "ɚ",
		("ER", _) => "ɜɹ",
		("IH", _) if phone.ends_with('0') => "ᵻ",
		("AO", TargetAccent::BritishRp) => "ɔː",
		("AA", TargetAccent::BritishRp) => "ɑː",
		_ => arpabet_phone_to_ipa(phone, accent),
	}
}

fn is_vowel_phone(phone: &str) -> bool {
	phone
		.bytes()
		.last()
		.map(|b| b.is_ascii_digit())
		.unwrap_or(false)
}

fn is_stressed_vowel(phone: &str) -> bool {
	phone.ends_with('1') || phone.ends_with('2')
}

fn is_unstressed_vowel(phone: &str) -> bool {
	phone.ends_with('0')
}

pub fn arpabet_to_misaki_ipa(
	phones: &[String],
	accent: TargetAccent,
	emit_stress: bool,
) -> String {
	let mut out = String::new();
	let vowel_count = phones.iter().filter(|p| is_vowel_phone(p)).count();
	for (i, p) in phones.iter().enumerate() {
		if emit_stress && vowel_count > 1 {
			if p.ends_with('1') {
				out.push('ˈ');
			} else if p.ends_with('2') {
				out.push('ˌ');
			}
		}
		if accent == TargetAccent::GeneralAmerican && p == "T" && i > 0 && i + 1 < phones.len() {
			let prev = &phones[i - 1];
			let next = &phones[i + 1];
			let prev_ok = is_stressed_vowel(prev) || prev == "R";
			let next_ok = is_unstressed_vowel(next);
			if prev_ok && next_ok {
				out.push('ɾ');
				continue;
			}
		}
		if accent == TargetAccent::BritishRp
			&& p == "R"
			&& i > 0
			&& is_vowel_phone(&phones[i - 1])
		{
			let next_is_vowel = phones
				.get(i + 1)
				.map(|n| is_vowel_phone(n))
				.unwrap_or(false);
			if !next_is_vowel {
				let prev_base = phones[i - 1].trim_end_matches(|c: char| c.is_ascii_digit());
				if !matches!(prev_base, "AA" | "AO" | "ER") {
					out.push('ə');
				}
				continue;
			}
		}
		out.push_str(arpabet_phone_to_misaki(p, accent));
	}
	out
}

/// Expands English numbers, decimals, years, ordinals, percentages, currency, and common symbols
/// into spoken English words so Kokoro never skips numeric tokens.
pub fn normalize_text_for_tts(text: &str) -> String {
	let pre = text
		.replace(['—', '–'], ", ")
		.replace('&', " and ")
		.replace(['’', '‘'], "'")
		.replace(['“', '”'], "\"");

	let mut out = Vec::new();
	for raw in pre.split_whitespace() {
		let lead_len = raw
			.find(|c: char| c.is_ascii_alphanumeric() || c == '$')
			.unwrap_or(raw.len());
		let leading = &raw[..lead_len];
		let rest = &raw[lead_len..];
		let trail_start = rest
			.rfind(|c: char| c.is_ascii_alphanumeric() || c == '%')
			.map(|idx| idx + rest[idx..].chars().next().map(|c| c.len_utf8()).unwrap_or(0))
			.unwrap_or(0);
		let core = &rest[..trail_start];
		let trailing = &rest[trail_start..];

		if let Some(spoken) = expand_numeric_token(core) {
			out.push(format!("{leading}{spoken}{trailing}"));
		} else {
			out.push(raw.to_string());
		}
	}
	out.join(" ")
}

fn expand_numeric_token(token: &str) -> Option<String> {
	if token.is_empty() {
		return None;
	}
	if let Some(num_str) = token.strip_prefix('$') {
		let clean = num_str.replace(',', "");
		if let Some((dollars_s, cents_s)) = clean.split_once('.') {
			let dollars: u64 = dollars_s.parse().ok()?;
			let cents: u64 = cents_s.parse().ok()?;
			let d_word = number_to_words(dollars);
			let d_unit = if dollars == 1 { "dollar" } else { "dollars" };
			if cents == 0 {
				return Some(format!("{d_word} {d_unit}"));
			}
			let c_word = number_to_words(cents);
			let c_unit = if cents == 1 { "cent" } else { "cents" };
			return Some(format!("{d_word} {d_unit} and {c_word} {c_unit}"));
		}
		let dollars: u64 = clean.parse().ok()?;
		let d_unit = if dollars == 1 { "dollar" } else { "dollars" };
		return Some(format!("{} {d_unit}", number_to_words(dollars)));
	}

	if let Some(num_str) = token.strip_suffix('%') {
		let expanded = expand_plain_number(num_str)?;
		return Some(format!("{expanded} percent"));
	}

	let lower = token.to_ascii_lowercase();
	for suffix in ["st", "nd", "rd", "th"] {
		if let Some(digits) = lower.strip_suffix(suffix)
			&& !digits.is_empty()
			&& digits.chars().all(|c| c.is_ascii_digit())
		{
			let n: u64 = digits.parse().ok()?;
			return Some(ordinal_to_words(n));
		}
	}

	expand_plain_number(token)
}

fn expand_plain_number(token: &str) -> Option<String> {
	let clean = token.replace(',', "");
	if let Some((int_s, frac_s)) = clean.split_once('.') {
		if !int_s.is_empty()
			&& !frac_s.is_empty()
			&& int_s.chars().all(|c| c.is_ascii_digit())
			&& frac_s.chars().all(|c| c.is_ascii_digit())
		{
			let int_val: u64 = int_s.parse().ok()?;
			let mut parts = vec![number_to_words(int_val), "point".to_string()];
			for ch in frac_s.chars() {
				let d = ch.to_digit(10)? as u64;
				parts.push(number_to_words(d));
			}
			return Some(parts.join(" "));
		}
		return None;
	}

	if !clean.chars().all(|c| c.is_ascii_digit()) {
		return None;
	}
	let n: u64 = clean.parse().ok()?;
	if (1900..=2099).contains(&n) && clean.len() == 4 {
		let hi = n / 100;
		let lo = n % 100;
		if lo == 0 {
			return Some(if hi == 20 {
				"two thousand".into()
			} else {
				format!("{} hundred", number_to_words(hi))
			});
		}
		if lo < 10 {
			return Some(if hi == 20 {
				format!("two thousand {}", number_to_words(lo))
			} else {
				format!("{} oh {}", number_to_words(hi), number_to_words(lo))
			});
		}
		return Some(format!("{} {}", number_to_words(hi), number_to_words(lo)));
	}
	Some(number_to_words(n))
}

fn number_to_words(n: u64) -> String {
	const ONES: &[&str] = &[
		"zero",
		"one",
		"two",
		"three",
		"four",
		"five",
		"six",
		"seven",
		"eight",
		"nine",
		"ten",
		"eleven",
		"twelve",
		"thirteen",
		"fourteen",
		"fifteen",
		"sixteen",
		"seventeen",
		"eighteen",
		"nineteen",
	];
	const TENS: &[&str] = &[
		"", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
	];

	if n < 20 {
		return ONES[n as usize].to_string();
	}
	if n < 100 {
		let t = (n / 10) as usize;
		let r = n % 10;
		return if r == 0 {
			TENS[t].to_string()
		} else {
			format!("{} {}", TENS[t], ONES[r as usize])
		};
	}
	if n < 1_000 {
		let h = n / 100;
		let r = n % 100;
		return if r == 0 {
			format!("{} hundred", ONES[h as usize])
		} else {
			format!("{} hundred {}", ONES[h as usize], number_to_words(r))
		};
	}
	if n < 1_000_000 {
		let th = n / 1_000;
		let r = n % 1_000;
		return if r == 0 {
			format!("{} thousand", number_to_words(th))
		} else {
			format!("{} thousand {}", number_to_words(th), number_to_words(r))
		};
	}
	if n < 1_000_000_000 {
		let m = n / 1_000_000;
		let r = n % 1_000_000;
		return if r == 0 {
			format!("{} million", number_to_words(m))
		} else {
			format!("{} million {}", number_to_words(m), number_to_words(r))
		};
	}
	n.to_string()
}

fn ordinal_to_words(n: u64) -> String {
	match n {
		1 => "first".into(),
		2 => "second".into(),
		3 => "third".into(),
		4 => "fourth".into(),
		5 => "fifth".into(),
		8 => "eighth".into(),
		9 => "ninth".into(),
		12 => "twelfth".into(),
		20 => "twentieth".into(),
		30 => "thirtieth".into(),
		_ => {
			let base = number_to_words(n);
			if let Some(stem) = base.strip_suffix("one") {
				format!("{stem}first")
			} else if let Some(stem) = base.strip_suffix("two") {
				format!("{stem}second")
			} else if let Some(stem) = base.strip_suffix("three") {
				format!("{stem}third")
			} else if let Some(stem) = base.strip_suffix("five") {
				format!("{stem}fifth")
			} else if let Some(stem) = base.strip_suffix("eight") {
				format!("{stem}eighth")
			} else if let Some(stem) = base.strip_suffix("nine") {
				format!("{stem}ninth")
			} else if let Some(stem) = base.strip_suffix('y') {
				format!("{stem}ieth")
			} else {
				format!("{base}th")
			}
		}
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

/// Official Kokoro-82M v1.0 IPA character-to-token-ID mapping (pad=0).
pub fn kokoro_ipa_to_token_ids(ipa: &str) -> Vec<i64> {
	let mut ids = Vec::with_capacity(ipa.len() + 2);
	ids.push(0);
	for ch in ipa.chars() {
		if let Some(id) = kokoro_char_id(ch) {
			ids.push(id);
		}
	}
	if ids.len() > 511 {
		ids.truncate(511);
	}
	ids.push(0);
	ids
}

fn kokoro_char_id(ch: char) -> Option<i64> {
	Some(match ch {
		';' => 1,
		':' => 2,
		',' => 3,
		'.' => 4,
		'!' => 5,
		'?' => 6,
		'—' => 9,
		'…' => 10,
		'"' => 11,
		'(' => 12,
		')' => 13,
		' ' => 16,
		'A' => 24,
		'I' => 25,
		'O' => 31,
		'Q' => 33,
		'S' => 35,
		'T' => 36,
		'W' => 39,
		'Y' => 41,
		'a' => 43,
		'b' => 44,
		'c' => 45,
		'd' => 46,
		'e' => 47,
		'f' => 48,
		'h' => 50,
		'i' => 51,
		'j' => 52,
		'k' => 53,
		'l' => 54,
		'm' => 55,
		'n' => 56,
		'o' => 57,
		'p' => 58,
		'q' => 59,
		'r' => 60,
		's' => 61,
		't' => 62,
		'u' => 63,
		'v' => 64,
		'w' => 65,
		'x' => 66,
		'y' => 67,
		'z' => 68,
		'ɑ' => 69,
		'ɐ' => 70,
		'ɒ' => 71,
		'æ' => 72,
		'β' => 75,
		'ɔ' => 76,
		'ɕ' => 77,
		'ç' => 78,
		'ɖ' => 80,
		'ð' => 81,
		'ʤ' => 82,
		'ə' => 83,
		'ɚ' => 85,
		'ɛ' => 86,
		'ɜ' => 87,
		'ɟ' => 90,
		'ɡ' | 'g' => 92,
		'ɥ' => 99,
		'ɨ' => 101,
		'ɪ' => 102,
		'ʝ' => 103,
		'ɯ' => 110,
		'ɰ' => 111,
		'ŋ' => 112,
		'ɳ' => 113,
		'ɲ' => 114,
		'ɴ' => 115,
		'ø' => 116,
		'ɸ' => 118,
		'θ' => 119,
		'œ' => 120,
		'ɹ' => 123,
		'ɾ' => 125,
		'ɻ' => 126,
		'ʁ' => 128,
		'ɽ' => 129,
		'ʂ' => 130,
		'ʃ' => 131,
		'ʈ' => 132,
		'ʧ' => 133,
		'ʊ' => 135,
		'ʋ' => 136,
		'ʌ' => 138,
		'ɣ' => 139,
		'ɤ' => 140,
		'χ' => 142,
		'ʎ' => 143,
		'ʒ' => 147,
		'ʔ' => 148,
		'ˈ' => 156,
		'ˌ' => 157,
		'ː' => 158,
		'ʰ' => 162,
		'ʲ' => 164,
		'↓' => 169,
		'→' => 171,
		'↗' => 172,
		'↘' => 173,
		'ᵻ' => 177,
		_ => return None,
	})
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
	fn parses_cmudict_and_maps_to_misaki_kokoro_tokens() {
		let dict = EnglishLexicon::parse_cmudict(
			";;; comment\nthink TH IH1 NG K\nhello HH AH0 L OW1\nbetter B EH1 T ER0\nthe DH AH0\n",
		);
		assert_eq!(dict.lookup_arpabet("Think!"), vec!["TH", "IH1", "NG", "K"]);
		let ipa = dict.text_to_kokoro_ipa("Hello, better think!", TargetAccent::GeneralAmerican);
		assert!(ipa.contains('O'), "US OW must map to Misaki 'O': {ipa}");
		assert!(ipa.contains('ɾ'), "US intervocalic T in better must flap to 'ɾ': {ipa}");
		assert!(ipa.contains('ɚ'), "US unstressed ER0 must map to 'ɚ': {ipa}");
		assert!(ipa.contains('θ'));
		let ids = kokoro_ipa_to_token_ids(&ipa);
		assert_eq!(ids.first().copied(), Some(0));
		assert_eq!(ids.last().copied(), Some(0));
		assert!(ids.contains(&31));
		assert!(ids.contains(&125));
		assert!(ids.contains(&119));
	}

	#[test]
	fn normalizes_numbers_percentages_currency_and_years_for_tts() {
		let norm = normalize_text_for_tts("In 2026, I saved $50 and improved 15% on my 2nd try (1.5x).");
		assert!(norm.contains("twenty twenty six"), "got: {norm}");
		assert!(norm.contains("fifty dollars"), "got: {norm}");
		assert!(norm.contains("fifteen percent"), "got: {norm}");
		assert!(norm.contains("second"), "got: {norm}");
	}

	#[test]
	fn weak_forms_omit_robotic_primary_stress_on_function_words() {
		let dict = EnglishLexicon::parse_cmudict(
			"the DH IY1\nto T UW1\nfor F AO1 R\napple AE1 P AH0 L\nstore S T AO1 R\n",
		);
		let ipa =
			dict.text_to_kokoro_ipa("the apple to the store for you", TargetAccent::GeneralAmerican);
		assert!(ipa.starts_with("ði "), "the before vowel should be ði: {ipa}");
		assert!(ipa.contains(" tə "), "to should weaken to tə: {ipa}");
		assert!(ipa.contains(" fɚ "), "for should weaken to fɚ: {ipa}");
		let stress_count = ipa.chars().filter(|&c| c == 'ˈ').count();
		assert_eq!(
			stress_count, 1,
			"only multisyllable content word 'apple' should carry ˈ, not function words: {ipa}"
		);
	}

	#[test]
	fn phonetic_the_and_clause_final_strong_forms_sound_natural() {
		let dict = EnglishLexicon::parse_cmudict(
			"the DH AH0\n\
			 university Y UW2 N AH0 V ER1 S AH0 T IY0\n\
			 hour AW1 ER0\n\
			 from F R AH1 M\n\
			 can K AE1 N\n\
			 where W EH1 R\n\
			 are AA1 R\n\
			 you Y UW1\n\
			 yes Y EH1 S\n\
			 i AY1\n\
			 remote R IH0 M OW1 T\n\
			 first F ER1 S T\n",
		);
		let uni = dict.text_to_kokoro_ipa("the university", TargetAccent::GeneralAmerican);
		assert!(uni.starts_with("ðə "), "the before /j/ consonant must be ðə: {uni}");

		let hr = dict.text_to_kokoro_ipa("the hour", TargetAccent::GeneralAmerican);
		assert!(hr.starts_with("ði "), "the before silent-h vowel must be ði: {hr}");

		let stranded = dict.text_to_kokoro_ipa("Where are you from?", TargetAccent::GeneralAmerican);
		assert!(stranded.ends_with("fɹʌm?"), "clause-final 'from?' must use strong form: {stranded}");

		let can_end = dict.text_to_kokoro_ipa("Yes, I can!", TargetAccent::GeneralAmerican);
		assert!(can_end.ends_with("kæn!"), "clause-final 'can!' must use strong form: {can_end}");

		let compound = dict.text_to_kokoro_ipa("remote-first", TargetAccent::GeneralAmerican);
		assert!(compound.contains("ɹᵻmˈOt"), "hyphenated compound must use CMUdict parts: {compound}");
		assert!(compound.contains("fɜɹst"), "second part of hyphenated compound must match CMUdict: {compound}");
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
	fn british_rp_applies_non_rhotic_r_and_uk_lexical_overrides() {
		let dict = EnglishLexicon::parse_cmudict(
			"car K AA1 R\n\
			 park P AA1 R K\n\
			 more M AO1 R\n\
			 here HH IH1 R\n\
			 care K EH1 R\n\
			 tour T UH1 R\n\
			 fire F AY1 R\n\
			 very V EH1 R IY0\n\
			 water W AO1 T ER0\n\
			 can't K AE1 N T\n\
			 schedule S K EH1 JH UW0 L\n\
			 hot HH AA1 T\n\
			 world W ER1 L D\n",
		);

		let car_uk = dict.text_to_kokoro_ipa("car", TargetAccent::BritishRp);
		let car_us = dict.text_to_kokoro_ipa("car", TargetAccent::GeneralAmerican);
		assert_eq!(car_uk, "kɑː");
		assert_ne!(car_uk, car_us);
		assert!(!car_uk.contains('ɹ'));

		assert_eq!(dict.text_to_kokoro_ipa("park", TargetAccent::BritishRp), "pɑːk");
		assert_eq!(dict.text_to_kokoro_ipa("more", TargetAccent::BritishRp), "mɔː");
		assert_eq!(dict.text_to_kokoro_ipa("here", TargetAccent::BritishRp), "hɪə");
		assert_eq!(dict.text_to_kokoro_ipa("care", TargetAccent::BritishRp), "kɛə");
		assert_eq!(dict.text_to_kokoro_ipa("tour", TargetAccent::BritishRp), "tʊə");
		assert_eq!(dict.text_to_kokoro_ipa("fire", TargetAccent::BritishRp), "fIə");
		assert!(
			dict.text_to_kokoro_ipa("very", TargetAccent::BritishRp).contains('ɹ'),
			"intervocalic R in very must remain rhotic"
		);

		let sample_words = ["water", "can't", "schedule", "hot", "world"];
		for word in sample_words {
			let uk = dict.text_to_kokoro_ipa(word, TargetAccent::BritishRp);
			let us = dict.text_to_kokoro_ipa(word, TargetAccent::GeneralAmerican);
			assert_ne!(uk, us, "UK RP IPA must differ from US for {word}: {uk}");
			assert!(!uk.contains('ɹ'), "UK RP IPA must not have post-vocalic ɹ for {word}: {uk}");
			assert!(!uk.contains('ɾ'), "UK RP IPA must not have American flap ɾ for {word}: {uk}");
		}

		let mut seen = std::collections::HashSet::new();
		for &(word, ipa) in BRITISH_RP_WORD_OVERRIDES {
			assert!(seen.insert(word), "duplicate UK RP override key: {word}");
			assert_eq!(british_rp_word_ipa(word), Some(ipa));
			for ch in ipa.chars() {
				assert!(
					kokoro_char_id(ch).is_some(),
					"UK RP override for {word:?} contains unmapped Kokoro char {ch:?} in {ipa:?}"
				);
			}
			let ids = kokoro_ipa_to_token_ids(ipa);
			assert!(
				ids.len() > 2,
				"UK RP override for {word:?} must map to non-empty Kokoro token IDs: {ids:?}"
			);
		}
	}
}
