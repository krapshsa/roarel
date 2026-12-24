use crate::config::UiLocale;
use crate::learning::LocalizedText;

pub fn build_backchain_steps(sentence: &str) -> Vec<String> {
	let trimmed = sentence.trim();
	if trimmed.is_empty() {
		return Vec::new();
	}
	let words: Vec<&str> = trimmed.split_whitespace().collect();
	if words.len() < 3 {
		return Vec::new();
	}

	let n = words.len();
	let target_steps: usize = if n <= 4 {
		2
	} else if n <= 8 {
		3
	} else {
		4
	};

	let mut cut_starts = Vec::with_capacity(target_steps);
	for step in 1..target_steps {
		let words_from_end = ((n * step) / target_steps).max(2).min(n - 1);
		let start_idx = n - words_from_end;
		if !cut_starts.contains(&start_idx) && start_idx > 0 {
			cut_starts.push(start_idx);
		}
	}
	cut_starts.sort_unstable_by(|a, b| b.cmp(a));
	cut_starts.push(0);

	cut_starts
		.into_iter()
		.map(|start| words[start..].join(" "))
		.collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimalPair {
	pub target: &'static str,
	pub contrast: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct MinimalPairGroup {
	pub id: &'static str,
	pub arpabet_keys: &'static [&'static str],
	pub contrast_ipa: &'static str,
	pub title: LocalizedText,
	pub coaching_tip: LocalizedText,
	pub pairs: &'static [MinimalPair],
}

impl MinimalPairGroup {
	pub fn title_for(&self, locale: UiLocale) -> &'static str {
		self.title.get(locale)
	}

	pub fn tip_for(&self, locale: UiLocale) -> &'static str {
		self.coaching_tip.get(locale)
	}
}

