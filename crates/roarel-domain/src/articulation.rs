use crate::config::{TargetAccent, UiLocale};
use crate::models::{Millis, WordTiming};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArticulationPlace {
	Bilabial,
	Labiodental,
	Dental,
	Alveolar,
	Postalveolar,
	Palatal,
	Velar,
	Glottal,
	FrontVowel,
	CentralVowel,
	BackVowel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArticulationManner {
	Plosive,
	Fricative,
	Affricate,
	Nasal,
	Approximant,
	Lateral,
	Vowel,
	Diphthong,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AirflowKind {
	Burst,
	Frication,
	Nasal,
	Lateral,
	OpenOral,
	Glottal,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArticulatoryPose {
	pub jaw_open: f32,
	pub lip_round: f32,
	pub lip_close: f32,
	pub lower_lip_to_teeth: f32,
	pub tongue_tip: (f32, f32),
	pub tongue_blade: (f32, f32),
	pub tongue_body: (f32, f32),
	pub tongue_root: (f32, f32),
	pub tongue_curl: f32,
	pub velum_open: f32,
	pub voiced: bool,
	pub airflow: AirflowKind,
	pub hotspot: (f32, f32),
}

impl ArticulatoryPose {
	pub fn lerp(&self, other: &Self, t: f32) -> Self {
		let clamped = t.clamp(0.0, 1.0);
		let s = clamped * clamped * (3.0 - 2.0 * clamped);
		Self {
			jaw_open: lerp_f32(self.jaw_open, other.jaw_open, s),
			lip_round: lerp_f32(self.lip_round, other.lip_round, s),
			lip_close: lerp_f32(self.lip_close, other.lip_close, s),
			lower_lip_to_teeth: lerp_f32(self.lower_lip_to_teeth, other.lower_lip_to_teeth, s),
			tongue_tip: lerp_pt(self.tongue_tip, other.tongue_tip, s),
			tongue_blade: lerp_pt(self.tongue_blade, other.tongue_blade, s),
			tongue_body: lerp_pt(self.tongue_body, other.tongue_body, s),
			tongue_root: lerp_pt(self.tongue_root, other.tongue_root, s),
			tongue_curl: lerp_f32(self.tongue_curl, other.tongue_curl, s),
			velum_open: lerp_f32(self.velum_open, other.velum_open, s),
			voiced: if clamped >= 0.5 {
				other.voiced
			} else {
				self.voiced
			},
			airflow: if clamped >= 0.5 {
				other.airflow
			} else {
				self.airflow
			},
			hotspot: lerp_pt(self.hotspot, other.hotspot, s),
		}
	}
}

fn lerp_f32(a: f32, b: f32, t: f32) -> f32 {
	a + (b - a) * t
}

fn lerp_pt(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
	(lerp_f32(a.0, b.0, t), lerp_f32(a.1, b.1, t))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalizedCue {
	pub zh_tw: &'static str,
	pub zh_cn: &'static str,
	pub en: &'static str,
}

impl LocalizedCue {
	pub fn get(self, locale: UiLocale) -> &'static str {
		match locale {
			UiLocale::ZhTw => self.zh_tw,
			UiLocale::ZhCn => self.zh_cn,
			UiLocale::En => self.en,
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhonemeArticulation {
	pub arpabet: &'static str,
	pub ipa: &'static str,
	pub place: ArticulationPlace,
	pub manner: ArticulationManner,
	pub pose_start: ArticulatoryPose,
	pub pose_end: Option<ArticulatoryPose>,
	pub example_word: &'static str,
	pub place_label: LocalizedCue,
	pub tongue_cue: LocalizedCue,
	pub lips_jaw_cue: LocalizedCue,
	pub airflow_voice_cue: LocalizedCue,
	pub learner_tip: LocalizedCue,
}

const CUE_BILABIAL: LocalizedCue = LocalizedCue {
	zh_tw: "雙唇音",
	zh_cn: "双唇音",
	en: "Bilabial",
};
const CUE_LABIODENTAL: LocalizedCue = LocalizedCue {
	zh_tw: "唇齒音",
	zh_cn: "唇齿音",
	en: "Labiodental",
};
const CUE_DENTAL: LocalizedCue = LocalizedCue {
	zh_tw: "齒間音",
	zh_cn: "齿间音",
	en: "Dental",
};
const CUE_ALVEOLAR: LocalizedCue = LocalizedCue {
	zh_tw: "齒齦音",
	zh_cn: "齿龈音",
	en: "Alveolar",
};
const CUE_POSTALVEOLAR: LocalizedCue = LocalizedCue {
	zh_tw: "齒齦後音",
	zh_cn: "齿龈后音",
	en: "Postalveolar",
};
const CUE_PALATAL: LocalizedCue = LocalizedCue {
	zh_tw: "硬顎音",
	zh_cn: "硬腭音",
	en: "Palatal",
};
const CUE_VELAR: LocalizedCue = LocalizedCue {
	zh_tw: "軟顎音",
	zh_cn: "软腭音",
	en: "Velar",
};
const CUE_GLOTTAL: LocalizedCue = LocalizedCue {
	zh_tw: "聲門音",
	zh_cn: "声门音",
	en: "Glottal",
};
const CUE_FRONT_VOWEL: LocalizedCue = LocalizedCue {
	zh_tw: "前母音",
	zh_cn: "前元音",
	en: "Front vowel",
};
const CUE_CENTRAL_VOWEL: LocalizedCue = LocalizedCue {
	zh_tw: "央母音",
	zh_cn: "央元音",
	en: "Central vowel",
};
const CUE_BACK_VOWEL: LocalizedCue = LocalizedCue {
	zh_tw: "後母音",
	zh_cn: "后元音",
	en: "Back vowel",
};
const CUE_DIPHTHONG: LocalizedCue = LocalizedCue {
	zh_tw: "雙母音（滑音）",
	zh_cn: "双元音（滑音）",
	en: "Diphthong glide",
};

const SCHWA_FALLBACK_IDX: usize = 39;

pub const PHONEME_ARTICULATIONS: &[PhonemeArticulation] = &[
	PhonemeArticulation {
		arpabet: "AA",
		ipa: "ɑ",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.86,
			lip_round: 0.08,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.78),
			tongue_blade: (0.50, 0.74),
			tongue_body: (0.74, 0.72),
			tongue_root: (0.86, 0.78),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.72, 0.72),
		},
		pose_end: None,
		example_word: "father",
		place_label: CUE_BACK_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身平放低沉並向後拉，口腔後方空間完全打開。",
			zh_cn: "舌身低平并向后拉，口腔后部空间充分打开。",
			en: "Keep the tongue low and pulled back with an open throat.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "下巴大幅放低，嘴唇自然張開不圓唇。",
			zh_cn: "下巴大幅放下，嘴唇自然张开不圆唇。",
			en: "Drop the jaw wide with relaxed, unrounded lips.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，氣流暢通從口腔深處送出。",
			zh_cn: "声带振动，气流顺畅从口腔深处送出。",
			en: "Voiced with open, unrestricted oral resonance.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 hot/father 時下巴要比中文「啊」再往下放一點、聲音偏後。",
			zh_cn: "发 hot/father 时下巴要比中文“啊”再低一点、共鸣偏后。",
			en: "Drop the jaw lower and resonate further back than Mandarin 'a' (hot, father).",
		},
	},
	PhonemeArticulation {
		arpabet: "AE",
		ipa: "æ",
		place: ArticulationPlace::FrontVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.76,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.20, 0.76),
			tongue_blade: (0.34, 0.66),
			tongue_body: (0.48, 0.64),
			tongue_root: (0.72, 0.74),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.42, 0.66),
		},
		pose_end: None,
		example_word: "cat",
		place_label: CUE_FRONT_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖輕抵下齒背，舌前部壓低但保持靠前。",
			zh_cn: "舌尖轻抵下齿背，舌前部压低并保持靠前。",
			en: "Anchor the tongue tip behind lower teeth with a low, forward front body.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "下巴明顯往下打開，嘴角微微向兩側拉開。",
			zh_cn: "下巴明显向下张开，嘴角微微向两侧拉开。",
			en: "Drop the jaw wide while spreading the corners of the lips slightly.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，口腔前部共鳴飽滿清晰。",
			zh_cn: "声带振动，口腔前部共鸣饱满清晰。",
			en: "Voiced with bright, open front resonance.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "區分 bad /æ/ 與 bed /ɛ/ 的關鍵是下巴要開得夠大，別發成窄的「欸」。",
			zh_cn: "区分 bad /æ/ 与 bed /ɛ/ 的关键是下巴要张大，别发成窄的“欸”。",
			en: "Open the jaw noticeably wider than EH so bad/man never sound like bed/men.",
		},
	},
	PhonemeArticulation {
		arpabet: "AH",
		ipa: "ʌ",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.56,
			lip_round: 0.05,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.68),
			tongue_blade: (0.42, 0.60),
			tongue_body: (0.58, 0.58),
			tongue_root: (0.76, 0.70),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.58),
		},
		pose_end: None,
		example_word: "cup",
		place_label: CUE_CENTRAL_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭完全放鬆停在口腔中央偏低位置，不前推也不後縮。",
			zh_cn: "舌头放松停在口腔中央偏低位置，不前推也不后缩。",
			en: "Rest the tongue relaxed in the mid-low center of the mouth.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇自然微開不繃緊，下巴中等放低。",
			zh_cn: "嘴唇自然微张不绷紧，下巴中等放下。",
			en: "Keep lips relaxed and unrounded with a medium jaw drop.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，發音短促俐落。",
			zh_cn: "声带振动，发音短促利落。",
			en: "Short, relaxed voiced central vowel.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 cup/love 時別把嘴張成「啊」也別圓唇，像自然嘆氣般短促即可。",
			zh_cn: "发 cup/love 时别张成“啊”也别圆唇，像自然轻叹一样短促即可。",
			en: "Keep it short and relaxed—less open than AA and unrounded (cup, love).",
		},
	},
	PhonemeArticulation {
		arpabet: "AO",
		ipa: "ɔ",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.64,
			lip_round: 0.68,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.72),
			tongue_blade: (0.50, 0.64),
			tongue_body: (0.72, 0.56),
			tongue_root: (0.84, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.70, 0.58),
		},
		pose_end: None,
		example_word: "thought",
		place_label: CUE_BACK_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身往後拉、舌後部略抬至中低位。",
			zh_cn: "舌身向后拉，舌后部略抬至中低位。",
			en: "Pull the tongue back and keep the back body mid-low.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇明顯收圓微前突，下巴中等偏大打開。",
			zh_cn: "双唇明显收圆微前突，下巴中等偏大打开。",
			en: "Round the lips into an oval with a moderately open jaw.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，共鳴沉穩圓潤。",
			zh_cn: "声带振动，共鸣沉稳圆润。",
			en: "Voiced with deep, rounded back resonance.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 thought/law 時嘴型要保持穩定圓唇，不要尾音滑成「歐」。",
			zh_cn: "发 thought/law 时嘴型保持稳定圆唇，不要尾音滑成“欧”。",
			en: "Hold steady oval lip rounding without gliding into OW (thought, law).",
		},
	},
	PhonemeArticulation {
		arpabet: "AW",
		ipa: "aʊ",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Diphthong,
		pose_start: ArticulatoryPose {
			jaw_open: 0.80,
			lip_round: 0.05,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.76),
			tongue_blade: (0.42, 0.70),
			tongue_body: (0.58, 0.70),
			tongue_root: (0.78, 0.76),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.70),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.26,
			lip_round: 0.88,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.28, 0.62),
			tongue_blade: (0.48, 0.48),
			tongue_body: (0.72, 0.34),
			tongue_root: (0.82, 0.56),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.70, 0.36),
		}),
		example_word: "now",
		place_label: CUE_DIPHTHONG,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭從低開的 /a/ 平滑往後上方滑向 /ʊ/。",
			zh_cn: "舌头从低开的 /a/ 平滑向后上方滑向 /ʊ/。",
			en: "Glide smoothly from a low open tongue toward a high-back /ʊ/ position.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "先大張下巴，隨即快速收合並明顯撮圓雙唇。",
			zh_cn: "先大张下巴，随即收合并明显撮圆双唇。",
			en: "Start with a wide open jaw, then close and round the lips tightly.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "全程聲帶振動，前後兩段連貫不斷氣。",
			zh_cn: "全程声带振动，前后两段连贯不断气。",
			en: "Continuous voiced glide from open oral to rounded back.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 now/house 最後一定要確實收圓雙唇，否則容易聽起來像單音「啊」。",
			zh_cn: "发 now/house 结尾一定要确实收圆双唇，否则容易听起来像单音“啊”。",
			en: "Finish the lip-rounding glide fully so now/house do not flatten out.",
		},
	},
	PhonemeArticulation {
		arpabet: "AY",
		ipa: "aɪ",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Diphthong,
		pose_start: ArticulatoryPose {
			jaw_open: 0.80,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.76),
			tongue_blade: (0.42, 0.70),
			tongue_body: (0.58, 0.70),
			tongue_root: (0.78, 0.76),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.70),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.26,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.20, 0.54),
			tongue_blade: (0.35, 0.36),
			tongue_body: (0.48, 0.32),
			tongue_root: (0.70, 0.58),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.34),
		}),
		example_word: "time",
		place_label: CUE_DIPHTHONG,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身從低開位平穩向上、向前滑至高前母音 /ɪ/。",
			zh_cn: "舌身从低开位平稳向上、向前滑至高前元音 /ɪ/。",
			en: "Glide the tongue from a low open posture up and forward toward /ɪ/.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "下巴由大幅張開逐漸合攏，嘴角微展。",
			zh_cn: "下巴由大幅张开逐渐合拢，嘴角微展。",
			en: "Close the jaw steadily from wide open while gently spreading the lips.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶持續振動，重音落在前段、尾音輕滑。",
			zh_cn: "声带持续振动，重音落在前段、尾音轻滑。",
			en: "Continuous voiced glide with weight on the open start.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "在 time/five 等字中把滑音走完整，不要因為後方有子音就把 /ɪ/ 吃掉。",
			zh_cn: "在 time/five 等词中把滑音走完整，不要因为后面有辅音就把 /ɪ/ 吞掉。",
			en: "Complete the upward glide even before final consonants (time, five).",
		},
	},
	PhonemeArticulation {
		arpabet: "B",
		ipa: "b",
		place: ArticulationPlace::Bilabial,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.10,
			lip_round: 0.0,
			lip_close: 1.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.62),
			tongue_blade: (0.40, 0.56),
			tongue_body: (0.58, 0.54),
			tongue_root: (0.76, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Burst,
			hotspot: (0.08, 0.48),
		},
		pose_end: None,
		example_word: "back",
		place_label: CUE_BILABIAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭放鬆置於口腔中立位，準備銜接下一個母音。",
			zh_cn: "舌头放松置于口腔中立位，准备衔接下一个元音。",
			en: "Keep the tongue relaxed and ready for the following vowel.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "上下唇緊密閉合蓄壓後瞬間彈開。",
			zh_cn: "上下唇紧密闭合蓄压后瞬间弹开。",
			en: "Press both lips firmly shut, then release cleanly.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲爆破音：閉唇時聲帶已預備振動，送氣極輕。",
			zh_cn: "浊爆破音：闭唇时声带已准备振动，送气很轻。",
			en: "Voiced bilabial burst with minimal aspiration.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /b/（如 job, cab）會拉長前面母音，收尾別額外加上「ㄅㄜ」的央母音。",
			zh_cn: "词尾 /b/（如 job, cab）会拉长前面元音，收尾别额外加上“额”音。",
			en: "Lengthen the vowel before word-final /b/ and avoid adding a trailing schwa (job).",
		},
	},
	PhonemeArticulation {
		arpabet: "CH",
		ipa: "tʃ",
		place: ArticulationPlace::Postalveolar,
		manner: ArticulationManner::Affricate,
		pose_start: ArticulatoryPose {
			jaw_open: 0.16,
			lip_round: 0.55,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.28, 0.24),
			tongue_blade: (0.40, 0.26),
			tongue_body: (0.58, 0.40),
			tongue_root: (0.76, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Burst,
			hotspot: (0.32, 0.25),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.18,
			lip_round: 0.64,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.34, 0.30),
			tongue_blade: (0.43, 0.26),
			tongue_body: (0.58, 0.40),
			tongue_root: (0.76, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Frication,
			hotspot: (0.36, 0.28),
		}),
		example_word: "check",
		place_label: CUE_POSTALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖與舌葉先抵住齒齦後方阻氣，再稍降釋出摩擦氣流。",
			zh_cn: "舌尖与舌叶先抵住齿龈后方阻气，再微降释放摩擦气流。",
			en: "Seal the tongue blade behind the alveolar ridge, then release into /ʃ/ frication.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇明顯向前撮圓，上下齒接近。",
			zh_cn: "双唇明显向前撮圆，上下齿接近。",
			en: "Protrude and round the lips with teeth nearly closed.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲塞擦音：先短暫停頓再強勁送出清摩擦氣流，聲帶不振動。",
			zh_cn: "清塞擦音：先短暂阻断再强劲送出摩擦气流，声带不振动。",
			en: "Voiceless stop burst flowing directly into crisp postalveolar frication.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "嘴唇要比中文「ㄑ」更圓且前突，發字尾 watch/much 時保持無聲不加尾母音。",
			zh_cn: "嘴唇要比中文“q/ch”更圆且前突，发词尾 watch/much 时保持清音不加尾元音。",
			en: "Round the lips forward and release crisply without a trailing vowel (watch, check).",
		},
	},
	PhonemeArticulation {
		arpabet: "D",
		ipa: "d",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.20,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.24),
			tongue_blade: (0.38, 0.36),
			tongue_body: (0.56, 0.48),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Burst,
			hotspot: (0.24, 0.25),
		},
		pose_end: None,
		example_word: "day",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖穩穩頂住上齒齦隆起處，阻氣後輕快放開。",
			zh_cn: "舌尖稳稳顶住上齿龈隆起处，阻气后轻快放开。",
			en: "Press the tongue tip firmly onto the alveolar ridge, then release cleanly.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇自然微張，下巴幅度小。",
			zh_cn: "嘴唇自然微张，下巴幅度小。",
			en: "Keep lips neutral and jaw slightly open.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲齒齦爆破音：聲帶振動、送氣微弱。",
			zh_cn: "浊齿龈爆破音：声带振动、送气微弱。",
			en: "Voiced alveolar stop with light release.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /d/（如 good, played）要拉長前母音並輕放舌尖，不要重發成「ㄉㄜ」。",
			zh_cn: "词尾 /d/（如 good, played）要拉长前元音并轻放舌尖，不要重发成“得”。",
			en: "Lengthen the preceding vowel before final /d/ and avoid adding an extra syllable (good).",
		},
	},
	PhonemeArticulation {
		arpabet: "DH",
		ipa: "ð",
		place: ArticulationPlace::Dental,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.22,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.08, 0.36),
			tongue_blade: (0.24, 0.40),
			tongue_body: (0.48, 0.48),
			tongue_root: (0.72, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Frication,
			hotspot: (0.12, 0.36),
		},
		pose_end: None,
		example_word: "this",
		place_label: CUE_DENTAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖輕輕伸出並貼近上門牙下緣，留出極細縫隙讓氣流通過。",
			zh_cn: "舌尖轻轻伸出并贴近上门牙下缘，留出极细缝隙让气流通过。",
			en: "Extend the tongue tip slightly between the teeth, lightly touching the upper incisors.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇放鬆微開，不要用力咬死舌尖。",
			zh_cn: "嘴唇放松微张，不要用力咬住舌尖。",
			en: "Relax the lips and keep gentle contact without biting down.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲摩擦音：喉部明顯振動，同時感受舌尖與門牙間的氣流震動。",
			zh_cn: "浊摩擦音：喉部明显振动，同时感受舌尖与门牙间的气流震动。",
			en: "Voiced continuous frication buzzing between tongue tip and upper teeth.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "別把 this/that 發成 zis/zat 或 dis/dat：一定要讓舌尖輕觸上牙緣並振動聲帶。",
			zh_cn: "别把 this/that 发成 zis/zat 或 dis/dat：舌尖必须轻触上牙缘并振动声带。",
			en: "Do not substitute /z/ or /d/ (this ≠ zis/dis): touch the upper teeth gently with voice on.",
		},
	},
	PhonemeArticulation {
		arpabet: "EH",
		ipa: "ɛ",
		place: ArticulationPlace::FrontVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.48,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.22, 0.64),
			tongue_blade: (0.36, 0.52),
			tongue_body: (0.50, 0.48),
			tongue_root: (0.74, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.50),
		},
		pose_end: None,
		example_word: "bed",
		place_label: CUE_FRONT_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖輕靠下齒背，舌前部保持在口腔中位。",
			zh_cn: "舌尖轻靠下齿背，舌前部保持在口腔中位。",
			en: "Keep the tongue tip behind lower teeth with a relaxed mid-front body.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "下巴適度張開（比 /æ/ 小），嘴唇放鬆微展。",
			zh_cn: "下巴适度张开（比 /æ/ 小），嘴唇放松微展。",
			en: "Open the jaw moderately (less than AE) with relaxed, unrounded lips.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，短促穩定不滑音。",
			zh_cn: "声带振动，短促稳定不滑音。",
			en: "Short, steady voiced front vowel without gliding.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 bed/tech 時保持單純穩定的中開嘴型，別滑成 /eɪ/ 也別張太大變成 /æ/。",
			zh_cn: "发 bed/tech 时保持单纯稳定的中开嘴型，别滑成 /eɪ/ 也别张太大变成 /æ/。",
			en: "Keep it steady and mid-open—distinct from wider AE (bad) and gliding EY (bay).",
		},
	},
	PhonemeArticulation {
		arpabet: "ER",
		ipa: "ɝ",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.36,
			lip_round: 0.42,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.36, 0.38),
			tongue_blade: (0.46, 0.40),
			tongue_body: (0.62, 0.44),
			tongue_root: (0.78, 0.62),
			tongue_curl: 0.85,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.40),
		},
		pose_end: None,
		example_word: "work",
		place_label: CUE_CENTRAL_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身往後收緊、舌尖微微上捲懸空，全程不碰上顎。",
			zh_cn: "舌身向后收紧、舌尖微微上卷悬空，全程不碰上腭。",
			en: "Bunch and curl the tongue back slightly without touching the roof of the mouth.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇微向前嘟圓，下巴自然微開。",
			zh_cn: "双唇微向前嘟圆，下巴自然微张。",
			en: "Lightly round and protrude the lips with a relaxed jaw.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶持續振動，捲舌色彩飽滿渾厚。",
			zh_cn: "声带持续振动，卷舌色彩饱满浑厚。",
			en: "Sustained voiced r-colored central vowel.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 work/first 時舌尖不要貼上齒齦，舌頭向後微收緊加上一點圓唇就有道地美式音色。",
			zh_cn: "发 work/first 时舌尖不要贴上齿龈，舌头向后微收紧加上一点圆唇就有地道美式音色。",
			en: "Avoid touching the roof; bunch the tongue back and add gentle lip rounding (work, bird).",
		},
	},
	PhonemeArticulation {
		arpabet: "EY",
		ipa: "eɪ",
		place: ArticulationPlace::FrontVowel,
		manner: ArticulationManner::Diphthong,
		pose_start: ArticulatoryPose {
			jaw_open: 0.38,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.22, 0.58),
			tongue_blade: (0.36, 0.44),
			tongue_body: (0.48, 0.42),
			tongue_root: (0.72, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.42),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.22,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.20, 0.52),
			tongue_blade: (0.34, 0.34),
			tongue_body: (0.46, 0.28),
			tongue_root: (0.70, 0.56),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.44, 0.30),
		}),
		example_word: "make",
		place_label: CUE_DIPHTHONG,
		tongue_cue: LocalizedCue {
			zh_tw: "舌前部從中前位 /e/ 平穩向上抬升至高前位 /ɪ/。",
			zh_cn: "舌前部从中前位 /e/ 平稳向上抬升至高前位 /ɪ/。",
			en: "Raise the front of the tongue smoothly from mid-front /e/ toward high-front /ɪ/.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴角微展，下巴隨滑音由中微開逐漸收小。",
			zh_cn: "嘴角微展，下巴随滑音由微张逐渐收小。",
			en: "Keep lips slightly spread as the jaw closes gently through the glide.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶持續振動，流暢滑向高前母音收尾。",
			zh_cn: "声带持续振动，流畅滑向高前元音收尾。",
			en: "Continuous voiced upward front glide.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 make/day 要有清楚的向上滑音，別停在單平的「欸」變成 /ɛ/。",
			zh_cn: "发 make/day 要有清楚的向上滑音，别停在单平的“欸”变成 /ɛ/。",
			en: "Glide upward toward /ɪ/ rather than holding a flat single vowel (make vs. met).",
		},
	},
	PhonemeArticulation {
		arpabet: "F",
		ipa: "f",
		place: ArticulationPlace::Labiodental,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.14,
			lip_round: 0.0,
			lip_close: 0.35,
			lower_lip_to_teeth: 1.0,
			tongue_tip: (0.24, 0.62),
			tongue_blade: (0.40, 0.56),
			tongue_body: (0.58, 0.54),
			tongue_root: (0.76, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Frication,
			hotspot: (0.14, 0.42),
		},
		pose_end: None,
		example_word: "fine",
		place_label: CUE_LABIODENTAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭放鬆平放於口內，不參與阻氣。",
			zh_cn: "舌头放松平放于口内，不参与阻气。",
			en: "Keep the tongue relaxed inside the mouth.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "下唇內側輕輕收回貼住上門牙邊緣。",
			zh_cn: "下唇内侧轻轻收回贴住上门牙边缘。",
			en: "Tuck the lower lip gently against the edge of the upper front teeth.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲摩擦音：氣流從唇齒細縫穩定吹出，聲帶不振動。",
			zh_cn: "清摩擦音：气流从唇齿细缝稳定吹出，声带不振动。",
			en: "Voiceless steady airflow squeezing between upper teeth and lower lip.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /f/（如 off, half）務必讓上牙輕碰下唇送出氣流，別吞掉尾音。",
			zh_cn: "词尾 /f/（如 off, half）务必让上牙轻碰下唇送出气流，别吞掉尾音。",
			en: "Maintain clear teeth-on-lip friction even at word endings (off, half).",
		},
	},
	PhonemeArticulation {
		arpabet: "G",
		ipa: "ɡ",
		place: ArticulationPlace::Velar,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.26,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.64),
			tongue_blade: (0.46, 0.52),
			tongue_body: (0.74, 0.24),
			tongue_root: (0.84, 0.48),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Burst,
			hotspot: (0.74, 0.24),
		},
		pose_end: None,
		example_word: "go",
		place_label: CUE_VELAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部抬起緊貼軟顎封住氣流，隨即迅速放開。",
			zh_cn: "舌后部抬起紧贴软腭封住气流，随即迅速放开。",
			en: "Raise the back of the tongue firmly to seal the soft palate, then release.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇與下巴依後續母音自然準備。",
			zh_cn: "嘴唇与下巴依后续元音自然准备。",
			en: "Keep lips neutral and jaw slightly open.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲軟顎爆破音：聲帶振動、釋氣溫和。",
			zh_cn: "浊软腭爆破音：声带振动、释气温和。",
			en: "Voiced velar stop release with light airflow.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /g/（如 big, dog）要拉長前面的母音並輕收，切忌加上「ㄍㄜ」的額外音節。",
			zh_cn: "词尾 /g/（如 big, dog）要拉长前面的元音并轻收，切忌加上“哥”的额外音节。",
			en: "Stretch the vowel before word-final /g/ and never add an extra 'uh' (big ≠ big-uh).",
		},
	},
	PhonemeArticulation {
		arpabet: "HH",
		ipa: "h",
		place: ArticulationPlace::Glottal,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.42,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.64),
			tongue_blade: (0.42, 0.58),
			tongue_body: (0.60, 0.56),
			tongue_root: (0.82, 0.72),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Glottal,
			hotspot: (0.90, 0.78),
		},
		pose_end: None,
		example_word: "help",
		place_label: CUE_GLOTTAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭完全放鬆不阻擋口腔，提前擺好下一個母音的位置。",
			zh_cn: "舌头完全放松不阻挡口腔，提前摆好下一个元音的位置。",
			en: "Keep the oral tract open and pre-shape the tongue for the next vowel.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "口型自然微開，跟隨後續母音形狀。",
			zh_cn: "口型自然微张，跟随后续元音形状。",
			en: "Relax lips and jaw to match the upcoming vowel.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲聲門輕送氣：像哈氣般從喉頭柔順吐出，不刮喉。",
			zh_cn: "清声门轻送气：像哈气般从喉头柔顺吐出，不刮喉。",
			en: "Gentle voiceless breath directly from the glottis.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英文 /h/ 比中文「ㄏ」更輕柔，不要用舌根摩擦軟顎發出粗重刮喉聲。",
			zh_cn: "英文 /h/ 比中文“h”更轻柔，不要用舌根摩擦软腭发出粗重刮喉声。",
			en: "Keep /h/ soft and breathy—do not scrape the soft palate like Mandarin 'h'.",
		},
	},
	PhonemeArticulation {
		arpabet: "IH",
		ipa: "ɪ",
		place: ArticulationPlace::FrontVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.30,
			lip_round: 0.05,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.22, 0.56),
			tongue_blade: (0.36, 0.40),
			tongue_body: (0.50, 0.36),
			tongue_root: (0.72, 0.60),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.38),
		},
		pose_end: None,
		example_word: "sit",
		place_label: CUE_FRONT_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌前部微抬但保持鬆弛，高度與位置比 /iː/ 略低略後。",
			zh_cn: "舌前部微抬但保持松弛，高度与位置比 /iː/ 略低略后。",
			en: "Hold the front tongue mid-high and relaxed—lower and looser than IY.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇完全放鬆不要向兩旁拉微笑，下巴微放低。",
			zh_cn: "嘴唇完全放松不要向两旁拉微笑，下巴微放下。",
			en: "Keep lips relaxed without smiling, jaw slightly looser than IY.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，短促鬆弛的鬆母音。",
			zh_cn: "声带振动，短促松弛的松元音。",
			en: "Short, lax voiced front vowel.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "ship /ɪ/ 與 sheep /iː/ 不只是長短差！發 /ɪ/ 時嘴角千萬不要用力拉開，舌頭要放鬆微降。",
			zh_cn: "ship /ɪ/ 与 sheep /iː/ 不只是长短差！发 /ɪ/ 时嘴角千万别用力拉开，舌头要放松微降。",
			en: "Not just shorter than IY: relax the lips and lower the tongue slightly (ship vs. sheep).",
		},
	},
	PhonemeArticulation {
		arpabet: "IY",
		ipa: "iː",
		place: ArticulationPlace::FrontVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.18,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.20, 0.52),
			tongue_blade: (0.34, 0.32),
			tongue_body: (0.46, 0.26),
			tongue_root: (0.68, 0.54),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.42, 0.28),
		},
		pose_end: None,
		example_word: "see",
		place_label: CUE_FRONT_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌前部高高拱起靠近硬顎，舌頭肌肉緊繃有張力。",
			zh_cn: "舌前部高高拱起靠近硬腭，舌头肌肉紧绷有张力。",
			en: "Arch the front of the tongue high and tense close to the hard palate.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴角向兩側拉開呈微笑狀，下巴只微開一條縫。",
			zh_cn: "嘴角向两侧拉开呈微笑状，下巴只微开一条缝。",
			en: "Spread the lips into a tight smile with a nearly closed jaw.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，音色明亮飽滿且可自然延展。",
			zh_cn: "声带振动，音色明亮饱满且可自然延展。",
			en: "Tense, bright, sustained voiced front vowel.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 sheep/leave 時舌面要夠高、嘴角拉緊，與鬆弛的 ship/live 拉開明顯對比。",
			zh_cn: "发 sheep/leave 时舌面要够高、嘴角拉紧，与松弛的 ship/live 拉开明显对比。",
			en: "Keep the tongue high and lips spread so sheep/leave stand apart from ship/live.",
		},
	},
	PhonemeArticulation {
		arpabet: "JH",
		ipa: "dʒ",
		place: ArticulationPlace::Postalveolar,
		manner: ArticulationManner::Affricate,
		pose_start: ArticulatoryPose {
			jaw_open: 0.16,
			lip_round: 0.55,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.28, 0.24),
			tongue_blade: (0.40, 0.26),
			tongue_body: (0.58, 0.40),
			tongue_root: (0.76, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Burst,
			hotspot: (0.32, 0.25),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.18,
			lip_round: 0.64,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.34, 0.30),
			tongue_blade: (0.43, 0.26),
			tongue_body: (0.58, 0.40),
			tongue_root: (0.76, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Frication,
			hotspot: (0.36, 0.28),
		}),
		example_word: "job",
		place_label: CUE_POSTALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌葉先頂住齒齦後方阻氣，接著微鬆讓有聲氣流摩擦而出。",
			zh_cn: "舌叶先顶住齿龈后方阻气，接着微松让浊气流摩擦而出。",
			en: "Seal the tongue blade behind the alveolar ridge, then release into /ʒ/ frication.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇明顯向前撮圓，上下齒接近。",
			zh_cn: "双唇明显向前撮圆，上下齿接近。",
			en: "Round and protrude the lips with teeth close together.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲塞擦音：爆破與摩擦階段聲帶皆持續振動。",
			zh_cn: "浊塞擦音：爆破与摩擦阶段声带均持续振动。",
			en: "Voiced stop burst gliding immediately into voiced postalveolar frication.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /dʒ/（如 orange, page）保持聲帶振動與圓唇，收尾輕放別加上「居」。",
			zh_cn: "词尾 /dʒ/（如 orange, page）保持声带振动与圆唇，收尾轻放别加上“居”。",
			en: "Keep voice on and lips rounded at word endings without adding a vowel (page, job).",
		},
	},
	PhonemeArticulation {
		arpabet: "K",
		ipa: "k",
		place: ArticulationPlace::Velar,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.26,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.64),
			tongue_blade: (0.46, 0.52),
			tongue_body: (0.74, 0.24),
			tongue_root: (0.84, 0.48),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Burst,
			hotspot: (0.74, 0.24),
		},
		pose_end: None,
		example_word: "key",
		place_label: CUE_VELAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部向上緊壓軟顎完全封口，再乾脆放開爆破。",
			zh_cn: "舌后部向上紧压软腭完全封口，再干脆放开爆破。",
			en: "Press the back of the tongue firmly against the soft palate, then release sharply.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇放鬆，下巴微開。",
			zh_cn: "嘴唇放松，下巴微张。",
			en: "Keep lips relaxed with a slightly open jaw.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲軟顎爆破音：字首送氣明顯，聲帶不振動。",
			zh_cn: "清软腭爆破音：词首送气明显，声带不振动。",
			en: "Voiceless velar burst with crisp aspiration in stressed onsets.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發字尾 /k/（如 tech, back）只需短促清脆吐氣或停頓，切忌多念成「克」。",
			zh_cn: "发词尾 /k/（如 tech, back）只需短促清脆吐气或停顿，切忌多念成“克”。",
			en: "Release word-final /k/ lightly without an extra vowel (tech, back).",
		},
	},
	PhonemeArticulation {
		arpabet: "L",
		ipa: "l",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Lateral,
		pose_start: ArticulatoryPose {
			jaw_open: 0.28,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.24),
			tongue_blade: (0.38, 0.42),
			tongue_body: (0.62, 0.54),
			tongue_root: (0.78, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Lateral,
			hotspot: (0.25, 0.26),
		},
		pose_end: None,
		example_word: "light",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖穩穩抵住上齒齦，舌頭兩側自然垂下讓氣流從旁通過。",
			zh_cn: "舌尖稳稳抵住上齿龈，舌头两侧自然垂下让气流从旁通过。",
			en: "Press the tongue tip onto the alveolar ridge while letting air flow past both sides.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇保持放鬆不要圓唇，下巴微開。",
			zh_cn: "嘴唇保持放松不要圆唇，下巴微张。",
			en: "Keep lips relaxed and unrounded with a gently open jaw.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲邊音：聲帶持續振動，氣流從舌緣兩側滑出。",
			zh_cn: "浊边音：声带持续振动，气流从舌缘两侧滑出。",
			en: "Continuous voiced lateral airflow around the sides of the tongue.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾暗 L（如 feel, call）舌尖仍要往上碰齒齦、舌根微抬，不要發成「歐」或省略不念。",
			zh_cn: "词尾暗 L（如 feel, call）舌尖仍要往上碰齿龈、舌根微抬，不要发成“欧”或吞掉。",
			en: "For word-final dark L (feel, call), lift the tongue back while touching the ridge—don't turn it into /oʊ/.",
		},
	},
	PhonemeArticulation {
		arpabet: "M",
		ipa: "m",
		place: ArticulationPlace::Bilabial,
		manner: ArticulationManner::Nasal,
		pose_start: ArticulatoryPose {
			jaw_open: 0.08,
			lip_round: 0.0,
			lip_close: 1.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.62),
			tongue_blade: (0.40, 0.56),
			tongue_body: (0.58, 0.54),
			tongue_root: (0.76, 0.68),
			tongue_curl: 0.0,
			velum_open: 1.0,
			voiced: true,
			airflow: AirflowKind::Nasal,
			hotspot: (0.08, 0.48),
		},
		pose_end: None,
		example_word: "more",
		place_label: CUE_BILABIAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭完全放鬆，軟顎下降打開鼻腔通道。",
			zh_cn: "舌头完全放松，软腭下降打开鼻腔通道。",
			en: "Keep the tongue relaxed while lowering the velum for nasal resonance.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "上下唇輕柔但完整地合攏封住口腔。",
			zh_cn: "上下唇轻柔但完整地合拢封住口腔。",
			en: "Close both lips completely together.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲鼻音：氣流與振動全部經由鼻腔送出。",
			zh_cn: "浊鼻音：气流与振动全部经由鼻腔送出。",
			en: "Voiced nasal hum exiting smoothly through the nose.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /m/（如 time, same）務必把雙唇確實閉合，否則聽起來會混成 /n/。",
			zh_cn: "词尾 /m/（如 time, same）务必把双唇确实闭合，否则听起来会混成 /n/。",
			en: "Close both lips fully on final /m/ so time/same never blur into /n/.",
		},
	},
	PhonemeArticulation {
		arpabet: "N",
		ipa: "n",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Nasal,
		pose_start: ArticulatoryPose {
			jaw_open: 0.20,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.24),
			tongue_blade: (0.38, 0.36),
			tongue_body: (0.56, 0.48),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 1.0,
			voiced: true,
			airflow: AirflowKind::Nasal,
			hotspot: (0.24, 0.25),
		},
		pose_end: None,
		example_word: "name",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖緊貼上齒齦封住口腔通道，軟顎打開。",
			zh_cn: "舌尖紧贴上齿龈封住口腔通道，软腭打开。",
			en: "Seal the tongue tip against the alveolar ridge with the velum lowered.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇自然微開不閉唇。",
			zh_cn: "嘴唇自然微张不闭唇。",
			en: "Keep lips relaxed and slightly parted.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲齒齦鼻音：聲帶振動並從鼻腔共鳴。",
			zh_cn: "浊齿龈鼻音：声带振动并从鼻腔共鸣。",
			en: "Voiced alveolar nasal resonance through the nose.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /n/（如 ten, line）舌尖要確實碰上齒齦，別偷懶只用鼻化母音帶過。",
			zh_cn: "词尾 /n/（如 ten, line）舌尖要确实碰上齿龈，别只用鼻化元音带过。",
			en: "Touch the alveolar ridge cleanly on final /n/ instead of only nasalizing the vowel.",
		},
	},
	PhonemeArticulation {
		arpabet: "NG",
		ipa: "ŋ",
		place: ArticulationPlace::Velar,
		manner: ArticulationManner::Nasal,
		pose_start: ArticulatoryPose {
			jaw_open: 0.28,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.64),
			tongue_blade: (0.46, 0.52),
			tongue_body: (0.74, 0.24),
			tongue_root: (0.84, 0.48),
			tongue_curl: 0.0,
			velum_open: 1.0,
			voiced: true,
			airflow: AirflowKind::Nasal,
			hotspot: (0.74, 0.24),
		},
		pose_end: None,
		example_word: "sing",
		place_label: CUE_VELAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖放低停在下齒後，舌後部上抬緊貼軟顎並打開鼻腔。",
			zh_cn: "舌尖放低停在下齿后，舌后部上抬紧贴软腭并打开鼻腔。",
			en: "Keep the tongue tip down while sealing the back of the tongue against the soft palate.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇微張放鬆，下巴自然微降。",
			zh_cn: "嘴唇微张放松，下巴自然微降。",
			en: "Keep lips and jaw relaxed and slightly open.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲軟顎鼻音：共鳴渾厚從鼻腔送出。",
			zh_cn: "浊软腭鼻音：共鸣浑厚从鼻腔送出。",
			en: "Deep voiced nasal resonance routed through the nose.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "sing /ŋ/ 與 sin /n/ 的差異在於舌尖不動、改用舌後部貼軟顎，且字尾別額外爆破出硬 /g/。",
			zh_cn: "sing /ŋ/ 与 sin /n/ 的差异在于舌尖不动、改用舌后部贴软腭，且词尾别额外爆出硬 /g/。",
			en: "Keep the tip down to distinguish sing from sin, and avoid releasing a hard /g/ at the end.",
		},
	},
	PhonemeArticulation {
		arpabet: "OW",
		ipa: "oʊ",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Diphthong,
		pose_start: ArticulatoryPose {
			jaw_open: 0.46,
			lip_round: 0.66,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.28, 0.66),
			tongue_blade: (0.48, 0.54),
			tongue_body: (0.72, 0.46),
			tongue_root: (0.82, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.70, 0.46),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.22,
			lip_round: 0.94,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.62),
			tongue_blade: (0.50, 0.46),
			tongue_body: (0.74, 0.30),
			tongue_root: (0.84, 0.54),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.72, 0.32),
		}),
		example_word: "go",
		place_label: CUE_DIPHTHONG,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部從中後位平滑向上抬升至高後位 /ʊ/。",
			zh_cn: "舌后部从中后位平滑向上抬升至高后位 /ʊ/。",
			en: "Raise the back of the tongue smoothly from mid-back toward high-back /ʊ/.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇從中等圓唇進一步收小向前嘟圓，像吹口哨般收尾。",
			zh_cn: "双唇从中等圆唇进一步收小向前嘟圆，像吹口哨般收尾。",
			en: "Start rounded and tighten into a small, protruding circle by the end.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "全程聲帶振動，氣流圓潤連貫滑動。",
			zh_cn: "全程声带振动，气流圆润连贯滑动。",
			en: "Continuous voiced back-rounded glide.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "美式 go/know 是雙母音 /oʊ/，尾音務必多收圓嘴唇，不要只念單平的「喔」。",
			zh_cn: "美式 go/know 是双元音 /oʊ/，尾音务必多收圆嘴唇，不要只念单平的“喔”。",
			en: "Tighten the lip circle at the end so go/know glide cleanly instead of staying flat.",
		},
	},
	PhonemeArticulation {
		arpabet: "OY",
		ipa: "ɔɪ",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Diphthong,
		pose_start: ArticulatoryPose {
			jaw_open: 0.58,
			lip_round: 0.72,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.70),
			tongue_blade: (0.50, 0.62),
			tongue_body: (0.72, 0.54),
			tongue_root: (0.84, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.70, 0.54),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.26,
			lip_round: 0.08,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.20, 0.54),
			tongue_blade: (0.35, 0.36),
			tongue_body: (0.48, 0.32),
			tongue_root: (0.70, 0.58),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.34),
		}),
		example_word: "voice",
		place_label: CUE_DIPHTHONG,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身從後中低位 /ɔ/ 大幅向前上方滑至高前位 /ɪ/。",
			zh_cn: "舌身从后中低位 /ɔ/ 大幅向前上方滑至高前位 /ɪ/。",
			en: "Sweep the tongue forward and up from back /ɔ/ to high-front /ɪ/.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇由明顯圓唇平順展開成自然微微笑型。",
			zh_cn: "嘴唇由明显圆唇平顺展开成自然微展型。",
			en: "Unround the lips smoothly from a round oval to a relaxed spread.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "全程聲帶振動，前後音色轉換鮮明流暢。",
			zh_cn: "全程声带振动，前后音色转换鲜明流畅。",
			en: "Continuous voiced glide from rounded back to spread front.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 voice/point 時開頭嘴唇要先確實收圓，再放鬆展開滑向 /ɪ/。",
			zh_cn: "发 voice/point 时开头嘴唇要先确实收圆，再放松展开滑向 /ɪ/。",
			en: "Start with clear lip rounding before unrounding smoothly into /ɪ/ (voice, point).",
		},
	},
	PhonemeArticulation {
		arpabet: "P",
		ipa: "p",
		place: ArticulationPlace::Bilabial,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.10,
			lip_round: 0.0,
			lip_close: 1.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.62),
			tongue_blade: (0.40, 0.56),
			tongue_body: (0.58, 0.54),
			tongue_root: (0.76, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Burst,
			hotspot: (0.08, 0.48),
		},
		pose_end: None,
		example_word: "plan",
		place_label: CUE_BILABIAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭自然放鬆，不影響雙唇閉合。",
			zh_cn: "舌头自然放松，不影响双唇闭合。",
			en: "Keep the tongue relaxed in a neutral resting posture.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "上下唇緊閉蓄氣後俐落爆開。",
			zh_cn: "上下唇紧闭蓄气后利落爆开。",
			en: "Press both lips firmly together, then pop open briskly.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲爆破音：重音字首有清楚送氣，聲帶不振動。",
			zh_cn: "清爆破音：重音词首有清楚送气，声带不振动。",
			en: "Voiceless bilabial burst with a clear puff of air in stressed onsets.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /p/（如 stop, keep）輕閉釋氣即可，不要多加一個「ㄆㄜ」音節。",
			zh_cn: "词尾 /p/（如 stop, keep）轻闭释气即可，不要多加一个“泼”音节。",
			en: "Keep word-final /p/ crisp or unreleased—never add a trailing schwa (stop, keep).",
		},
	},
	PhonemeArticulation {
		arpabet: "R",
		ipa: "ɹ",
		place: ArticulationPlace::Postalveolar,
		manner: ArticulationManner::Approximant,
		pose_start: ArticulatoryPose {
			jaw_open: 0.30,
			lip_round: 0.55,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.38, 0.34),
			tongue_blade: (0.46, 0.38),
			tongue_body: (0.64, 0.44),
			tongue_root: (0.80, 0.60),
			tongue_curl: 0.90,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.40, 0.34),
		},
		pose_end: None,
		example_word: "right",
		place_label: CUE_POSTALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖向後上方微捲懸空，絕對不碰上齒齦或上顎，舌身後縮收緊。",
			zh_cn: "舌尖向后上方微卷悬空，绝对不碰上齿龈或上腭，舌身后缩收紧。",
			en: "Curl or bunch the tongue back in mid-air without touching the alveolar ridge.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇明顯向前微圓（尤其字首 R），下巴適中放鬆。",
			zh_cn: "双唇明显向前微圆（尤其词首 R），下巴适中放松。",
			en: "Protrude and lightly round the lips, especially in word-initial position.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲近音：聲帶振動、氣流順暢流過懸空舌面無摩擦雜音。",
			zh_cn: "浊近音：声带振动、气流顺畅流过悬空舌面无摩擦杂音。",
			en: "Smooth voiced approximant airflow with no friction.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "區分 right /ɹ/ 與 light /l/：發 R 時舌尖絕不碰上顎、嘴唇微嘟，別帶出中文「ㄖ」的擦音。",
			zh_cn: "区分 right /ɹ/ 与 light /l/：发 R 时舌尖绝不碰上腭、嘴唇微嘟，别带出中文“r”的擦音。",
			en: "Never touch the roof like /l/ and avoid Mandarin 'r' friction; keep the tip suspended and lips rounded.",
		},
	},
	PhonemeArticulation {
		arpabet: "S",
		ipa: "s",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.14,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.30),
			tongue_blade: (0.36, 0.34),
			tongue_body: (0.56, 0.48),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Frication,
			hotspot: (0.24, 0.30),
		},
		pose_end: None,
		example_word: "say",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖靠近上齒齦但留出極窄氣道，中央微凹引導氣流集中。",
			zh_cn: "舌尖靠近上齿龈但留出极窄气道，中央微凹引导气流集中。",
			en: "Hold the tongue tip close to the alveolar ridge with a narrow central groove.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "上下齒幾乎合攏，嘴角微展不圓唇。",
			zh_cn: "上下齿几乎合拢，嘴角微展不圆唇。",
			en: "Bring the teeth close together with unrounded, slightly spread lips.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲高頻嘶音：清脆集中送氣，聲帶不振動。",
			zh_cn: "清高频嘶音：清脆集中送气，声带不振动。",
			en: "Crisp, focused voiceless alveolar hissing airflow.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "舌尖保持在牙齒後方不要伸出牙縫，才不會和 /θ/（think vs. sink）混淆。",
			zh_cn: "舌尖保持在牙齿后方不要伸出牙缝，才不会和 /θ/（think vs. sink）混淆。",
			en: "Keep the tongue tip behind the teeth so /s/ stays clearly distinct from dental /θ/.",
		},
	},
	PhonemeArticulation {
		arpabet: "SH",
		ipa: "ʃ",
		place: ArticulationPlace::Postalveolar,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.18,
			lip_round: 0.62,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.33, 0.30),
			tongue_blade: (0.42, 0.26),
			tongue_body: (0.58, 0.40),
			tongue_root: (0.76, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Frication,
			hotspot: (0.36, 0.28),
		},
		pose_end: None,
		example_word: "ship",
		place_label: CUE_POSTALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌葉寬廣抬向齒齦後方與硬顎前緣，留出比 /s/ 寬的扁縫。",
			zh_cn: "舌叶宽广抬向齿龈后方与硬腭前缘，留出比 /s/ 宽的扁缝。",
			en: "Raise the tongue blade broadly toward the postalveolar area behind the ridge.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇明顯向前撮圓，上下齒接近。",
			zh_cn: "双唇明显向前撮圆，上下齿接近。",
			en: "Round and protrude the lips with teeth nearly closed.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲寬頻摩擦音：氣流柔和寬厚，聲帶不振動。",
			zh_cn: "清宽频摩擦音：气流柔和宽厚，声带不振动。",
			en: "Broad, hushed voiceless postalveolar frication.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 ship/sure 時嘴唇要向前圓起來，音色會比中文「ㄒ」更低沉、比「ㄕ」不捲舌。",
			zh_cn: "发 ship/sure 时嘴唇要向前圆起来，音色比中文“x”更低沉、比“sh”不卷舌。",
			en: "Protrude the lips and use the tongue blade rather than curling the tip back.",
		},
	},
	PhonemeArticulation {
		arpabet: "T",
		ipa: "t",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.20,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.24),
			tongue_blade: (0.38, 0.36),
			tongue_body: (0.56, 0.48),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Burst,
			hotspot: (0.24, 0.25),
		},
		pose_end: None,
		example_word: "time",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖乾淨俐落地頂住上齒齦隆起處，蓄壓後瞬間放開。",
			zh_cn: "舌尖干脆利落地顶住上齿龈隆起处，蓄压后瞬间放开。",
			en: "Press the tongue tip cleanly against the alveolar ridge and release briskly.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇自然微張，不需用力。",
			zh_cn: "嘴唇自然微张，不需用力。",
			en: "Keep lips relaxed and jaw slightly open.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲齒齦爆破音：重音字首送氣俐落，聲帶不振動。",
			zh_cn: "清齿龈爆破音：重音词首送气利落，声带不振动。",
			en: "Crisp voiceless alveolar burst with aspiration in stressed onsets.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 /t/（如 wait, cat）輕放或微止氣即可，切忌加重念成「特」。",
			zh_cn: "词尾 /t/（如 wait, cat）轻放或微止气即可，切忌加重念成“特”。",
			en: "Release final /t/ lightly without adding an extra vowel (wait, cat).",
		},
	},
	PhonemeArticulation {
		arpabet: "TH",
		ipa: "θ",
		place: ArticulationPlace::Dental,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.22,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.08, 0.36),
			tongue_blade: (0.24, 0.40),
			tongue_body: (0.48, 0.48),
			tongue_root: (0.72, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Frication,
			hotspot: (0.12, 0.36),
		},
		pose_end: None,
		example_word: "think",
		place_label: CUE_DENTAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖輕輕伸出微露於上下門牙之間，輕貼上門牙邊緣。",
			zh_cn: "舌尖轻轻伸出微露于上下门牙之间，轻贴上门牙边缘。",
			en: "Let the tongue tip peek gently past the upper teeth with light contact.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇放鬆微張，上下牙輕靠但不咬緊舌頭。",
			zh_cn: "嘴唇放松微张，上下牙轻靠但不咬紧舌头。",
			en: "Keep lips relaxed and avoid biting down on the tongue.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲摩擦音：氣流從舌尖與上牙縫柔和吹出，喉嚨不振動。",
			zh_cn: "清摩擦音：气流从舌尖与上牙缝柔和吹出，喉咙不振动。",
			en: "Soft, continuous voiceless airflow slipping between tongue tip and upper teeth.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "別把 think 發成 sink 或 tink！舌尖一定要輕露齒間並持續吹氣，避免變成 /s/ 或 /t/。",
			zh_cn: "别把 think 发成 sink 或 tink！舌尖一定要轻露齿间并持续吹气，避免变成 /s/ 或 /t/。",
			en: "Never replace /θ/ with /s/ or /t/ (think ≠ sink): peek the tip out and blow softly.",
		},
	},
	PhonemeArticulation {
		arpabet: "UH",
		ipa: "ʊ",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.34,
			lip_round: 0.58,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.28, 0.64),
			tongue_blade: (0.48, 0.50),
			tongue_body: (0.70, 0.38),
			tongue_root: (0.82, 0.58),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.68, 0.40),
		},
		pose_end: None,
		example_word: "book",
		place_label: CUE_BACK_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部放鬆微抬至中高位，比 /uː/ 略低且不緊繃。",
			zh_cn: "舌后部放松微抬至中高位，比 /uː/ 略低且不紧绷。",
			en: "Keep the back of the tongue mid-high and relaxed—lower and looser than UW.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇只做自然微圓、不要用力嘟緊，下巴略放低。",
			zh_cn: "双唇只做自然微圆、不要用力嘟紧，下巴略放下。",
			en: "Lightly round the lips without pouting tightly, jaw slightly looser.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，短促柔和的後鬆母音。",
			zh_cn: "声带振动，短促柔和的后松元音。",
			en: "Short, relaxed voiced back vowel.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "區分 full /ʊ/ 與 fool /uː/：發 book/good 時嘴唇放鬆微圓就好，別緊撮成「嗚」。",
			zh_cn: "区分 full /ʊ/ 与 fool /uː/：发 book/good 时嘴唇放松微圆就好，别紧撮成“乌”。",
			en: "Keep lips relaxed rather than tightly pouted so full/book stay distinct from fool.",
		},
	},
	PhonemeArticulation {
		arpabet: "UW",
		ipa: "uː",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.20,
			lip_round: 0.96,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.62),
			tongue_blade: (0.50, 0.46),
			tongue_body: (0.74, 0.28),
			tongue_root: (0.84, 0.52),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.72, 0.30),
		},
		pose_end: None,
		example_word: "food",
		place_label: CUE_BACK_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部高高抬向軟顎，舌體緊繃向後收。",
			zh_cn: "舌后部高高抬向软腭，舌体紧绷向后收。",
			en: "Raise the back of the tongue high and tense toward the soft palate.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇緊緊收成小圓孔並向前突出，下巴微閉。",
			zh_cn: "双唇紧紧收成小圆孔并向前突出，下巴微闭。",
			en: "Pout and round the lips into a tight, small circle.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶持續振動，共鳴集中圓潤。",
			zh_cn: "声带持续振动，共鸣集中圆润。",
			en: "Sustained, tense voiced high-back resonance.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 food/blue 時雙唇要收得夠圓夠緊，與鬆弛的 foot/book 清楚區隔。",
			zh_cn: "发 food/blue 时双唇要收得够圆够紧，与松弛的 foot/book 清楚区隔。",
			en: "Round the lips tightly and sustain slightly longer than UH (food vs. foot).",
		},
	},
	PhonemeArticulation {
		arpabet: "V",
		ipa: "v",
		place: ArticulationPlace::Labiodental,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.14,
			lip_round: 0.0,
			lip_close: 0.35,
			lower_lip_to_teeth: 1.0,
			tongue_tip: (0.24, 0.62),
			tongue_blade: (0.40, 0.56),
			tongue_body: (0.58, 0.54),
			tongue_root: (0.76, 0.68),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Frication,
			hotspot: (0.14, 0.42),
		},
		pose_end: None,
		example_word: "very",
		place_label: CUE_LABIODENTAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭自然平放口內，將注意力放在下唇與上門牙的接觸。",
			zh_cn: "舌头自然平放口内，将注意力放在下唇与上门牙的接触。",
			en: "Keep the tongue relaxed while focusing contact at the lip and upper teeth.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "上門牙輕輕壓在下唇內緣，絕對不要雙唇撮圓。",
			zh_cn: "上门牙轻轻压在下唇内缘，绝对不要双唇撮圆。",
			en: "Rest the upper incisors gently on the lower lip—never round both lips.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲唇齒摩擦音：喉部明顯振動，下唇會感到麻麻的氣流震動。",
			zh_cn: "浊唇齿摩擦音：喉部明显振动，下唇会感到麻麻的气流震动。",
			en: "Voiced buzzing friction between upper teeth and lower lip.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "別把 very 發成 wery！中文沒有 /v/，發音前一定要先用上牙輕咬下唇再振動聲帶。",
			zh_cn: "别把 very 发成 wery！中文没有 /v/，发音前一定要先用上牙轻触下唇再振动声带。",
			en: "Never swap /v/ for /w/ (very ≠ wery): touch upper teeth to lower lip with voice on.",
		},
	},
	PhonemeArticulation {
		arpabet: "W",
		ipa: "w",
		place: ArticulationPlace::Bilabial,
		manner: ArticulationManner::Approximant,
		pose_start: ArticulatoryPose {
			jaw_open: 0.18,
			lip_round: 0.95,
			lip_close: 0.15,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.62),
			tongue_blade: (0.50, 0.46),
			tongue_body: (0.74, 0.30),
			tongue_root: (0.84, 0.54),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.08, 0.46),
		},
		pose_end: None,
		example_word: "week",
		place_label: CUE_BILABIAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部抬向軟顎（類似 /uː/），接著迅速滑開進入下一個母音。",
			zh_cn: "舌后部抬向软腭（类似 /uː/），接着迅速滑开进入下一个元音。",
			en: "Raise the back of the tongue high as for /uː/, then glide cleanly into the vowel.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇緊緊向前撮成小圓孔，上牙完全不碰下唇。",
			zh_cn: "双唇紧紧向前撮成小圆孔，上牙完全不碰下唇。",
			en: "Tightly round and protrude both lips with zero teeth-to-lip contact.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲半母音滑音：聲帶振動、氣流流暢無摩擦。",
			zh_cn: "浊半元音滑音：声带振动、气流流畅无摩擦。",
			en: "Smooth voiced labiovelar glide with no friction.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 week/work 時先把雙唇嘟成小圓再彈開，確認上牙沒有碰到下唇（避免混成 /v/）。",
			zh_cn: "发 week/work 时先把双唇嘟成小圆再弹开，确认上牙没有碰到下唇（避免混成 /v/）。",
			en: "Start with tight lip rounding and no tooth contact so week/west stay distinct from /v/.",
		},
	},
	PhonemeArticulation {
		arpabet: "Y",
		ipa: "j",
		place: ArticulationPlace::Palatal,
		manner: ArticulationManner::Approximant,
		pose_start: ArticulatoryPose {
			jaw_open: 0.20,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.22, 0.54),
			tongue_blade: (0.36, 0.34),
			tongue_body: (0.50, 0.24),
			tongue_root: (0.72, 0.56),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.48, 0.25),
		},
		pose_end: None,
		example_word: "yes",
		place_label: CUE_PALATAL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌面中部高抬貼近硬顎形成窄道，隨即迅速滑向後接母音。",
			zh_cn: "舌面中部高抬贴近硬腭形成窄道，随即迅速滑向后接元音。",
			en: "Lift the middle of the tongue close to the hard palate, then glide quickly into the vowel.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴角微展、下巴接近閉合。",
			zh_cn: "嘴角微展、下巴接近闭合。",
			en: "Spread the lips lightly with a narrow jaw opening.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲硬顎滑音：聲帶振動、氣流順暢不產生擦音。",
			zh_cn: "浊硬腭滑音：声带振动、气流顺畅不产生擦音。",
			en: "Smooth voiced palatal glide without friction.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 year/yes 時先將舌面抬高做出明確滑音，別直接跳進母音而聽起來像 ear。",
			zh_cn: "发 year/yes 时先将舌面抬高做出明确滑音，别直接跳进元音而听起来像 ear。",
			en: "Make a clear high-palatal glide at the start so year does not merge into ear.",
		},
	},
	PhonemeArticulation {
		arpabet: "Z",
		ipa: "z",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.14,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.30),
			tongue_blade: (0.36, 0.34),
			tongue_body: (0.56, 0.48),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Frication,
			hotspot: (0.24, 0.30),
		},
		pose_end: None,
		example_word: "zero",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌位與 /s/ 相同，舌尖靠近上齒齦留出細縫但不伸出牙外。",
			zh_cn: "舌位与 /s/ 相同，舌尖靠近上齿龈留出细缝但不伸出牙外。",
			en: "Use the same alveolar groove as /s/, keeping the tip behind the teeth.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "上下齒接近，嘴角放鬆微展。",
			zh_cn: "上下齿接近，嘴角放松微展。",
			en: "Keep teeth close and lips relaxed and unrounded.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲齒齦摩擦音：喉嚨持續發出嗡嗡振動聲。",
			zh_cn: "浊齿龈摩擦音：喉咙持续发出嗡嗡振动声。",
			en: "Continuous voiced alveolar buzzing frication.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "複數與動詞字尾（如 days, is, plays）多發有聲 /z/，記得打開聲帶振動並微微拉長前母音。",
			zh_cn: "复数与动词词尾（如 days, is, plays）多发浊音 /z/，记得打开声带振动并微拉长前元音。",
			en: "Turn voice on for voiced endings (is, days, plays) instead of devoicing to /s/.",
		},
	},
	PhonemeArticulation {
		arpabet: "ZH",
		ipa: "ʒ",
		place: ArticulationPlace::Postalveolar,
		manner: ArticulationManner::Fricative,
		pose_start: ArticulatoryPose {
			jaw_open: 0.18,
			lip_round: 0.62,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.33, 0.30),
			tongue_blade: (0.42, 0.26),
			tongue_body: (0.58, 0.40),
			tongue_root: (0.76, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::Frication,
			hotspot: (0.36, 0.28),
		},
		pose_end: None,
		example_word: "measure",
		place_label: CUE_POSTALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌葉寬廣抬向齒齦後方，位置與 /ʃ/ 相同但不貼死。",
			zh_cn: "舌叶宽广抬向齿龈后方，位置与 /ʃ/ 相同但不贴死。",
			en: "Hold the tongue blade in the same postalveolar posture as /ʃ/ without blocking airflow.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇向前微圓，上下齒接近。",
			zh_cn: "双唇向前微圆，上下齿接近。",
			en: "Protrude and round the lips with teeth nearly closed.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲寬頻摩擦音：像 /ʃ/ 加上聲帶低沉振動。",
			zh_cn: "浊宽频摩擦音：像 /ʃ/ 加上声带低沉振动。",
			en: "Voiced counterpart of /ʃ/ with continuous soft buzzing frication.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "發 measure/usually 時氣流要連續平順，不要在開頭加上 /d/ 的阻斷變成 /dʒ/。",
			zh_cn: "发 measure/usually 时气流要连续平顺，不要在开头加上 /d/ 的阻断变成 /dʒ/。",
			en: "Keep airflow continuous without an initial stop so measure doesn't turn into /dʒ/.",
		},
	},
	PhonemeArticulation {
		arpabet: "AH0",
		ipa: "ə",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.38,
			lip_round: 0.08,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.60),
			tongue_blade: (0.42, 0.54),
			tongue_body: (0.58, 0.52),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.52),
		},
		pose_end: None,
		example_word: "about",
		place_label: CUE_CENTRAL_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭完全處於最自然放鬆的中央位置，不費任何力氣。",
			zh_cn: "舌头完全处于最自然放松的中央位置，不费任何力气。",
			en: "Leave the tongue completely relaxed in the dead center of the mouth.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇與下巴自然微張，幅度小且輕鬆。",
			zh_cn: "嘴唇与下巴自然微张，幅度小且轻松。",
			en: "Keep lips and jaw effortless and barely open.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "極短促、輕聲的有聲弱化央母音。",
			zh_cn: "极短促、轻声的浊弱化央元音。",
			en: "Very brief, unstressed, relaxed voiced schwa.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "非重音音節（如 about, support）要輕快弱化成 /ə/，英文節奏才不會每個字都念得一樣重。",
			zh_cn: "非重音音节（如 about, support）要轻快弱化成 /ə/，英文节奏才不会每个音节一样重。",
			en: "Reduce unstressed syllables quickly to schwa (about, support) for natural English rhythm.",
		},
	},
	PhonemeArticulation {
		arpabet: "ER0",
		ipa: "ɚ",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.32,
			lip_round: 0.28,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.34, 0.44),
			tongue_blade: (0.46, 0.46),
			tongue_body: (0.60, 0.48),
			tongue_root: (0.78, 0.64),
			tongue_curl: 0.68,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.46, 0.46),
		},
		pose_end: None,
		example_word: "better",
		place_label: CUE_CENTRAL_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭放鬆置中再輕微後收上捲，比強捲舌 /ɝ/ 柔和。",
			zh_cn: "舌头放松置中再轻微后收上卷，比强卷舌 /ɝ/ 柔和。",
			en: "Relax the tongue centrally with a lighter backward curl than stressed ER.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇微鬆微圓，下巴幅度小。",
			zh_cn: "嘴唇微松微圆，下巴幅度小。",
			en: "Slightly rounded, relaxed lips with a small jaw opening.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "輕快有聲弱化捲舌央母音。",
			zh_cn: "轻快浊弱化卷舌央元音。",
			en: "Quick, unstressed voiced r-colored schwa.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "字尾 -er/-or（如 better, doctor）要短促輕滑過捲舌央母音，不要拉長重讀。",
			zh_cn: "词尾 -er/-or（如 better, doctor）要短促轻滑过卷舌央元音，不要拉长重读。",
			en: "Keep unstressed -er/-or endings quick and light (better, doctor) without over-stressing.",
		},
	},
];

pub const BRITISH_RP_OVERRIDES: &[PhonemeArticulation] = &[
	PhonemeArticulation {
		arpabet: "OW",
		ipa: "əʊ",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Diphthong,
		pose_start: ArticulatoryPose {
			jaw_open: 0.40,
			lip_round: 0.10,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.60),
			tongue_blade: (0.42, 0.54),
			tongue_body: (0.58, 0.52),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.52),
		},
		pose_end: Some(ArticulatoryPose {
			jaw_open: 0.24,
			lip_round: 0.88,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.29, 0.62),
			tongue_blade: (0.49, 0.47),
			tongue_body: (0.72, 0.33),
			tongue_root: (0.83, 0.55),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.70, 0.35),
		}),
		example_word: "go",
		place_label: CUE_DIPHTHONG,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身先從放鬆的中央央母音 /ə/ 起音，再平順向後上方滑向 /ʊ/。",
			zh_cn: "舌身先从放松的中央元音 /ə/ 起音，再平顺向后上方滑向 /ʊ/。",
			en: "Start relaxed in the center of the mouth for /ə/, then glide smoothly back and up to /ʊ/.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "起音嘴唇保持自然不圓唇，中段才迅速收圓向前嘟起收尾。",
			zh_cn: "起音嘴唇保持自然不圆唇，中段才迅速收圆向前嘟起收尾。",
			en: "Begin with neutral, unrounded lips, then round into a small circle for the /ʊ/ glide.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "全程聲帶振動，從央母音平滑滑動至圓唇後母音。",
			zh_cn: "全程声带振动，从央元音平滑滑动至圆唇后元音。",
			en: "Continuous voiced glide moving from central unrounded /ə/ to rounded /ʊ/.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式 RP 的 /əʊ/（如 go / home / know）從不圓唇的中央音起音，不是美式開頭就圓唇的 /oʊ/。",
			zh_cn: "英式 RP 的 /əʊ/（如 go / home / know）从不圆唇的央元音起音，不是美式开头就圆唇的 /oʊ/。",
			en: "British RP /əʊ/ (go / home / know) starts central and unrounded, not with American rounded /oʊ/.",
		},
	},
	PhonemeArticulation {
		arpabet: "AA",
		ipa: "ɑː",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.80,
			lip_round: 0.05,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.31, 0.78),
			tongue_blade: (0.52, 0.75),
			tongue_body: (0.76, 0.74),
			tongue_root: (0.88, 0.78),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.76, 0.74),
		},
		pose_end: None,
		example_word: "bath",
		place_label: CUE_BACK_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌身壓低並往口腔後方深拉，咽腔充分打開穩定拉長。",
			zh_cn: "舌身压低并向口腔后方深拉，咽腔充分打开稳定拉长。",
			en: "Keep the tongue low and drawn far back in the mouth for a deep open back vowel.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "下巴深開，雙唇自然張開幾乎不圓唇。",
			zh_cn: "下巴深开，双唇自然张开几乎不圆唇。",
			en: "Drop the jaw open with relaxed, unrounded lips.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶振動，後腔深沉共鳴並充分拉長音值。",
			zh_cn: "声带振动，后腔深沉共鸣并充分拉长音值。",
			en: "Sustained voiced long vowel with deep open back resonance.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式 RP 在 BATH/PALM 類字（如 bath / can't / ask / car）發深長後母音 /ɑː/，且 car 字尾不捲舌。",
			zh_cn: "英式 RP 在 BATH/PALM 类词（如 bath / can't / ask / car）发深长后元音 /ɑː/，且 car 词尾不卷舌。",
			en: "British RP uses a long, deep back /ɑː/ for BATH/PALM words (bath / can't / ask / car) with no final R.",
		},
	},
	PhonemeArticulation {
		arpabet: "AO",
		ipa: "ɔː",
		place: ArticulationPlace::BackVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.50,
			lip_round: 0.82,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.30, 0.68),
			tongue_blade: (0.50, 0.58),
			tongue_body: (0.74, 0.46),
			tongue_root: (0.84, 0.62),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.72, 0.48),
		},
		pose_end: None,
		example_word: "law",
		place_label: CUE_BACK_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌後部往後拉並比美式抬得更高，保持穩定的中高後位。",
			zh_cn: "舌后部向后拉并比美式抬得更高，保持稳定的中高后位。",
			en: "Pull the back of the tongue higher and tighter than General American for a tense back /ɔː/.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "雙唇收得更緊、更圓並微前突，下巴開度比美式略小。",
			zh_cn: "双唇收得更紧、更圆并微前突，下巴开度比美式略小。",
			en: "Round the lips tightly into a smaller, closer circle with moderate jaw drop.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶持續振動，長母音共鳴集中圓潤且不滑音。",
			zh_cn: "声带持续振动，长元音共鸣集中圆润且不滑音。",
			en: "Sustained, tightly rounded voiced back long vowel without gliding.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式 THOUGHT/NORTH 類字（如 law / more / water / call）嘴唇要收緊拉長發 /ɔː/，且 more 不捲舌。",
			zh_cn: "英式 THOUGHT/NORTH 类词（如 law / more / water / call）嘴唇要收紧拉长发 /ɔː/，且 more 不卷舌。",
			en: "Hold a tighter, higher lip-rounded long /ɔː/ in British THOUGHT/NORTH words (law / more / water / call).",
		},
	},
	PhonemeArticulation {
		arpabet: "ER",
		ipa: "ɜː",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.40,
			lip_round: 0.12,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.60),
			tongue_blade: (0.42, 0.52),
			tongue_body: (0.58, 0.50),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.50),
		},
		pose_end: None,
		example_word: "bird",
		place_label: CUE_CENTRAL_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭平放放鬆停在口腔中央，完全不要向後捲舌（非捲舌音）。",
			zh_cn: "舌头平放放松停在口腔中央，完全不要向后卷舌（非卷舌音）。",
			en: "Keep the tongue flat and relaxed in the mid-center with zero retroflex curl.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇自然微張放鬆不嘟圓，下巴中等微開。",
			zh_cn: "嘴唇自然微张放松不嘟圆，下巴中等微开。",
			en: "Keep lips neutral and unrounded with a relaxed medium jaw opening.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "聲帶持續振動，平穩延展的純央長母音，無捲舌色彩。",
			zh_cn: "声带持续振动，平稳延展的纯央长元音，无卷舌色彩。",
			en: "Steady, sustained voiced central long vowel with no r-coloring.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式 RP 為非捲舌口音：發 bird / world / work 時舌尖放鬆不捲舌，拉長中央音 /ɜː/ 即可。",
			zh_cn: "英式 RP 为非卷舌口音：发 bird / world / work 时舌尖放松不卷舌，拉长央元音 /ɜː/ 即可。",
			en: "RP is non-rhotic: relax the tongue with NO curl and hold a clean central /ɜː/ (bird / world / work).",
		},
	},
	PhonemeArticulation {
		arpabet: "ER0",
		ipa: "ə",
		place: ArticulationPlace::CentralVowel,
		manner: ArticulationManner::Vowel,
		pose_start: ArticulatoryPose {
			jaw_open: 0.36,
			lip_round: 0.08,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.26, 0.60),
			tongue_blade: (0.42, 0.54),
			tongue_body: (0.58, 0.52),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.56, 0.52),
		},
		pose_end: None,
		example_word: "water",
		place_label: CUE_CENTRAL_VOWEL,
		tongue_cue: LocalizedCue {
			zh_tw: "舌頭完全放鬆停在口腔正中央，不捲舌也不後縮。",
			zh_cn: "舌头完全放松停在口腔正中央，不卷舌也不后缩。",
			en: "Rest the tongue completely flat and relaxed in the center with zero R-curl.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇與下巴輕鬆微開，不需圓唇。",
			zh_cn: "嘴唇与下巴轻松微张，不需圆唇。",
			en: "Keep lips and jaw effortless and barely open without rounding.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "短促輕聲的有聲弱化央母音，無捲舌尾音。",
			zh_cn: "短促轻声的浊弱化央元音，无卷舌尾音。",
			en: "Brief, unstressed non-rhotic voiced schwa.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式字尾 -er（如 water / better / teacher）直接收在輕短央母音 /ə/，不要加上美式捲舌。",
			zh_cn: "英式词尾 -er（如 water / better / teacher）直接收在轻短央元音 /ə/，不要加上美式卷舌。",
			en: "End unstressed -er words cleanly on a non-rhotic schwa /ə/ without curling (water / better / teacher).",
		},
	},
	PhonemeArticulation {
		arpabet: "T",
		ipa: "t",
		place: ArticulationPlace::Alveolar,
		manner: ArticulationManner::Plosive,
		pose_start: ArticulatoryPose {
			jaw_open: 0.20,
			lip_round: 0.0,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.24, 0.24),
			tongue_blade: (0.38, 0.36),
			tongue_body: (0.56, 0.48),
			tongue_root: (0.76, 0.66),
			tongue_curl: 0.0,
			velum_open: 0.0,
			voiced: false,
			airflow: AirflowKind::Burst,
			hotspot: (0.24, 0.25),
		},
		pose_end: None,
		example_word: "water",
		place_label: CUE_ALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "舌尖俐落點住上齒齦阻氣後清脆放開，母音之間也保持清楚阻斷。",
			zh_cn: "舌尖利落点住上齿龈阻气后清脆放开，元音之间也保持清楚阻断。",
			en: "Press the tongue tip crisply against the alveolar ridge and release cleanly, even between vowels.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "嘴唇自然放鬆微開，動作小而精準。",
			zh_cn: "嘴唇自然放松微张，动作小而精准。",
			en: "Keep lips neutral and relaxed with a light, precise release.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "無聲齒齦爆破音：送氣清脆乾爽，母音間仍保持無聲不濁化。",
			zh_cn: "清齿龈爆破音：送气清脆干爽，元音间仍保持清音不浊化。",
			en: "Crisp voiceless alveolar burst that stays unvoiced between vowels.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式 RP 在母音之間（如 water / better / city）仍發清晰無聲 /t/，不要像美式閃音化成近似 /d/。",
			zh_cn: "英式 RP 在元音之间（如 water / better / city）仍发清晰清音 /t/，不要像美式闪音化成近似 /d/。",
			en: "Keep /t/ crisp between vowels in British RP—no American flap-T in water / better / city.",
		},
	},
	PhonemeArticulation {
		arpabet: "R",
		ipa: "ɹ",
		place: ArticulationPlace::Postalveolar,
		manner: ArticulationManner::Approximant,
		pose_start: ArticulatoryPose {
			jaw_open: 0.28,
			lip_round: 0.45,
			lip_close: 0.0,
			lower_lip_to_teeth: 0.0,
			tongue_tip: (0.36, 0.36),
			tongue_blade: (0.45, 0.40),
			tongue_body: (0.62, 0.46),
			tongue_root: (0.78, 0.62),
			tongue_curl: 0.65,
			velum_open: 0.0,
			voiced: true,
			airflow: AirflowKind::OpenOral,
			hotspot: (0.38, 0.36),
		},
		pose_end: None,
		example_word: "red",
		place_label: CUE_POSTALVEOLAR,
		tongue_cue: LocalizedCue {
			zh_tw: "只在母音前將舌尖輕抬靠近齒齦後方但不碰觸，子音前與字尾則保持放鬆不捲舌。",
			zh_cn: "只在元音前将舌尖轻抬靠近齿龈后方但不碰触，辅音前与词尾则保持放松不卷舌。",
			en: "Raise the tongue tip gently behind the alveolar ridge without touching only before vowels.",
		},
		lips_jaw_cue: LocalizedCue {
			zh_tw: "字首發 R 時雙唇微向前收圓，下巴輕鬆微開。",
			zh_cn: "词首发 R 时双唇微向前收圆，下巴轻松微张。",
			en: "Lightly round the lips for pre-vocalic /ɹ/ with a relaxed jaw.",
		},
		airflow_voice_cue: LocalizedCue {
			zh_tw: "有聲近音：僅在母音前順暢發聲，無摩擦雜音。",
			zh_cn: "浊近音：仅在元音前顺畅发声，无摩擦杂音。",
			en: "Smooth voiced approximant pronounced only before a following vowel.",
		},
		learner_tip: LocalizedCue {
			zh_tw: "英式 RP 為非捲舌口音：母音前要念 R（如 red / around），但在子音前或字尾（如 car / park / hard）直接省略不念。",
			zh_cn: "英式 RP 为非卷舌口音：元音前要念 R（如 red / around），但在辅音前或词尾（如 car / park / hard）直接省略不念。",
			en: "RP is non-rhotic: pronounce R before vowels (red / around), but drop it before consonants or at word ends (car / park / hard).",
		},
	},
];