pub const HVPT_MINIMAL_PAIR_GROUPS: &[MinimalPairGroup] = &[
	MinimalPairGroup {
		id: "th_vs_s",
		arpabet_keys: &["TH"],
		contrast_ipa: "/θ/ vs /s/",
		title: LocalizedText {
			zh_tw: "清咬舌音 /θ/ 對比 /s/",
			zh_cn: "清咬舌音 /θ/ 对比 /s/",
			en: "Voiceless Dental /θ/ vs /s/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發左側單字時舌尖務必輕觸上門牙下緣送氣，別縮回牙後發成 /s/。",
			zh_cn: "发左侧单词时舌尖务必轻触上门牙下缘送气，别缩回牙后发成 /s/。",
			en: "Keep the tongue tip gently against the upper teeth edge for /θ/, pulled back for /s/.",
		},
		pairs: &[
			MinimalPair { target: "think", contrast: "sink" },
			MinimalPair { target: "thank", contrast: "sank" },
			MinimalPair { target: "path", contrast: "pass" },
			MinimalPair { target: "mouth", contrast: "mouse" },
		],
	},
	MinimalPairGroup {
		id: "dh_vs_d",
		arpabet_keys: &["DH"],
		contrast_ipa: "/ð/ vs /d/",
		title: LocalizedText {
			zh_tw: "濁咬舌音 /ð/ 對比 /d/",
			zh_cn: "浊咬舌音 /ð/ 对比 /d/",
			en: "Voiced Dental /ð/ vs /d/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /ð/ 時氣流要持續摩擦震動，不要像 /d/ 一樣封死再爆開。",
			zh_cn: "发 /ð/ 时气流要持续摩擦震动，不要像 /d/ 一样堵死再爆破。",
			en: "Maintain continuous buzzing airflow between tongue tip and upper teeth for /ð/.",
		},
		pairs: &[
			MinimalPair { target: "they", contrast: "day" },
			MinimalPair { target: "then", contrast: "den" },
			MinimalPair { target: "those", contrast: "doze" },
			MinimalPair { target: "breathe", contrast: "breed" },
		],
	},
	MinimalPairGroup {
		id: "v_vs_w",
		arpabet_keys: &["V", "W"],
		contrast_ipa: "/v/ vs /w/",
		title: LocalizedText {
			zh_tw: "唇齒音 /v/ 對比圓唇 /w/",
			zh_cn: "唇齿音 /v/ 对比圆唇 /w/",
			en: "Labiodental /v/ vs Rounded /w/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /v/ 上牙輕咬下唇並振動聲帶；發 /w/ 雙唇撮圓且門牙完全不碰下唇。",
			zh_cn: "发 /v/ 上牙轻咬下唇并振动声带；发 /w/ 双唇撮圆且门牙完全不碰下唇。",
			en: "Touch upper teeth to lower lip with voicing for /v/; round lips with zero teeth contact for /w/.",
		},
		pairs: &[
			MinimalPair { target: "vine", contrast: "wine" },
			MinimalPair { target: "vest", contrast: "west" },
			MinimalPair { target: "very", contrast: "wary" },
			MinimalPair { target: "vet", contrast: "wet" },
		],
	},
	MinimalPairGroup {
		id: "iy_vs_ih",
		arpabet_keys: &["IY", "IH"],
		contrast_ipa: "/iː/ vs /ɪ/",
		title: LocalizedText {
			zh_tw: "緊長音 /iː/ 對比鬆短音 /ɪ/",
			zh_cn: "紧长音 /iː/ 对比松短音 /ɪ/",
			en: "Tense /iː/ vs Lax /ɪ/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "差別不只在長短：/iː/ 嘴角拉緊舌高位，/ɪ/ 下巴略降且舌肌完全放鬆。",
			zh_cn: "差别不只在长短：/iː/ 嘴角拉紧舌高位，/ɪ/ 下巴略降且舌肌完全放松。",
			en: "Distinguish vowel quality, not just length: tense spread lips for /iː/, relaxed slightly lower jaw for /ɪ/.",
		},
		pairs: &[
			MinimalPair { target: "sheep", contrast: "ship" },
			MinimalPair { target: "leave", contrast: "live" },
			MinimalPair { target: "feel", contrast: "fill" },
			MinimalPair { target: "seat", contrast: "sit" },
		],
	},
	MinimalPairGroup {
		id: "ae_vs_eh",
		arpabet_keys: &["AE", "EH"],
		contrast_ipa: "/æ/ vs /ɛ/",
		title: LocalizedText {
			zh_tw: "大開口 /æ/ 對比中開口 /ɛ/",
			zh_cn: "大开口 /æ/ 对比中开口 /ɛ/",
			en: "Open /æ/ vs Mid /ɛ/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /æ/ 時下巴明顯往下掉兩指寬，避免和 /ɛ/ 混成同一個「欸」。",
			zh_cn: "发 /æ/ 时下巴明显向下张开两指宽，避免和 /ɛ/ 混成同一个“欸”。",
			en: "Drop the jaw clearly wider for /æ/ (bad, man) than for /ɛ/ (bed, men).",
		},
		pairs: &[
			MinimalPair { target: "bad", contrast: "bed" },
			MinimalPair { target: "man", contrast: "men" },
			MinimalPair { target: "pan", contrast: "pen" },
			MinimalPair { target: "sat", contrast: "set" },
		],
	},
	MinimalPairGroup {
		id: "l_vs_r",
		arpabet_keys: &["L", "R"],
		contrast_ipa: "/l/ vs /ɹ/",
		title: LocalizedText {
			zh_tw: "舌尖抵齒齦 /l/ 對比懸空捲舌 /ɹ/",
			zh_cn: "舌尖抵齿龈 /l/ 对比悬空卷舌 /ɹ/",
			en: "Alveolar /l/ vs Bunched /ɹ/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /l/ 舌尖穩貼上齒齦、不圓唇；發 /ɹ/ 舌尖完全懸空不碰上顎並微撮雙唇。",
			zh_cn: "发 /l/ 舌尖稳贴上齿龈、不圆唇；发 /ɹ/ 舌尖完全悬空不碰上腭并微撮双唇。",
			en: "Firm alveolar contact with neutral lips for /l/; zero roof contact with subtle lip rounding for /ɹ/.",
		},
		pairs: &[
			MinimalPair { target: "light", contrast: "right" },
			MinimalPair { target: "lead", contrast: "read" },
			MinimalPair { target: "play", contrast: "pray" },
			MinimalPair { target: "glass", contrast: "grass" },
		],
	},
	MinimalPairGroup {
		id: "ng_vs_n",
		arpabet_keys: &["NG", "N"],
		contrast_ipa: "/ŋ/ vs /n/",
		title: LocalizedText {
			zh_tw: "後鼻音 /ŋ/ 對比前鼻音 /n/",
			zh_cn: "后鼻音 /ŋ/ 对比前鼻音 /n/",
			en: "Velar Nasal /ŋ/ vs Alveolar /n/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /ŋ/ 舌根抬起貼住軟顎（舌尖放平）；發 /n/ 則是舌尖頂住上齒齦。",
			zh_cn: "发 /ŋ/ 舌根抬起贴住软腭（舌尖放平）；发 /n/ 则是舌尖顶住上齿龈。",
			en: "Raise the back of the tongue to the soft palate for /ŋ/; raise the tongue tip to the ridge for /n/.",
		},
		pairs: &[
			MinimalPair { target: "thing", contrast: "thin" },
			MinimalPair { target: "sing", contrast: "sin" },
			MinimalPair { target: "wing", contrast: "win" },
			MinimalPair { target: "rang", contrast: "ran" },
		],
	},
	MinimalPairGroup {
		id: "sh_vs_s",
		arpabet_keys: &["SH", "S"],
		contrast_ipa: "/ʃ/ vs /s/",
		title: LocalizedText {
			zh_tw: "圓唇擦音 /ʃ/ 對比平唇 /s/",
			zh_cn: "圆唇擦音 /ʃ/ 对比平唇 /s/",
			en: "Postalveolar /ʃ/ vs Alveolar /s/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /ʃ/ 雙唇明顯向前撮圓、舌葉退後；發 /s/ 嘴角平展且氣流更尖銳。",
			zh_cn: "发 /ʃ/ 双唇明显向前撮圆、舌叶退后；发 /s/ 嘴角平展且气流更尖锐。",
			en: "Round and protrude lips for /ʃ/ (she, ship); spread lips for sharp high-frequency /s/ (sea, sip).",
		},
		pairs: &[
			MinimalPair { target: "she", contrast: "sea" },
			MinimalPair { target: "ship", contrast: "sip" },
			MinimalPair { target: "short", contrast: "sort" },
			MinimalPair { target: "sheet", contrast: "seat" },
		],
	},
	MinimalPairGroup {
		id: "uw_vs_uh",
		arpabet_keys: &["UW", "UH"],
		contrast_ipa: "/uː/ vs /ʊ/",
		title: LocalizedText {
			zh_tw: "緊圓長音 /uː/ 對比鬆短 /ʊ/",
			zh_cn: "紧圆长音 /uː/ 对比松短 /ʊ/",
			en: "Tense /uː/ vs Lax /ʊ/",
		},
		coaching_tip: LocalizedText {
			zh_tw: "發 /uː/ 雙唇收緊成小圓孔；發 /ʊ/（如 full, good）雙唇微圓放鬆即可。",
			zh_cn: "发 /uː/ 双唇收紧成小圆孔；发 /ʊ/（如 full, good）双唇微圆放松即可。",
			en: "Tightly round lips for /uː/ (fool, pool); relax the lips and jaw for /ʊ/ (full, pull).",
		},
		pairs: &[
			MinimalPair { target: "fool", contrast: "full" },
			MinimalPair { target: "pool", contrast: "pull" },
			MinimalPair { target: "suit", contrast: "soot" },
			MinimalPair { target: "Luke", contrast: "look" },
		],
	},
];