pub fn lookup_articulation(arpabet: &str) -> &'static PhonemeArticulation {
	let upper = arpabet.trim().to_ascii_uppercase();
	if let Some(exact) = PHONEME_ARTICULATIONS
		.iter()
		.find(|spec| spec.arpabet == upper)
	{
		return exact;
	}
	let stripped = upper.trim_end_matches(|c: char| c.is_ascii_digit());
	PHONEME_ARTICULATIONS
		.iter()
		.find(|spec| spec.arpabet == stripped)
		.unwrap_or(&PHONEME_ARTICULATIONS[SCHWA_FALLBACK_IDX])
}

pub fn lookup_articulation_for_accent(
	arpabet: &str,
	accent: TargetAccent,
) -> &'static PhonemeArticulation {
	if accent == TargetAccent::BritishRp {
		let upper = arpabet.trim().to_ascii_uppercase();
		if let Some(exact) = BRITISH_RP_OVERRIDES
			.iter()
			.find(|spec| spec.arpabet == upper)
		{
			return exact;
		}
		if upper != "AH0" {
			let stripped = upper.trim_end_matches(|c: char| c.is_ascii_digit());
			if let Some(base) = BRITISH_RP_OVERRIDES
				.iter()
				.find(|spec| spec.arpabet == stripped)
			{
				return base;
			}
		}
	}
	lookup_articulation(arpabet)
}

pub fn is_arpabet_vowel(phone: &str) -> bool {
	let trimmed = phone.trim();
	if trimmed.is_empty() {
		return false;
	}
	if trimmed.as_bytes().last().is_some_and(u8::is_ascii_digit) {
		return true;
	}
	let upper = trimmed.to_ascii_uppercase();
	matches!(
		upper.as_str(),
		"AA" | "AE"
			| "AH" | "AO"
			| "AW" | "AY"
			| "EH" | "ER"
			| "EY" | "IH"
			| "IY" | "OW"
			| "OY" | "UH"
			| "UW"
	)
}

fn should_elide_post_vocalic_r(
	accent: TargetAccent,
	prev: Option<&str>,
	current: &str,
	next: Option<&str>,
) -> bool {
	accent == TargetAccent::BritishRp
		&& current.trim().eq_ignore_ascii_case("R")
		&& prev.is_some_and(is_arpabet_vowel)
		&& !next.is_some_and(is_arpabet_vowel)
}

#[derive(Debug, Clone, PartialEq)]
pub struct WordPhonemeStep {
	pub arpabet: String,
	pub ipa: String,
	pub spec: &'static PhonemeArticulation,
	pub gop_score: Option<f32>,
	pub observed_ipa: Option<String>,
	pub start_ms: Option<Millis>,
	pub end_ms: Option<Millis>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WordArticulationPlan {
	pub word: String,
	pub steps: Vec<WordPhonemeStep>,
}

impl WordArticulationPlan {
	pub fn from_word_timing_with_accent(wt: &WordTiming, accent: TargetAccent) -> Self {
		let steps = wt
			.phonemes
			.iter()
			.enumerate()
			.filter_map(|(i, p)| {
				let prev = i
					.checked_sub(1)
					.map(|idx| wt.phonemes[idx].expected_arpabet.as_str());
				let next = wt.phonemes.get(i + 1).map(|n| n.expected_arpabet.as_str());
				if should_elide_post_vocalic_r(accent, prev, &p.expected_arpabet, next) {
					return None;
				}
				let spec = lookup_articulation_for_accent(&p.expected_arpabet, accent);
				let ipa = if accent == TargetAccent::BritishRp || p.expected_ipa.trim().is_empty() {
					spec.ipa.to_string()
				} else {
					p.expected_ipa.clone()
				};
				Some(WordPhonemeStep {
					arpabet: p.expected_arpabet.clone(),
					ipa,
					spec,
					gop_score: Some(p.gop_score),
					observed_ipa: p.observed_ipa.clone(),
					start_ms: Some(p.start_ms),
					end_ms: Some(p.end_ms),
				})
			})
			.collect();
		Self {
			word: wt.word.clone(),
			steps,
		}
	}