pub fn lookup_minimal_pairs_for_arpabet(arpabet: &str) -> Option<&'static MinimalPairGroup> {
	let base = arpabet
		.trim()
		.trim_end_matches(|c: char| c.is_ascii_digit())
		.to_ascii_uppercase();
	HVPT_MINIMAL_PAIR_GROUPS
		.iter()
		.find(|group| group.arpabet_keys.iter().any(|&k| k == base))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn backchain_builds_progressive_trailing_chunks_ending_with_full_sentence() {
		let steps = build_backchain_steps("I really enjoy working remotely.");
		assert_eq!(steps.len(), 3);
		assert_eq!(steps[0], "working remotely.");
		assert_eq!(steps[1], "enjoy working remotely.");
		assert_eq!(steps[2], "I really enjoy working remotely.");

		assert!(build_backchain_steps("Hello world").is_empty());
		assert!(build_backchain_steps("").is_empty());
	}

	#[test]
	fn minimal_pair_lookup_strips_stress_digits_and_covers_chinese_l1_trouble_sounds() {
		let th = lookup_minimal_pairs_for_arpabet("TH").expect("TH pair group");
		assert_eq!(th.pairs[0].target, "think");
		assert_eq!(th.pairs[0].contrast, "sink");

		let ih = lookup_minimal_pairs_for_arpabet("IH1").expect("IH1 strips digit");
		assert_eq!(ih.id, "iy_vs_ih");

		let ae = lookup_minimal_pairs_for_arpabet("AE1").expect("AE1 group");
		assert_eq!(ae.id, "ae_vs_eh");

		assert!(lookup_minimal_pairs_for_arpabet("V").is_some());
		assert!(lookup_minimal_pairs_for_arpabet("R").is_some());
		assert!(lookup_minimal_pairs_for_arpabet("NG").is_some());
	}
}