	pub fn from_arpabet_with_accent(
		word: impl Into<String>,
		arpabet_phones: &[String],
		accent: TargetAccent,
	) -> Self {
		let normalized_phones: Vec<String> = arpabet_phones
			.iter()
			.filter_map(|raw| {
				let trimmed = raw.trim();
				if trimmed.is_empty() {
					None
				} else {
					Some(trimmed.to_ascii_uppercase())
				}
			})
			.collect();
		let steps = normalized_phones
			.iter()
			.enumerate()
			.filter_map(|(i, phone)| {
				let prev = i.checked_sub(1).map(|idx| normalized_phones[idx].as_str());
				let next = normalized_phones.get(i + 1).map(String::as_str);
				if should_elide_post_vocalic_r(accent, prev, phone, next) {
					return None;
				}
				let spec = lookup_articulation_for_accent(phone, accent);
				Some(WordPhonemeStep {
					arpabet: phone.clone(),
					ipa: spec.ipa.to_string(),
					spec,
					gop_score: None,
					observed_ipa: None,
					start_ms: None,
					end_ms: None,
				})
			})
			.collect();
		Self {
			word: word.into(),
			steps,
		}
	}

	pub fn step_duration_ms(slow_mode: bool) -> u32 {
		if slow_mode {
			720
		} else {
			360
		}
	}

	pub fn total_duration_ms(&self, slow_mode: bool) -> u32 {
		(self.steps.len() as u32).saturating_mul(Self::step_duration_ms(slow_mode))
	}

	pub fn sample_pose_at(&self, elapsed_ms: u32, slow_mode: bool) -> Option<(usize, ArticulatoryPose, f32)> {
		if self.steps.is_empty() {
			return None;
		}
		let step_dur = Self::step_duration_ms(slow_mode);
		let total = self.total_duration_ms(slow_mode);
		if elapsed_ms >= total {
			let last_idx = self.steps.len() - 1;
			let spec = self.steps[last_idx].spec;
			let final_pose = spec.pose_end.unwrap_or(spec.pose_start);
			return Some((last_idx, final_pose, 1.0));
		}

		let step_idx = (elapsed_ms / step_dur) as usize;
		let within_ms = elapsed_ms % step_dur;
		let progress = (within_ms as f32) / (step_dur as f32);
		let spec = self.steps[step_idx].spec;

		let mut pose = if let Some(end) = spec.pose_end {
			let glide_t = ((progress - 0.15) / 0.70).clamp(0.0, 1.0);
			spec.pose_start.lerp(&end, glide_t)
		} else {
			spec.pose_start
		};

		if progress > 0.80 && step_idx + 1 < self.steps.len() {
			let coart_t = ((progress - 0.80) / 0.20).clamp(0.0, 1.0);
			pose = pose.lerp(&self.steps[step_idx + 1].spec.pose_start, coart_t);
		}

		Some((step_idx, pose, progress))
	}

	pub fn sample_single_step_pose(
		&self,
		step_idx: usize,
		cycle_ms: u32,
		slow_mode: bool,
	) -> Option<(ArticulatoryPose, f32)> {
		let step = self.steps.get(step_idx)?;
		let cycle_dur = Self::step_duration_ms(slow_mode).saturating_mul(2);
		let progress = ((cycle_ms % cycle_dur) as f32) / (cycle_dur as f32);

		let pose = if let Some(end) = step.spec.pose_end {
			let glide_t = ((progress - 0.15) / 0.65).clamp(0.0, 1.0);
			step.spec.pose_start.lerp(&end, glide_t)
		} else {
			let mut hold = step.spec.pose_start;
			let pulse = (progress * TAU).sin();
			if hold.lip_close < 0.9 {
				hold.jaw_open = (hold.jaw_open + pulse * 0.02).clamp(0.0, 1.0);
			}
			hold
		};

		Some((pose, progress))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::models::{PhonemeScore, TrafficLight};

	const ALL_39_ARPABET: &[&str] = &[
		"AA", "AE", "AH", "AO", "AW", "AY", "B", "CH", "D", "DH", "EH", "ER", "EY", "F", "G",
		"HH", "IH", "IY", "JH", "K", "L", "M", "N", "NG", "OW", "OY", "P", "R", "S", "SH", "T",
		"TH", "UH", "UW", "V", "W", "Y", "Z", "ZH",
	];

	fn assert_pose_in_unit_bounds(label: &str, pose: &ArticulatoryPose) {
		for (field, val) in [
			("jaw_open", pose.jaw_open),
			("lip_round", pose.lip_round),
			("lip_close", pose.lip_close),
			("lower_lip_to_teeth", pose.lower_lip_to_teeth),
			("tongue_tip.x", pose.tongue_tip.0),
			("tongue_tip.y", pose.tongue_tip.1),
			("tongue_blade.x", pose.tongue_blade.0),
			("tongue_blade.y", pose.tongue_blade.1),
			("tongue_body.x", pose.tongue_body.0),
			("tongue_body.y", pose.tongue_body.1),
			("tongue_root.x", pose.tongue_root.0),
			("tongue_root.y", pose.tongue_root.1),
			("tongue_curl", pose.tongue_curl),
			("velum_open", pose.velum_open),
			("hotspot.x", pose.hotspot.0),
			("hotspot.y", pose.hotspot.1),
		] {
			assert!(
				(0.0..=1.0).contains(&val),
				"{label}.{field} = {val} out of [0.0, 1.0]"
			);
		}
	}

	#[test]
	fn registry_covers_all_39_arpabet_plus_unstressed_schwas_with_valid_cues_and_bounds() {
		assert_eq!(PHONEME_ARTICULATIONS.len(), 41);

		for &sym in ALL_39_ARPABET {
			let spec = lookup_articulation(sym);
			assert_eq!(spec.arpabet, sym, "missing standard ARPAbet {sym}");
		}

		let ah0 = lookup_articulation("AH0");
		assert_eq!(ah0.arpabet, "AH0");
		assert_eq!(ah0.ipa, "ə");
		assert_eq!(lookup_articulation("AH1").arpabet, "AH");
		assert_eq!(lookup_articulation("AH2").arpabet, "AH");

		let er0 = lookup_articulation("ER0");
		assert_eq!(er0.arpabet, "ER0");
		assert_eq!(er0.ipa, "ɚ");
		assert_eq!(lookup_articulation("ER1").arpabet, "ER");

		assert_eq!(lookup_articulation("  th  ").arpabet, "TH");
		assert_eq!(lookup_articulation("iy1").arpabet, "IY");
		assert_eq!(lookup_articulation("UNKNOWN_PHONE").arpabet, "AH0");

		for spec in PHONEME_ARTICULATIONS {
			assert!(!spec.ipa.is_empty());
			assert!(!spec.example_word.is_empty());
			assert_pose_in_unit_bounds(spec.arpabet, &spec.pose_start);
			if let Some(end) = &spec.pose_end {
				assert_pose_in_unit_bounds(spec.arpabet, end);
			}
			for locale in UiLocale::ALL {
				assert!(!spec.place_label.get(locale).trim().is_empty());
				assert!(!spec.tongue_cue.get(locale).trim().is_empty());
				assert!(!spec.lips_jaw_cue.get(locale).trim().is_empty());
				assert!(!spec.airflow_voice_cue.get(locale).trim().is_empty());
				assert!(!spec.learner_tip.get(locale).trim().is_empty());
			}
		}
	}

	#[test]
	fn diphthongs_and_affricates_have_dynamic_end_poses_and_key_articulators_distinguish_sounds() {
		for sym in ["AY", "AW", "EY", "OW", "OY", "CH", "JH"] {
			let spec = lookup_articulation(sym);
			assert!(
				spec.pose_end.is_some(),
				"{sym} must define pose_end for dynamic glide animation"
			);
			assert_ne!(spec.pose_start, spec.pose_end.unwrap());
		}

		let th = lookup_articulation("TH");
		let s = lookup_articulation("S");
		assert!(th.pose_start.tongue_tip.0 < s.pose_start.tongue_tip.0);

		let r = lookup_articulation("R");
		let l = lookup_articulation("L");
		assert!(r.pose_start.tongue_curl > 0.7);
		assert!(l.pose_start.tongue_curl < 0.1);
		assert_eq!(l.pose_start.airflow, AirflowKind::Lateral);

		let m = lookup_articulation("M");
		let n = lookup_articulation("N");
		let ng = lookup_articulation("NG");
		for nasal in [m, n, ng] {
			assert!(nasal.pose_start.velum_open > 0.9);
			assert_eq!(nasal.pose_start.airflow, AirflowKind::Nasal);
		}
		assert!(m.pose_start.lip_close > 0.9);
		assert!(ng.pose_start.tongue_body.0 > n.pose_start.tongue_tip.0);

		let v = lookup_articulation("V");
		let w = lookup_articulation("W");
		assert!(v.pose_start.lower_lip_to_teeth > 0.9);
		assert!(w.pose_start.lip_round > 0.9);
		assert!(w.pose_start.lower_lip_to_teeth < 0.1);
	}

	#[test]
	fn pose_lerp_applies_smoothstep_clamping_and_midpoint_switching() {
		let p = lookup_articulation("P").pose_start;
		let aa = lookup_articulation("AA").pose_start;

		assert_eq!(p.lerp(&aa, -0.5), p);
		assert_eq!(p.lerp(&aa, 0.0), p);
		assert_eq!(p.lerp(&aa, 1.0), aa);
		assert_eq!(p.lerp(&aa, 2.0), aa);

		let quarter = p.lerp(&aa, 0.25);
		let expected_s = 0.25_f32 * 0.25 * (3.0 - 2.0 * 0.25);
		let expected_jaw = p.jaw_open + (aa.jaw_open - p.jaw_open) * expected_s;
		assert!((quarter.jaw_open - expected_jaw).abs() < 1e-5);
		assert_eq!(quarter.voiced, p.voiced);
		assert_eq!(quarter.airflow, p.airflow);

		let mid = p.lerp(&aa, 0.5);
		assert_eq!(mid.voiced, aa.voiced);
		assert_eq!(mid.airflow, aa.airflow);
	}

	#[test]
	fn word_plan_animates_glides_and_coarticulates_smoothly_across_steps() {
		let plan = WordArticulationPlan::from_arpabet_with_accent(
			"time",
			&["T".into(), "AY1".into(), "M".into()],
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(plan.word, "time");
		assert_eq!(plan.steps.len(), 3);
		assert_eq!(WordArticulationPlan::step_duration_ms(false), 360);
		assert_eq!(WordArticulationPlan::step_duration_ms(true), 720);
		assert_eq!(plan.total_duration_ms(false), 1080);
		assert_eq!(plan.total_duration_ms(true), 2160);

		let (idx0, pose0, prog0) = plan.sample_pose_at(0, false).unwrap();
		assert_eq!(idx0, 0);
		assert_eq!(prog0, 0.0);
		assert_eq!(pose0, lookup_articulation("T").pose_start);

		let (_, pose_coart, _) = plan.sample_pose_at(324, false).unwrap();
		assert!(pose_coart.jaw_open > lookup_articulation("T").pose_start.jaw_open);
		assert!(pose_coart.jaw_open < lookup_articulation("AY").pose_start.jaw_open);

		let (idx1, pose_ay_start, _) = plan.sample_pose_at(360, false).unwrap();
		assert_eq!(idx1, 1);
		assert_eq!(pose_ay_start, lookup_articulation("AY").pose_start);

		let (_, pose_ay_mid, _) = plan.sample_pose_at(540, false).unwrap();
		let ay_spec = lookup_articulation("AY");
		let ay_end = ay_spec.pose_end.unwrap();
		assert!(pose_ay_mid.jaw_open < ay_spec.pose_start.jaw_open);
		assert!(pose_ay_mid.jaw_open > ay_end.jaw_open);

		let (last_idx, final_pose, final_prog) = plan.sample_pose_at(5000, false).unwrap();
		assert_eq!(last_idx, 2);
		assert_eq!(final_prog, 1.0);
		assert_eq!(final_pose, lookup_articulation("M").pose_start);

		let (single_ay_0, _) = plan.sample_single_step_pose(1, 0, false).unwrap();
		let (single_ay_late, _) = plan.sample_single_step_pose(1, 600, false).unwrap();
		assert_eq!(single_ay_0, ay_spec.pose_start);
		assert_eq!(single_ay_late, ay_end);
		assert!(plan.sample_single_step_pose(99, 0, false).is_none());
	}

	#[test]
	fn word_plan_from_word_timing_preserves_gop_and_timing_metadata() {
		let wt = WordTiming {
			word: "think".into(),
			start_ms: Millis(100),
			end_ms: Millis(450),
			pronunciation_score: 0.62,
			traffic_light: TrafficLight::Yellow,
			phonemes: vec![
				PhonemeScore {
					expected_arpabet: "TH".into(),
					expected_ipa: "θ".into(),
					observed_ipa: Some("s".into()),
					gop_score: 0.35,
					start_ms: Millis(100),
					end_ms: Millis(190),
				},
				PhonemeScore {
					expected_arpabet: "IH1".into(),
					expected_ipa: String::new(),
					observed_ipa: None,
					gop_score: 0.88,
					start_ms: Millis(190),
					end_ms: Millis(280),
				},
			],
		};

		let plan = WordArticulationPlan::from_word_timing_with_accent(
			&wt,
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(plan.word, "think");
		assert_eq!(plan.steps.len(), 2);
		assert_eq!(plan.steps[0].spec.arpabet, "TH");
		assert_eq!(plan.steps[0].gop_score, Some(0.35));
		assert_eq!(plan.steps[0].observed_ipa.as_deref(), Some("s"));
		assert_eq!(plan.steps[0].start_ms, Some(Millis(100)));
		assert_eq!(plan.steps[1].ipa, "ɪ");

		let empty = WordArticulationPlan::from_arpabet_with_accent(
			"empty",
			&[],
			TargetAccent::GeneralAmerican,
		);
		assert!(empty.sample_pose_at(0, false).is_none());
	}

	#[test]
	fn british_rp_overrides_use_non_rhotic_poses_and_uk_ipa() {
		let er = lookup_articulation_for_accent("ER1", TargetAccent::BritishRp);
		assert_eq!(er.arpabet, "ER");
		assert_eq!(er.ipa, "ɜː");
		assert_eq!(er.pose_start.tongue_curl, 0.0);

		let er0 = lookup_articulation_for_accent("ER0", TargetAccent::BritishRp);
		assert_eq!(er0.arpabet, "ER0");
		assert_eq!(er0.ipa, "ə");
		assert_eq!(er0.pose_start.tongue_curl, 0.0);

		let ow_uk = lookup_articulation_for_accent("OW1", TargetAccent::BritishRp);
		let ow_us = lookup_articulation_for_accent("OW1", TargetAccent::GeneralAmerican);
		assert_eq!(ow_uk.ipa, "əʊ");
		assert_eq!(ow_us.ipa, "oʊ");
		assert!(ow_uk.pose_start.tongue_body.0 < ow_us.pose_start.tongue_body.0);
		assert!(ow_uk.pose_end.is_some());

		let aa_uk = lookup_articulation_for_accent("AA1", TargetAccent::BritishRp);
		assert_eq!(aa_uk.ipa, "ɑː");
		assert_eq!(aa_uk.pose_start.jaw_open, 0.80);
		assert_eq!(aa_uk.pose_start.lip_round, 0.05);

		let ao_uk = lookup_articulation_for_accent("AO1", TargetAccent::BritishRp);
		assert_eq!(ao_uk.ipa, "ɔː");
		assert_eq!(ao_uk.pose_start.lip_round, 0.82);

		assert_eq!(
			lookup_articulation_for_accent("T", TargetAccent::BritishRp).ipa,
			"t"
		);
		assert_eq!(
			lookup_articulation_for_accent("R", TargetAccent::BritishRp).ipa,
			"ɹ"
		);
		assert_eq!(
			lookup_articulation_for_accent("AH0", TargetAccent::BritishRp).ipa,
			"ə"
		);
		assert_eq!(
			lookup_articulation_for_accent("TH", TargetAccent::BritishRp).arpabet,
			"TH"
		);

		assert_eq!(BRITISH_RP_OVERRIDES.len(), 7);
		for spec in BRITISH_RP_OVERRIDES {
			assert!(!spec.ipa.is_empty());
			assert!(!spec.example_word.is_empty());
			assert_pose_in_unit_bounds(spec.arpabet, &spec.pose_start);
			if let Some(end) = &spec.pose_end {
				assert_pose_in_unit_bounds(spec.arpabet, end);
			}
			for locale in UiLocale::ALL {
				assert!(!spec.place_label.get(locale).trim().is_empty());
				assert!(!spec.tongue_cue.get(locale).trim().is_empty());
				assert!(!spec.lips_jaw_cue.get(locale).trim().is_empty());
				assert!(!spec.airflow_voice_cue.get(locale).trim().is_empty());
				assert!(!spec.learner_tip.get(locale).trim().is_empty());
			}
		}
	}

	#[test]
	fn british_rp_word_plan_drops_post_vocalic_r_but_keeps_onset_r() {
		let car_phones = vec!["K".to_string(), "AA1".to_string(), "R".to_string()];
		let car_uk = WordArticulationPlan::from_arpabet_with_accent(
			"car",
			&car_phones,
			TargetAccent::BritishRp,
		);
		assert_eq!(car_uk.steps.len(), 2);
		assert_eq!(car_uk.steps[0].arpabet, "K");
		assert_eq!(car_uk.steps[1].arpabet, "AA1");
		assert_eq!(car_uk.steps[1].ipa, "ɑː");

		let car_us = WordArticulationPlan::from_arpabet_with_accent(
			"car",
			&car_phones,
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(car_us.steps.len(), 3);
		assert_eq!(car_us.steps[2].arpabet, "R");

		let red_phones = vec!["R".to_string(), "EH1".to_string(), "D".to_string()];
		let red_uk = WordArticulationPlan::from_arpabet_with_accent(
			"red",
			&red_phones,
			TargetAccent::BritishRp,
		);
		assert_eq!(red_uk.steps.len(), 3);
		assert_eq!(red_uk.steps[0].arpabet, "R");

		let around_phones = vec![
			"AH0".to_string(),
			"R".to_string(),
			"AW1".to_string(),
			"N".to_string(),
			"D".to_string(),
		];
		let around_uk = WordArticulationPlan::from_arpabet_with_accent(
			"around",
			&around_phones,
			TargetAccent::BritishRp,
		);
		assert_eq!(around_uk.steps.len(), 5);
		assert_eq!(around_uk.steps[1].arpabet, "R");

		let park_phones = vec![
			"P".to_string(),
			"AA1".to_string(),
			"R".to_string(),
			"K".to_string(),
		];
		let park_uk = WordArticulationPlan::from_arpabet_with_accent(
			"park",
			&park_phones,
			TargetAccent::BritishRp,
		);
		assert_eq!(park_uk.steps.len(), 3);
		assert_eq!(park_uk.steps[2].arpabet, "K");

		let wt = WordTiming {
			word: "more".into(),
			start_ms: Millis(0),
			end_ms: Millis(300),
			pronunciation_score: 0.9,
			traffic_light: TrafficLight::Green,
			phonemes: vec![
				PhonemeScore {
					expected_arpabet: "M".into(),
					expected_ipa: "m".into(),
					observed_ipa: None,
					gop_score: 0.95,
					start_ms: Millis(0),
					end_ms: Millis(100),
				},
				PhonemeScore {
					expected_arpabet: "AO1".into(),
					expected_ipa: "ɔ".into(),
					observed_ipa: None,
					gop_score: 0.90,
					start_ms: Millis(100),
					end_ms: Millis(220),
				},
				PhonemeScore {
					expected_arpabet: "R".into(),
					expected_ipa: "ɹ".into(),
					observed_ipa: None,
					gop_score: 0.85,
					start_ms: Millis(220),
					end_ms: Millis(300),
				},
			],
		};
		let more_uk = WordArticulationPlan::from_word_timing_with_accent(&wt, TargetAccent::BritishRp);
		assert_eq!(more_uk.steps.len(), 2);
		assert_eq!(more_uk.steps[1].arpabet, "AO1");
		assert_eq!(more_uk.steps[1].ipa, "ɔː");
		assert_eq!(more_uk.steps[1].spec.pose_start.lip_round, 0.82);
	}
}
