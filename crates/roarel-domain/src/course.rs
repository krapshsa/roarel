use crate::config::{TargetAccent, UiLocale};
use crate::learning::LocalizedText;
use crate::models::{EndingContour, ProsodySummary, WordTiming};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const COURSE_PASS_THRESHOLD: f32 = 0.72;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoursePhase {
	Diagnostic,
	Prosody,
	ConnectedSpeech,
	Vowels,
	Consonants,
	Fluency,
}

impl CoursePhase {
	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::Diagnostic, UiLocale::ZhTw) => "診斷基線",
			(Self::Diagnostic, UiLocale::ZhCn) => "诊断基线",
			(Self::Diagnostic, UiLocale::En) => "Diagnostic",
			(Self::Prosody, UiLocale::ZhTw) => "韻律語調",
			(Self::Prosody, UiLocale::ZhCn) => "韵律语调",
			(Self::Prosody, UiLocale::En) => "Prosody",
			(Self::ConnectedSpeech, UiLocale::ZhTw) => "連音弱讀",
			(Self::ConnectedSpeech, UiLocale::ZhCn) => "连读弱读",
			(Self::ConnectedSpeech, UiLocale::En) => "Connected Speech",
			(Self::Vowels, UiLocale::ZhTw) => "核心母音",
			(Self::Vowels, UiLocale::ZhCn) => "核心元音",
			(Self::Vowels, UiLocale::En) => "Vowels",
			(Self::Consonants, UiLocale::ZhTw) => "關鍵子音",
			(Self::Consonants, UiLocale::ZhCn) => "关键辅音",
			(Self::Consonants, UiLocale::En) => "Consonants",
			(Self::Fluency, UiLocale::ZhTw) => "連貫流利",
			(Self::Fluency, UiLocale::ZhCn) => "连贯流利",
			(Self::Fluency, UiLocale::En) => "Fluency",
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CourseDrillKind {
	DiagnosticPassage,
	IntonationContour,
	StressContrast,
	LinkingDrill,
	MinimalPairSentence,
	ConsonantDrill,
	ReductionDrill,
	ShadowingPassage,
}

impl CourseDrillKind {
	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::DiagnosticPassage, UiLocale::ZhTw) => "診斷朗讀",
			(Self::DiagnosticPassage, UiLocale::ZhCn) => "诊断朗读",
			(Self::DiagnosticPassage, UiLocale::En) => "Diagnostic Passage",
			(Self::IntonationContour, UiLocale::ZhTw) => "語調曲線",
			(Self::IntonationContour, UiLocale::ZhCn) => "语调曲线",
			(Self::IntonationContour, UiLocale::En) => "Intonation Contour",
			(Self::StressContrast, UiLocale::ZhTw) => "重音對比",
			(Self::StressContrast, UiLocale::ZhCn) => "重音对比",
			(Self::StressContrast, UiLocale::En) => "Stress Contrast",
			(Self::LinkingDrill, UiLocale::ZhTw) => "連音訓練",
			(Self::LinkingDrill, UiLocale::ZhCn) => "连读训练",
			(Self::LinkingDrill, UiLocale::En) => "Linking Drill",
			(Self::MinimalPairSentence, UiLocale::ZhTw) => "最小對立句",
			(Self::MinimalPairSentence, UiLocale::ZhCn) => "最小对立句",
			(Self::MinimalPairSentence, UiLocale::En) => "Minimal Pair Sentence",
			(Self::ConsonantDrill, UiLocale::ZhTw) => "子音精練",
			(Self::ConsonantDrill, UiLocale::ZhCn) => "辅音精练",
			(Self::ConsonantDrill, UiLocale::En) => "Consonant Drill",
			(Self::ReductionDrill, UiLocale::ZhTw) => "弱讀與字尾",
			(Self::ReductionDrill, UiLocale::ZhCn) => "弱读与词尾",
			(Self::ReductionDrill, UiLocale::En) => "Reduction Drill",
			(Self::ShadowingPassage, UiLocale::ZhTw) => "連貫跟讀",
			(Self::ShadowingPassage, UiLocale::ZhCn) => "连贯跟读",
			(Self::ShadowingPassage, UiLocale::En) => "Shadowing Passage",
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExpectedContour {
	Any,
	Falling,
	Rising,
}

impl ExpectedContour {
	pub fn matches(self, observed: EndingContour) -> Option<bool> {
		match self {
			Self::Any => None,
			Self::Falling => Some(observed == EndingContour::Falling),
			Self::Rising => Some(observed == EndingContour::Rising),
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CourseAttribution {
	pub title: &'static str,
	pub authors: &'static str,
	pub license: &'static str,
	pub url: &'static str,
	pub role: LocalizedText,
}

pub const COURSE_LICENSE_NOTICES: &[CourseAttribution] = &[
	CourseAttribution {
		title: "Teaching Pronunciation with Confidence",
		authors: "John M. Levis et al. (Iowa State University Digital Press)",
		license: "CC BY 4.0",
		url: "https://iastate.pressbooks.pub/teachingpronunciation/",
		role: LocalizedText {
			zh_tw: "超音段優先教學架構、可懂度導向重音與語調原則",
			zh_cn: "超音段优先教学架构、可懂度导向重音与语调原则",
			en: "Suprasegmentals-first progression, intelligibility-focused stress and intonation pedagogy",
		},
	},
	CourseAttribution {
		title: "Common American English Pronunciation Patterns (Green Tea OER)",
		authors: "David Fox, Eric Dodson, Luciana Diniz, Nanci Leiton",
		license: "CC BY 4.0",
		url: "https://openwa.pressbooks.pub/americanenglishpronunciation/",
		role: LocalizedText {
			zh_tw: "美式語調階梯、節奏意群、美式 T 變體、連音與弱讀訓練架構",
			zh_cn: "美式语调阶梯、节奏意群、美式 T 变体、连读与弱读训练架构",
			en: "American English intonation staircase, thought groups, T allophones, linking, and reductions",
		},
	},
	CourseAttribution {
		title: "A Short Introduction to English Pronunciation",
		authors: "Marcellino Berardo & Marina Greene (KU Open Textbooks)",
		license: "CC BY 4.0",
		url: "https://opentext.ku.edu/englishpronunciation/",
		role: LocalizedText {
			zh_tw: "核心母音與子音對比框架、重音節拍與功能詞弱化設計",
			zh_cn: "核心元音与辅音对比框架、重音节拍与功能词弱化设计",
			en: "Core vowel and consonant contrast framework, stress-timed rhythm, and function-word reductions",
		},
	},
	CourseAttribution {
		title: "Dictionary of the British English Spelling System",
		authors: "Greg Brooks (Open Book Publishers)",
		license: "CC BY 4.0",
		url: "https://www.openbookpublishers.com/books/10.11647/obp.0053",
		role: LocalizedText {
			zh_tw: "現代標準英音（SSB/RP）母音長短、BATH/TRAP 與雙母音音系對照",
			zh_cn: "现代标准英音（SSB/RP）元音长短、BATH/TRAP 与双元音音系对照",
			en: "Modern Standard Southern British vowel length, BATH/TRAP splits, and diphthong phonology",
		},
	},
	CourseAttribution {
		title: "English Intonation with Systematic Exercises (1922) & A Handbook of English Intonation (1926)",
		authors: "Harold E. Palmer; Lilias E. Armstrong & Ida C. Ward",
		license: "Worldwide Public Domain",
		url: "https://archive.org/details/englishintonatio00palmuoft",
		role: LocalizedText {
			zh_tw: "英式 Tune I 降調、Tune II 升調與核重音系統的現代化基礎",
			zh_cn: "英式 Tune I 降调、Tune II 升调与核重音系统的现代化基础",
			en: "Foundational British Tune I falling, Tune II rising, and nuclear stress system",
		},
	},
	CourseAttribution {
		title: "Britfone & CMUdict",
		authors: "Jose Llarena (Britfone); Carnegie Mellon University (CMUdict)",
		license: "MIT / BSD-2-Clause",
		url: "https://github.com/JoseLlarena/Britfone",
		role: LocalizedText {
			zh_tw: "英式與美式雙口音發音詞典與音素對齊評分參考",
			zh_cn: "英式与美式双口音发音词典与音素对齐评分参考",
			en: "Dual-accent British and American pronunciation lexicons for phoneme alignment and scoring",
		},
	},
	CourseAttribution {
		title: "The North Wind and the Sun (Aesop's Fable)",
		authors: "Aesop (Standard IPA Diagnostic Text)",
		license: "Worldwide Public Domain",
		url: "https://www.internationalphoneticassociation.org/",
		role: LocalizedText {
			zh_tw: "第 0 單元雙口音基線診斷朗讀文本",
			zh_cn: "第 0 单元双口音基线诊断朗读文本",
			en: "Unit 0 diagnostic baseline reading passage for both accent tracks",
		},
	},
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CourseDrillItem {
	pub id: &'static str,
	pub kind: CourseDrillKind,
	pub title: LocalizedText,
	pub prompt_text: &'static str,
	pub visual_notation: &'static str,
	pub focus_words: &'static [&'static str],
	pub expected_contour: ExpectedContour,
	pub coaching_note: LocalizedText,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CourseUnit {
	pub id: &'static str,
	pub unit_number: u8,
	pub accent: TargetAccent,
	pub phase: CoursePhase,
	pub title: LocalizedText,
	pub subtitle: LocalizedText,
	pub lesson_summary: LocalizedText,
	pub key_rule: LocalizedText,
	pub source_attribution: &'static str,
	pub drills: &'static [CourseDrillItem],
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CourseDrillProgress {
	pub drill_id: String,
	pub accent: TargetAccent,
	pub unit_id: String,
	pub best_score: f32,
	pub attempts: u32,
	pub passed: bool,
	pub last_practiced_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CourseDrillEvaluation {
	pub pronunciation_score: f32,
	pub contour_matched: Option<bool>,
	pub ending_contour: Option<EndingContour>,
	pub overall_score: f32,
	pub passed: bool,
}

const US_U0_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u0_d1",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "北風與太陽（開篇）",
			zh_cn: "北风与太阳（开篇）",
			en: "The North Wind and the Sun (Opening)",
		},
		prompt_text: "The North Wind and the Sun were disputing which was the stronger, when a traveler came along wrapped in a warm cloak.",
		visual_notation: "The NORTH WIND / and the SUN / were disPUting which was the STRONger, / when a TRAveler came aLONG / WRAPPED in a WARM CLOAK. ↘",
		focus_words: &["North", "stronger", "traveler", "warm", "cloak"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "先用平常最自然的語速朗讀，觀察捲舌音 /ɹ/、咬舌音 /θ/ 與句尾降調是否穩定。",
			zh_cn: "先用平时最自然的语速朗读，观察卷舌音 /ɹ/、咬舌音 /θ/ 与句尾降调是否稳定。",
			en: "Read at your natural pace to benchmark rhotic /ɹ/, dental /θ/, and phrase-final falling pitch.",
		},
	},
	CourseDrillItem {
		id: "us_u0_d2",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "北風與太陽（約定）",
			zh_cn: "北风与太阳（约定）",
			en: "The North Wind and the Sun (Agreement)",
		},
		prompt_text: "They agreed that the one who first succeeded in making the traveler take his cloak off should be considered stronger than the other.",
		visual_notation: "They aGREED / that the ONE who FIRST sucCEEded / in MAking the TRAveler take his CLOAK off / should be conSIdered STRONger than the Other. ↘",
		focus_words: &["agreed", "first", "succeeded", "considered", "other"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "留意濁咬舌音 they、that、other 與 -ed 字尾 agreed、succeeded、considered 的自然銜接。",
			zh_cn: "留意浊咬舌音 they、that、other 与 -ed 词尾 agreed、succeeded、considered 的自然衔接。",
			en: "Notice voiced /ð/ in they, that, other alongside -ed endings in agreed, succeeded, and considered.",
		},
	},
	CourseDrillItem {
		id: "us_u0_d3",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "美式重音與彈舌音探針",
			zh_cn: "美式重音与闪音探针",
			en: "American Stress and Flap Probe",
		},
		prompt_text: "Peter bought a better water bottle before his afternoon meeting downtown.",
		visual_notation: "PE[ɾ]er BOUGHT a BE[ɾ]er WA[ɾ]er BO[ɾ]le / before his afterNOON MEE[ɾ]ing downTOWN. ↘",
		focus_words: &["Peter", "better", "water", "bottle", "meeting"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "這句集中測試美式母音間彈舌音 [ɾ]、雙母音與複音節重音位置。",
			zh_cn: "这句集中测试美式元音间闪音 [ɾ]、双元音与多音节重音位置。",
			en: "This diagnostic checks intervocalic American flap [ɾ], vowel clarity, and compound stress.",
		},
	},
	CourseDrillItem {
		id: "us_u0_d4",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "美式母音與疑問升調探針",
			zh_cn: "美式元音与疑问升调探针",
			en: "American Vowel and Rising Question Probe",
		},
		prompt_text: "Did you pack the green jacket and the thick leather gloves for the trip?",
		visual_notation: "Did‿you PACK / the GREEN JAcket / and the THICK LEAther GLOVES / for the TRIP? ↗",
		focus_words: &["pack", "green", "thick", "leather", "trip"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "一次檢查 /æ/（pack）、/iː/（green）、/ɪ/（thick、trip）以及一般疑問句尾聲上揚。",
			zh_cn: "一次检查 /æ/（pack）、/iː/（green）、/ɪ/（thick、trip）以及一般疑问句句尾上扬。",
			en: "Probes /æ/ (pack), /iː/ (green), /ɪ/ (thick, trip), dental fricatives, and yes/no rising pitch.",
		},
	},
];

const US_U1_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u1_d1",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "陳述句階梯降調",
			zh_cn: "陈述句阶梯降调",
			en: "Statement Staircase Fall",
		},
		prompt_text: "Our team finished the quarterly report before lunch.",
		visual_notation: "Our TEAM ── FINished the QUARterly rePORT ── before LUNCH. ↘",
		focus_words: &["team", "finished", "quarterly", "report", "lunch"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "音高在最後一個實詞 lunch 抬高後俐落滑降，傳達肯定與完結感。",
			zh_cn: "音高在最后一个实词 lunch 抬高后利落滑降，传达肯定与完结感。",
			en: "Step up slightly onto the final content word lunch, then glide cleanly downward to signal completion.",
		},
	},
	CourseDrillItem {
		id: "us_u1_d2",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "一般疑問句尾端上揚",
			zh_cn: "一般疑问句尾端上扬",
			en: "Yes/No Question Rising Tail",
		},
		prompt_text: "Are you taking the early train to Seattle tomorrow?",
		visual_notation: "Are you TAking the EARly TRAIN to SeATtle toMORrow? ↗",
		focus_words: &["taking", "early", "train", "Seattle", "tomorrow"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "從最後一個重讀音節 -MOR- 開始往上攀升，並一路延伸到句尾 -row。",
			zh_cn: "从最后一个重读音节 -MOR- 开始往上攀升，并一路延伸到句尾 -row。",
			en: "Launch the rise on the final stressed syllable -MOR- and sustain the upward glide through -row.",
		},
	},
	CourseDrillItem {
		id: "us_u1_d3",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "Wh- 疑問句自然降調",
			zh_cn: "Wh- 疑问句自然降调",
			en: "Information Question Falling Pitch",
		},
		prompt_text: "Where did they move the design review meeting?",
		visual_notation: "WHERE did they MOVE / the deSIGN reVIEW MEEting? ↘",
		focus_words: &["Where", "move", "design", "review", "meeting"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "美式 Wh- 問句不收高音，最後在 MEE- 達到重心後向 -ting 穩定降落。",
			zh_cn: "美式 Wh- 问句不收高音，最后在 MEE- 达到重心后向 -ting 稳定降落。",
			en: "American wh-questions end with a fall; peak on MEE- and drop smoothly through -ting.",
		},
	},
	CourseDrillItem {
		id: "us_u1_d4",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "對比焦點音高拉抬",
			zh_cn: "对比焦点音高拉抬",
			en: "Contrastive Pitch Peak",
		},
		prompt_text: "I ordered the iced coffee, not the hot tea.",
		visual_notation: "I ORdered the ↑ICED COFfee, / NOT the ↑HOT TEA. ↘",
		focus_words: &["ordered", "iced", "coffee", "hot", "tea"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "將音高明顯推上 iced 與 hot 兩個對比關鍵詞，句尾仍在 tea 穩穩落回低音。",
			zh_cn: "将音高明显推上 iced 与 hot 两个对比关键词，句尾仍在 tea 稳稳落回低音。",
			en: "Lift pitch clearly onto the contrasted words iced and hot, then close with a firm fall on tea.",
		},
	},
];

const US_U2_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u2_d1",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "複合名詞與形容詞片語對比（一）",
			zh_cn: "复合名词与形容词短语对比（一）",
			en: "Compound Noun vs. Phrase Stress I",
		},
		prompt_text: "We ate a hot dog outside while watching a hot dog rest in the shade.",
		visual_notation: "We ate a HOT dog outSIDE / while WATCHing a hot DOG rest in the SHADE. ↘",
		focus_words: &["hot", "dog", "outside", "watching", "shade"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "食物「熱狗」重音落在第一字 HOT dog；「覺得熱的狗」則把較強重音放在名詞 DOG。",
			zh_cn: "食物“热狗”重音落在第一词 HOT dog；“觉得热的狗”则把更强重音放在名词 DOG。",
			en: "Stress the first element in the compound HOT dog (food), and the noun in the phrase hot DOG.",
		},
	},
	CourseDrillItem {
		id: "us_u2_d2",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "複合名詞與形容詞片語對比（二）",
			zh_cn: "复合名词与形容词短语对比（二）",
			en: "Compound Noun vs. Phrase Stress II",
		},
		prompt_text: "They built a small greenhouse right behind the green house on the corner.",
		visual_notation: "They built a small GREENhouse / right beHIND the green HOUSE on the CORner. ↘",
		focus_words: &["small", "greenhouse", "behind", "green", "house"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "溫室 GREENhouse 靠前重音拉長並提高音高；綠色房子 green HOUSE 則在 HOUSE 上給出主重音。",
			zh_cn: "温室 GREENhouse 靠前重音拉长并提高音高；绿色房子 green HOUSE 则在 HOUSE 上给出主重音。",
			en: "Make GREEN- longer and higher in GREENhouse, then shift primary weight onto HOUSE in green HOUSE.",
		},
	},
	CourseDrillItem {
		id: "us_u2_d3",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "名動異音雙音節重音轉移",
			zh_cn: "名动异音双音节重音转移",
			en: "Noun-Verb Stress Shift",
		},
		prompt_text: "Please record the rehearsal so we can keep an accurate record of the pacing.",
		visual_notation: "Please reCORD the reHEARsal / so we can KEEP an ACcurate REcord of the PAcing. ↘",
		focus_words: &["record", "rehearsal", "accurate", "pacing"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "動詞 reCORD 重音在第二音節且第一音節輕化；名詞 REcord 重音在第一音節且母音飽滿。",
			zh_cn: "动词 reCORD 重音在第二音节且第一音节弱化；名词 REcord 重音在第一音节且元音饱满。",
			en: "Stress the second syllable in verb reCORD with a reduced prefix, and the first syllable in noun REcord.",
		},
	},
	CourseDrillItem {
		id: "us_u2_d4",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "多音節字尾重音定位",
			zh_cn: "多音节词尾重音定位",
			en: "Multisyllabic Suffix Stress",
		},
		prompt_text: "Her clear presentation explained the technical specification with remarkable clarity.",
		visual_notation: "Her clear presenTAtion / exPLAINED the TECHnical specifiCAtion / with reMARkable CLArity. ↘",
		focus_words: &["presentation", "technical", "specification", "remarkable", "clarity"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "-tion 字尾前一個音節必重讀（presenTAtion、specifiCAtion），其餘音節保持輕短。",
			zh_cn: "-tion 词尾前一个音节必重读（presenTAtion、specifiCAtion），其余音节保持轻短。",
			en: "Anchor primary stress directly before -tion (presenTAtion, specifiCAtion) and keep unstressed syllables light.",
		},
	},
];

const US_U3_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u3_d1",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "重音節拍與功能詞壓縮",
			zh_cn: "重音节拍与功能词压缩",
			en: "Stress-Timed Beats and Function Compression",
		},
		prompt_text: "Cats chase mice, and the nimble cats will quickly chase the nervous mice.",
		visual_notation: "CATS CHASE MICE, / and the NIMble CATS will QUICKly CHASE the NERvous MICE. ↘",
		focus_words: &["Cats", "chase", "mice", "nimble", "quickly", "nervous"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "把 and、the、will 輕輕壓縮在重音節拍之間，不要每個單字都念成一樣長。",
			zh_cn: "把 and、the、will 轻轻压缩在重音节拍之间，不要每个单词都念成一样长。",
			en: "Tuck and, the, and will lightly between stressed beats instead of giving every word equal length.",
		},
	},
	CourseDrillItem {
		id: "us_u3_d2",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "意群切分與自然換氣",
			zh_cn: "意群切分与自然换气",
			en: "Thought Groups and Natural Pausing",
		},
		prompt_text: "After checking the forecast, Maya packed an umbrella, locked the balcony door, and walked to the station.",
		visual_notation: "After CHECKing the FOREcast, / MAya PACKED an umBRELla, / LOCKED the BALcony DOOR, / and WALKED to the STAtion. ↘",
		focus_words: &["checking", "forecast", "umbrella", "balcony", "station"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "每個斜線處做短暫停頓並讓該意群的最後一個實詞承載焦點，前三組微揚、最後一組降調。",
			zh_cn: "每个斜线处做短暂顿挫并让该意群的最后一个实词承载焦点，前三组微扬、最后一组降调。",
			en: "Pause briefly at each slash, highlight one focus word per group, and save the full fall for station.",
		},
	},
	CourseDrillItem {
		id: "us_u3_d3",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "實詞突顯與虛詞輕滑",
			zh_cn: "实词凸显与虚词轻滑",
			en: "Content Peaks Over Function Valleys",
		},
		prompt_text: "We need to send a copy of the contract to the client by Friday.",
		visual_notation: "We NEED to SEND a COpy of the CONtract / to the CLIent by FRIday. ↘",
		focus_words: &["need", "send", "copy", "contract", "client", "Friday"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "to、a、of、the、by 放輕縮短，把音量與時長都留給六個實詞節點。",
			zh_cn: "to、a、of、the、by 放轻缩短，把音量与时长都留给六个实词节点。",
			en: "Keep to, a, of, the, and by brief and quiet so the six content words carry the melody.",
		},
	},
	CourseDrillItem {
		id: "us_u3_d4",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "列舉項目的節奏與語調",
			zh_cn: "列举项目的节奏与语调",
			en: "Series Rhythm and Closed-List Pitch",
		},
		prompt_text: "The workshop covers clear pacing, crisp endings, smooth linking, and confident delivery.",
		visual_notation: "The WORKshop COvers / clear PAcing ↗ / crisp ENdings ↗ / smooth LINking ↗ / and CONfident deLIvery. ↘",
		focus_words: &["workshop", "pacing", "endings", "linking", "delivery"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "列舉前三項收尾微微上揚表示還沒說完，最後一項 delivery 明確下降收尾。",
			zh_cn: "列举前三项收尾微微上扬表示还没说完，最后一项 delivery 明确下降收尾。",
			en: "Lift slightly on each non-final item to signal continuation, then fall decisively on delivery.",
		},
	},
];

const US_U4_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u4_d1",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "子音接母音連音（C+V）",
			zh_cn: "辅音接元音连读（C+V）",
			en: "Consonant-to-Vowel Linking",
		},
		prompt_text: "Turn off the lamp and pick up an apple on your way out.",
		visual_notation: "Tur‿noff the LAM‿pand / pi‿cku‿pa‿nAPple / on your way OUT. ↘",
		focus_words: &["Turn", "off", "pick", "apple", "out"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "把前字字尾子音借給下一個母音起頭的字，讓 turn off 聽起來像 tur-noff、pick up an apple 一氣呵成。",
			zh_cn: "把前词词尾辅音借给下一个元音开头的词，让 turn off 听起来像 tur-noff、pick up an apple 一气呵成。",
			en: "Carry final consonants across word boundaries so turn off sounds like tur-noff with no glottal stop.",
		},
	},
	CourseDrillItem {
		id: "us_u4_d2",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "同音子音合併延長（C+C）",
			zh_cn: "相同辅音合并延长（C+C）",
			en: "Identical Consonant Gemination",
		},
		prompt_text: "We booked a black cab and shared some warm muffins at the bus stop.",
		visual_notation: "We BOOKED a bla[kː]ab / and SHARED some war[mː]uffins / at the bu[sː]top. ↘",
		focus_words: &["black", "cab", "warm", "muffins", "bus", "stop"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "相鄰相同子音（black cab、warm muffins、bus stop）不重複爆破兩次，而是停頓延長成單一長音。",
			zh_cn: "相邻相同辅音（black cab、warm muffins、bus stop）不重复爆破两次，而是延长融合为单个长音。",
			en: "Hold shared consonants once across the boundary (black cab, warm muffins, bus stop) without releasing twice.",
		},
	},
	CourseDrillItem {
		id: "us_u4_d3",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "母音接母音過渡滑音（/w/ 與 /j/）",
			zh_cn: "元音接元音过渡滑音（/w/ 与 /j/）",
			en: "Vowel-to-Vowel Glides (/w/ and /j/)",
		},
		prompt_text: "Do all of you see a clear way to go outside right now?",
		visual_notation: "Do[w]ALL of you / see[j]a CLEAR WAY / to go[w]outSIDE right NOW? ↗",
		focus_words: &["Do", "all", "see", "go", "outside"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "圓唇母音後接母音自然滑出微弱 /w/（do_all、go_outside），展唇母音後滑出 /j/（see_a），切忌生硬斷氣。",
			zh_cn: "圆唇元音后接元音自然滑出轻微 /w/（do_all、go_outside），展唇元音后滑出 /j/（see_a），避免喉塞断开。",
			en: "Glide smoothly with a light /w/ after rounded vowels (do all, go outside) and /j/ after spread vowels (see a).",
		},
	},
	CourseDrillItem {
		id: "us_u4_d4",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "顎化同化連音（did you / want you）",
			zh_cn: "腭化同化连读（did you / want you）",
			en: "Palatalization Linking",
		},
		prompt_text: "Did you hear what I told you, or would you like me to meet you downstairs?",
		visual_notation: "Di[dʒ]u HEAR what I tol[dʒ]u, / or woul[dʒ]u LIKE me to mee[tʃ]u downSTAIRS? ↗",
		focus_words: &["Did", "told", "would", "meet", "downstairs"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "/d/ 遇上 you 順滑融合為 /dʒ/，/t/ 遇上 you 融合為 /tʃ/，這是自然美式口語的核心流暢感。",
			zh_cn: "/d/ 遇上 you 顺滑融合为 /dʒ/，/t/ 遇上 you 融合为 /tʃ/，这是自然美式口语的核心流畅感。",
			en: "Blend /d/ + you into a smooth /dʒ/ and /t/ + you into /tʃ/ without over-articulating each boundary.",
		},
	},
];

const US_U5_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u5_d1",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "美式低母音三角：/æ/、/ɑː/ 與 /ʌ/",
			zh_cn: "美式低元音三角：/æ/、/ɑː/ 与 /ʌ/",
			en: "American Low Vowel Triangle (/æ/, /ɑː/, /ʌ/)",
		},
		prompt_text: "Sam dropped his black backpack beside the calm dock and grabbed a cup of lunch.",
		visual_notation: "S[æ]m dr[ɑ]pped his bl[æ]ck b[æ]ckp[æ]ck / beside the c[ɑ]lm d[ɑ]ck / and gr[æ]bbed a c[ʌ]p of l[ʌ]nch. ↘",
		focus_words: &["Sam", "black", "calm", "dock", "cup", "lunch"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "/æ/ 嘴角往兩側拉開下巴壓低，/ɑː/ 口腔縱向打開放鬆，/ʌ/ 則短促居中不張大。",
			zh_cn: "/æ/ 嘴角向两侧拉开下巴压低，/ɑː/ 口腔纵向打开放松，/ʌ/ 则短促居中不张大。",
			en: "Spread and drop the jaw for /æ/ (black), open deeply for /ɑː/ (calm, dock), and relax centrally for /ʌ/ (cup).",
		},
	},
	CourseDrillItem {
		id: "us_u5_d2",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "緊母音 /iː/ 對比鬆母音 /ɪ/",
			zh_cn: "紧元音 /iː/ 对比松元音 /ɪ/",
			en: "Tense /iː/ vs. Lax /ɪ/",
		},
		prompt_text: "Please sit in the clean window seat and keep your ticket slip nearby.",
		visual_notation: "Pl[iː]se s[ɪ]t in the cl[iː]n window s[iː]t / and k[iː]p your t[ɪ]cket sl[ɪ]p nearby. ↘",
		focus_words: &["sit", "clean", "seat", "keep", "ticket", "slip"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "區分 sit 與 seat 不能只靠長短，/iː/ 嘴唇微展舌位高緊，/ɪ/ 雙唇與舌面明顯放鬆下沉。",
			zh_cn: "区分 sit 与 seat 不能只靠长短，/iː/ 嘴唇微展舌位高紧，/ɪ/ 双唇与舌面明显放松下沉。",
			en: "Contrast vowel quality as well as length: tense spread /iː/ in seat vs. relaxed lower /ɪ/ in sit and slip.",
		},
	},
	CourseDrillItem {
		id: "us_u5_d3",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "緊圓唇 /uː/ 對比鬆圓唇 /ʊ/",
			zh_cn: "紧圆唇 /uː/ 对比松圆唇 /ʊ/",
			en: "Tense /uː/ vs. Lax /ʊ/",
		},
		prompt_text: "Luke put the blue cookbook beside the wooden stool in the sunny room.",
		visual_notation: "L[uː]ke p[ʊ]t the bl[uː] c[ʊ]kb[ʊ]k / beside the w[ʊ]den st[uː]l / in the sunny r[uː]m. ↘",
		focus_words: &["Luke", "put", "blue", "cookbook", "wooden", "stool"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "/uː/ 雙唇集中向前撮圓拉長；/ʊ/（put、cookbook、wooden）嘴唇微鬆、口腔稍寬、音色短促。",
			zh_cn: "/uː/ 双唇集中向前撮圆拉长；/ʊ/（put、cookbook、wooden）嘴唇微松、口腔稍宽、音色短促。",
			en: "Tightly round and lengthen /uː/ (Luke, blue, stool), while keeping /ʊ/ (put, cookbook, wooden) relaxed and brief.",
		},
	},
	CourseDrillItem {
		id: "us_u5_d4",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "美式 R 化母音（/ɝ/, /ɑɹ/, /ɔɹ/）",
			zh_cn: "美式 R 化元音（/ɝ/, /ɑɹ/, /ɔɹ/）",
			en: "American R-Colored Vowels",
		},
		prompt_text: "Her early work near the harbor earned warm praise from the entire board.",
		visual_notation: "H[ɝ] [ɝ]ly w[ɝ]k n[ɪɹ] the h[ɑɹ]bor / [ɝ]ned w[ɔɹ]m praise from the entire b[ɔɹ]d. ↘",
		focus_words: &["early", "work", "harbor", "earned", "warm", "board"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "美式 R 化母音在發母音當下就讓舌體後縮微捲，避免先發平母音最後才補捲舌。",
			zh_cn: "美式 R 化元音在发元音当下就让舌体后缩微卷，避免先发平元音最后才补卷舌。",
			en: "Color the vowel with rhoticity immediately so early, work, harbor, and board sound fused rather than split.",
		},
	},
];

const US_U6_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u6_d1",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "重讀起首送氣音 [tʰ]",
			zh_cn: "重读词首送气音 [tʰ]",
			en: "Aspirated Initial [tʰ]",
		},
		prompt_text: "Tina took two tall tickets to the downtown theater tonight.",
		visual_notation: "[tʰ]Ina [tʰ]OOK [tʰ]WO [tʰ]ALL [tʰ]Ickets / to the down[tʰ]OWN theater [tʰ]oNIGHT. ↘",
		focus_words: &["Tina", "took", "two", "tall", "tickets", "tonight"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "當 T 位於詞首或重讀音節開頭時，舌尖彈開上齒齦並帶出清楚氣流送氣 [tʰ]。",
			zh_cn: "当 T 位于词首或重读音节开头时，舌尖弹开上齿龈并带出清晰气流送气 [tʰ]。",
			en: "Release a crisp puff of air on every stressed syllable-initial /t/ in Tina, took, two, tall, and tickets.",
		},
	},
	CourseDrillItem {
		id: "us_u6_d2",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "母音間美式彈舌音 [ɾ]",
			zh_cn: "元音间美式闪音 [ɾ]",
			en: "Intervocalic American Flap [ɾ]",
		},
		prompt_text: "Wait a little longer for the hot water heater to settle down.",
		visual_notation: "Wai[ɾ]‿a LI[ɾ]le LONger / for the hot WA[ɾ]er HEA[ɾ]er / to SE[ɾ]le DOWN. ↘",
		focus_words: &["Wait", "little", "water", "heater", "settle"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "當 T 夾在母音間且後方非重讀時，舌尖快速輕拍上齒齦一次發出輕濁音 [ɾ]，不可僵硬爆破。",
			zh_cn: "当 T 夹在元音间且后方非重读时，舌尖快速轻拍上齿龈一次发出轻浊音 [ɾ]，不可僵硬爆破。",
			en: "Tap the alveolar ridge once lightly for [ɾ] in wait a, little, water, heater, and settle.",
		},
	},
	CourseDrillItem {
		id: "us_u6_d3",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "句尾與音節尾收氣不爆破 [t̚ / ʔ]",
			zh_cn: "句尾与音节尾收气不爆破 [t̚ / ʔ]",
			en: "Held and Glottalized Final T",
		},
		prompt_text: "That bright student kept his notebook right next to the exit gate.",
		visual_notation: "Tha[t̚] brigh[t̚] STUden[t̚] / kep[t̚] his NOTEbook righ[t̚] next to the EXi[t̚] ga[t̚]e. ↘",
		focus_words: &["bright", "student", "kept", "right", "exit", "gate"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "字尾 T 放在子音前或句尾時，舌尖到位停住截斷氣流即可，不要多加「特」的多餘母音。",
			zh_cn: "词尾 T 放在辅音前或句尾时，舌尖到位停住截断气流即可，不要多加“特”的多余元音。",
			en: "Stop the airflow cleanly on final T without releasing a heavy puff or adding an extra trailing vowel.",
		},
	},
	CourseDrillItem {
		id: "us_u6_d4",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "N 後輕化省音 T（interview / internet）",
			zh_cn: "N 后弱化省音 T（interview / internet）",
			en: "Silent T After N",
		},
		prompt_text: "The international interview aired on the internet twenty minutes after center stage closed.",
		visual_notation: "The in(t)erNAtional IN(t)erview / aired on the IN(t)ernet TWEN(t)y minutes / after CEN(t)er stage CLOSED. ↘",
		focus_words: &["international", "interview", "internet", "twenty", "center"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "美式口語中，重讀母音後接 nt 再接非重讀母音時，T 常與 N 融合弱化（in-erview、twen-y）。",
			zh_cn: "美式口语中，重读元音后接 nt 再接非重读元音时，T 常与 N 融合弱化（in-erview、twen-y）。",
			en: "In natural American speech, /t/ after /n/ before an unstressed vowel softens smoothly in interview, internet, twenty, and center.",
		},
	},
];

const US_U7_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u7_d1",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "美式詞首聚攏舌位 /ɹ/",
			zh_cn: "美式词首聚拢舌位 /ɹ/",
			en: "Initial Bunched American /ɹ/",
		},
		prompt_text: "Rachel wrote a reliable route review before her road trip across Oregon.",
		visual_notation: "[ɹ]Achel [ɹ]OTE a [ɹ]eLIable [ɹ]OUTE [ɹ]eVIEW / before her [ɹ]OAD t[ɹ]ip across O[ɹ]egon. ↘",
		focus_words: &["Rachel", "wrote", "reliable", "route", "review", "road"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "發美式 /ɹ/ 時舌中後段微隆緊收、兩側輕貼上臼齒，舌尖懸空絕不碰上顎，唇形略向前收圓。",
			zh_cn: "发美式 /ɹ/ 时舌中后段微隆收紧、两侧轻贴上臼齿，舌尖悬空绝不碰上腭，唇形略向前收圆。",
			en: "Bunch the tongue body back with sides against upper molars and tip free; never touch the roof of the mouth.",
		},
	},
	CourseDrillItem {
		id: "us_u7_d2",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "子音叢集中的 /ɹ/ 與 /l/ 對比",
			zh_cn: "辅音丛集中的 /ɹ/ 与 /l/ 对比",
			en: "Consonant Cluster /ɹ/ vs. /l/",
		},
		prompt_text: "Claire brought fresh glass plates and crisp green plums to the picnic.",
		visual_notation: "C[l]aire b[ɹ]ought f[ɹ]esh g[l]ass p[l]ates / and c[ɹ]isp g[ɹ]een p[l]ums / to the PICnic. ↘",
		focus_words: &["Claire", "brought", "glass", "plates", "crisp", "plums"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "發 gl、pl 等 L 叢集時舌尖明確點上齒齦；發 br、fr、cr、gr 等 R 叢集時舌尖提前懸空回縮。",
			zh_cn: "发 gl、pl 等 L 丛集时舌尖明确抵上齿龈；发 br、fr、cr、gr 等 R 丛集时舌尖提前悬空回缩。",
			en: "Anchor the tongue tip on the ridge for L clusters (glass, plates, plums) and pull it back for R clusters (brought, crisp).",
		},
	},
	CourseDrillItem {
		id: "us_u7_d3",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "音節尾暗 L [ɫ]（舌背下壓回拉）",
			zh_cn: "音节尾暗 L [ɫ]（舌背下压回拉）",
			en: "Word-Final Dark L [ɫ]",
		},
		prompt_text: "Paul will call the local hotel before the full snowfall begins.",
		visual_notation: "Pau[ɫ] wi[ɫ] ca[ɫ] the LOca[ɫ] hoTE[ɫ] / before the fu[ɫ] SNOWfa[ɫ] beGINS. ↘",
		focus_words: &["Paul", "call", "local", "hotel", "full", "snowfall"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "字尾暗 L [ɫ] 先帶出舌根微向後抬的共鳴，再讓舌尖輕觸齒齦，切忌完全漏掉發成純母音 o。",
			zh_cn: "词尾暗 L [ɫ] 先带出舌根微向后抬的共鸣，再让舌尖轻触齿龈，切忌完全漏掉发成纯元音 o。",
			en: "Add back-of-tongue velar resonance before touching the ridge for dark [ɫ] in Paul, call, hotel, and full.",
		},
	},
	CourseDrillItem {
		id: "us_u7_d4",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "高難度 R+L 連續組合（world / curl / pearl）",
			zh_cn: "高难度 R+L 连续组合（world / curl / pearl）",
			en: "Challenging R+L Sequences",
		},
		prompt_text: "The pearl diver traveled around the world and watched each curling swirl of water.",
		visual_notation: "The p[ɝɫ] DIver TRAveled around the w[ɝɫ]d / and watched each c[ɝl]ing sw[ɝɫ] of WA[ɾ]er. ↘",
		focus_words: &["pearl", "world", "curling", "swirl", "water"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "把 world、pearl、swirl 拆成兩步慢練：先穩穩發出 /ɝ/，再順滑把舌尖往前帶上齒齦收暗 L。",
			zh_cn: "把 world、pearl、swirl 拆成两步慢练：先稳稳发出 /ɝ/，再顺滑把舌尖往前带上齿龈收暗 L。",
			en: "Split world, pearl, and swirl into a smooth two-step glide: hold /ɝ/ first, then lift the tip into dark [ɫ].",
		},
	},
];

const US_U8_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u8_d1",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "高頻功能詞央母音弱化（to / for / can / of）",
			zh_cn: "高频功能词央元音弱化（to / for / can / of）",
			en: "Function Word Schwa Reductions",
		},
		prompt_text: "We can grab a cup of tea for the ride to the studio.",
		visual_notation: "We [kən] GRAB [ə] CUP [əv] TEA / [fɚ] the RIDE [tə] the STUdio. ↘",
		focus_words: &["can", "cup", "tea", "ride", "studio"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "肯定句中的 can 弱化成 /kən/，for 縮成 /fɚ/，to 縮成 /tə/，of 縮成 /əv/，流暢度立刻提升。",
			zh_cn: "肯定句中的 can 弱化成 /kən/，for 缩成 /fɚ/，to 缩成 /tə/，of 缩成 /əv/，流畅度立刻提升。",
			en: "Reduce can (/kən/), for (/fɚ/), to (/tə/), and of (/əv/) so only the main nouns and verbs stand out.",
		},
	},
	CourseDrillItem {
		id: "us_u8_d2",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "代名詞 H 脫落與口語縮讀",
			zh_cn: "代词 H 脱落与口语缩读",
			en: "Pronoun H-Deletion and Contractions",
		},
		prompt_text: "Tell him we should have called her before he left the office.",
		visual_notation: "TELL‿(h)im / we SHOULDa CALLED‿(h)er / before he LEFT the OFfice. ↘",
		focus_words: &["Tell", "him", "called", "her", "office"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "非重讀的 him、her 接在動詞後常省去輕微 /h/ 直接連音（tell_im、called_er），should have 輕化為 shoulda。",
			zh_cn: "非重读的 him、her 接在动词后常省去轻微 /h/ 直接连读（tell_im、called_er），should have 弱化为 shoulda。",
			en: "Drop unstressed /h/ in him and her after verbs (tell-im, called-er) and soften should have to a smooth reduction.",
		},
	},
	CourseDrillItem {
		id: "us_u8_d3",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "過去式 -ed 三種發音規則（/t/, /d/, /ɪd/）",
			zh_cn: "过去式 -ed 三种发音规则（/t/, /d/, /ɪd/）",
			en: "Three Rules for -ed Endings",
		},
		prompt_text: "She packed her bag, planned the route, and waited until the rain stopped.",
		visual_notation: "She pack[t] her BAG, / plan[d] the ROUTE, / and wait[ɪd] until the rain stop[t]. ↘",
		focus_words: &["packed", "planned", "waited", "stopped"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "只有 t/d 結尾才多加音節 /ɪd/（waited）；清子音後發 /t/（packed、stopped），濁音後發 /d/（planned）。",
			zh_cn: "只有 t/d 结尾才多加音节 /ɪd/（waited）；清辅音后发 /t/（packed、stopped），浊音后发 /d/（planned）。",
			en: "Add an extra syllable /ɪd/ only after /t/ or /d/ (waited); keep packed and stopped single-syllable with /t/, and planned with /d/.",
		},
	},
	CourseDrillItem {
		id: "us_u8_d4",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "複數與第三人稱 -s 三種規則（/s/, /z/, /ɪz/）",
			zh_cn: "复数与第三人称 -s 三种规则（/s/, /z/, /ɪz/）",
			en: "Three Rules for -s Endings",
		},
		prompt_text: "Jack ships three heavy boxes, checks his maps, and signs all the cards.",
		visual_notation: "Jack ship[s] three heavy box[ɪz], / check[s] his map[s], / and sign[z] all the card[z]. ↘",
		focus_words: &["ships", "boxes", "checks", "maps", "signs", "cards"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "齒擦音結尾加音節 /ɪz/（boxes）；清子音後發 /s/（ships、maps）；濁音後發 /z/（signs、cards）並稍微拉長前母音。",
			zh_cn: "咝音结尾加音节 /ɪz/（boxes）；清辅音后发 /s/（ships、maps）；浊音后发 /z/（signs、cards）并略微拉长前元音。",
			en: "Use /ɪz/ after sibilants (boxes), /s/ after voiceless stops (ships, checks, maps), and voiced /z/ in signs and cards.",
		},
	},
];

const US_U9_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u9_d1",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "清咬舌音 /θ/ 對比 /s/ 實戰句",
			zh_cn: "清咬舌音 /θ/ 对比 /s/ 实战句",
			en: "Voiceless Dental /θ/ vs. /s/",
		},
		prompt_text: "I think the narrow path runs right past the silent sink by the south fence.",
		visual_notation: "I [θ]ink the narrow pa[θ] / runs right pa[s]t the [s]ilent [s]ink / by the sou[θ] fen[s]. ↘",
		focus_words: &["think", "path", "past", "sink", "south"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "發 think、path、south 時舌尖確實輕伸至上下門牙間吹氣，與 past、sink 的齒後 /s/ 明確拉開差距。",
			zh_cn: "发 think、path、south 时舌尖确实轻伸至上下门牙间吹气，与 past、sink 的齿后 /s/ 明确拉开差距。",
			en: "Bring the tongue tip cleanly to the upper teeth edge for think, path, and south, retracting only for /s/ in past and sink.",
		},
	},
	CourseDrillItem {
		id: "us_u9_d2",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "濁咬舌音 /ð/ 對比 /d/ 實戰句",
			zh_cn: "浊咬舌音 /ð/ 对比 /d/ 实战句",
			en: "Voiced Dental /ð/ vs. /d/",
		},
		prompt_text: "They decided to gather those smooth wooden boards together before dusk.",
		visual_notation: "[ð]ey [d]eci[d]ed to ga[ð]er [ð]ose smoo[ð] / woo[d]en boar[d]s toge[ð]er / before [d]usk. ↘",
		focus_words: &["They", "decided", "gather", "those", "smooth", "together"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "/ð/ 是持續震動摩擦音，不可用舌尖拍死發成 /d/；在 gather、smooth、together 中保持氣流不斷。",
			zh_cn: "/ð/ 是持续振动摩擦音，不可用舌尖堵死发成 /d/；在 gather、smooth、together 中保持气流不断。",
			en: "Keep continuous voiced friction on /ð/ in they, gather, those, smooth, and together rather than stopping airflow like /d/.",
		},
	},
	CourseDrillItem {
		id: "us_u9_d3",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "唇齒音 /v/ 對比圓唇音 /w/",
			zh_cn: "唇齿音 /v/ 对比圆唇音 /w/",
			en: "Labiodental /v/ vs. Rounded /w/",
		},
		prompt_text: "Victor wore a warm vest while driving his van down the wet valley road.",
		visual_notation: "[v]ictor [w]ore a [w]arm [v]est / [w]hile dri[v]ing his [v]an / down the [w]et [v]alley road. ↘",
		focus_words: &["Victor", "wore", "vest", "driving", "van", "wet", "valley"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "發 /v/ 上門牙輕觸下唇並振動聲帶；發 /w/ 雙唇明顯撮圓且上牙完全不碰下唇。",
			zh_cn: "发 /v/ 上门牙轻触下唇并振动声带；发 /w/ 双唇明显撮圆且上牙完全不碰下唇。",
			en: "Touch upper teeth lightly to lower lip for /v/ (Victor, vest, van, valley); round both lips freely for /w/ (wore, warm, wet).",
		},
	},
	CourseDrillItem {
		id: "us_u9_d4",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "字尾塞音乾淨收尾（杜絕額外拖音）",
			zh_cn: "词尾塞音干净收尾（杜绝额外拖音）",
			en: "Clean Final Stops Without Epenthetic Vowels",
		},
		prompt_text: "Brad checked the big map, locked the side cab, and grabbed his dark backpack.",
		visual_notation: "Bra[d] check[t] the bi[g] ma[p], / lock[t] the si[d]e ca[b], / and grabb[d] his dar[k] backpa[k]. ↘",
		focus_words: &["Brad", "big", "map", "cab", "dark", "backpack"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "華語母語者常在字尾塞音後多加「額」音（如 big-uh、map-uh）；雙唇或舌根閉合收音即停，不吐多餘母音。",
			zh_cn: "中文母语者常在词尾塞音后多加“额”音（如 big-uh、map-uh）；双唇或舌根闭合收音即停，不吐多余元音。",
			en: "Close cleanly on final /p, b, t, d, k, g/ without releasing a trailing uh-vowel; lengthen the vowel slightly before voiced stops.",
		},
	},
];

const US_U10_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "us_u10_d1",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "科技團隊每日站會同步",
			zh_cn: "技术团队每日站会同步",
			en: "Engineering Standup Flow",
		},
		prompt_text: "Yesterday I wrapped up the payment refactor, ran into a minor caching issue, and paired with Dana to get the fix ready before noon.",
		visual_notation: "YESterday I WRAPPED‿up the PAYment reFACtor, / RAN‿into a MInor CAching ISsue, / and PAIRED with DAna to get the FIX REA[ɾ]y before NOON. ↘",
		focus_words: &["wrapped", "payment", "caching", "paired", "ready", "noon"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "整合連音（wrapped up、ran into）、弱讀（to）與美式彈舌音（ready），用三個清楚意群自然輸出。",
			zh_cn: "整合连读（wrapped up、ran into）、弱读（to）与美式闪音（ready），用三个清晰意群自然输出。",
			en: "Combine C+V linking (wrapped up, ran into), weak function words, and flap [ɾ] in ready across three thought groups.",
		},
	},
	CourseDrillItem {
		id: "us_u10_d2",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "咖啡廳輕鬆日常對談",
			zh_cn: "咖啡厅轻松日常对谈",
			en: "Casual Coffee Chat",
		},
		prompt_text: "If you have a minute after the call, let's grab a quick iced latte around the corner and catch up on your weekend hike.",
		visual_notation: "If you HAVE‿a MInute after the CALL, / let's GRAB‿a quick ICED LA[ɾ]e around the CORner / and CATCH‿up on your WEEKend HIKE. ↘",
		focus_words: &["minute", "grab", "latte", "corner", "weekend", "hike"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "保持輕鬆的波浪語調，讓 have a、grab a、catch up 順暢連接，latte 使用柔和彈舌音。",
			zh_cn: "保持轻松的波浪语调，让 have a、grab a、catch up 顺畅连接，latte 使用柔和闪音。",
			en: "Keep a relaxed pitch wave, connect have a, grab a, and catch up smoothly, and use a soft flap in latte.",
		},
	},
	CourseDrillItem {
		id: "us_u10_d3",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "簡報重點與提問互動",
			zh_cn: "演示重点与提问互动",
			en: "Presentation Check-In",
		},
		prompt_text: "That chart shows a clear drop in loading time across mobile devices, so does everyone feel comfortable moving into the beta rollout?",
		visual_notation: "That CHART shows a CLEAR DROP in LOA[ɾ]ing time across MObile deVIces, / so does EVeryone feel COMfortable MOving into the BE[ɾ]a ROLLout? ↗",
		focus_words: &["chart", "loading", "devices", "comfortable", "beta", "rollout"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "前半段用穩健重音交代數據，後半段轉為詢問共識時，從 ROLLout 順暢上揚收尾。",
			zh_cn: "前半段用稳健重音交代数据，后半段转为询问共识时，从 ROLLout 顺畅上扬收尾。",
			en: "Deliver the data clause with grounded peaks, then pivot smoothly into a rising yes/no confirmation on rollout.",
		},
	},
	CourseDrillItem {
		id: "us_u10_d4",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "深度敘事與完整語調收束",
			zh_cn: "深度叙事与完整语调收束",
			en: "Connected Storytelling Capstone",
		},
		prompt_text: "When we finally reached the mountain overlook at sunset, the cold wind faded away and the whole valley glowed beneath a quiet amber sky.",
		visual_notation: "When we FInally REACHED the MOUNtain Overlook at SUNset, / the COLD WIND FA[ɾ]ed‿aWAY / and the WHOLE VAlley GLOWED / beneath a QUIet AMber SKY. ↘",
		focus_words: &["finally", "mountain", "sunset", "faded", "valley", "amber", "sky"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "綜合運用暗 L（finally、whole）、喉塞音（mountain）、彈舌音（faded）、連音與穩定的降調句尾。",
			zh_cn: "综合运用暗 L（finally、whole）、喉塞音（mountain）、闪音（faded）、连读与稳定的降调句尾。",
			en: "Bring together dark L, glottalized mountain, flapped faded, smooth linking, and a calm falling cadence on sky.",
		},
	},
];

const UK_U0_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u0_d1",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "北風與太陽（英式開篇）",
			zh_cn: "北风与太阳（英式开篇）",
			en: "The North Wind and the Sun (Opening)",
		},
		prompt_text: "The North Wind and the Sun were disputing which was the stronger, when a traveller came along wrapped in a warm cloak.",
		visual_notation: "The NO(r)TH WIND / and the SUN / were disPUting which was the STRONger, / when a TRAveller came aLONG / WRAPPED in a WA(r)M CLOAK. ↘",
		focus_words: &["North", "stronger", "traveller", "warm", "cloak"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "留意英式無捲舌長母音 North /nɔːθ/、warm /wɔːm/，以及 cloak 的英式雙母音 /əʊ/。",
			zh_cn: "留意英式无卷舌长元音 North /nɔːθ/、warm /wɔːm/，以及 cloak 的英式双元音 /əʊ/。",
			en: "Benchmark non-rhotic long /ɔː/ in North and warm, plus the modern British /əʊ/ diphthong in cloak.",
		},
	},
	CourseDrillItem {
		id: "uk_u0_d2",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "北風與太陽（英式約定）",
			zh_cn: "北风与太阳（英式约定）",
			en: "The North Wind and the Sun (Agreement)",
		},
		prompt_text: "They agreed that the one who first succeeded in making the traveller take his cloak off should be considered stronger than the other.",
		visual_notation: "They aGREED / that the ONE who FI(r)ST sucCEEded / in MAking the TRAveller take his CLOAK off / should be conSIdered STRONger than the Other. ↘",
		focus_words: &["agreed", "first", "succeeded", "considered", "other"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "觀察 first /fɜːst/、considered、stronger 與 other 結尾的無捲舌央母音 /ə/ 與 /ɜː/。",
			zh_cn: "观察 first /fɜːst/、considered、stronger 与 other 结尾的无卷舌央元音 /ə/ 与 /ɜː/。",
			en: "Check non-rhotic /ɜː/ in first and clean unstressed schwa /ə/ endings in traveller, stronger, and other.",
		},
	},
	CourseDrillItem {
		id: "uk_u0_d3",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "英式清脆 /t/ 與 BATH 母音探針",
			zh_cn: "英式清脆 /t/ 与 BATH 元音探针",
			en: "British Crisp /t/ and BATH Vowel Probe",
		},
		prompt_text: "After half past four, Peter poured a glass of hot water by the garden path.",
		visual_notation: "A[ɑː]fter ha[ɑː]lf pa[ɑː]st f[ɔː], / Pe[t]er p[ɔː]d a gla[ɑː]ss of h[ɒ]t w[ɔː][t]er / by the ga[ɑː]den pa[ɑː]th. ↘",
		focus_words: &["After", "half", "Peter", "glass", "water", "path"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "集中檢視英式長 /ɑː/（after、half、glass、path）、短圓唇 /ɒ/（hot）以及不彈舌的清脆 /t/（Peter、water）。",
			zh_cn: "集中检视英式长 /ɑː/（after、half、glass、path）、短圆唇 /ɒ/（hot）以及不闪音的清脆 /t/（Peter、water）。",
			en: "Tests British BATH /ɑː/ (after, half, glass, path), rounded LOT /ɒ/ (hot), and crisp /t/ in Peter and water.",
		},
	},
	CourseDrillItem {
		id: "uk_u0_d4",
		kind: CourseDrillKind::DiagnosticPassage,
		title: LocalizedText {
			zh_tw: "英式連音 R 與禮貌疑問探針",
			zh_cn: "英式连音 R 与礼貌疑问探针",
			en: "British Linking R and Polite Question Probe",
		},
		prompt_text: "Is your car already parked near a quiet corner of the square?",
		visual_notation: "Is your ca[r]‿already pa(r)ked / nea[r]‿a QUIet CO(r)ner / of the SQUA[ɛː]? ↗",
		focus_words: &["car", "already", "parked", "near", "corner", "square"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "parked 與 corner 的 R 不發音，但後接母音的 car already 與 near a 則自然亮出連音 R。",
			zh_cn: "parked 与 corner 的 R 不发音，但后接元音的 car already 与 near a 则自然亮出连音 R。",
			en: "Keep R silent in parked and corner, activate linking R in car already and near a, and finish with a polite rise.",
		},
	},
];

const UK_U1_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u1_d1",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "英式 Tune I 高起滑降（陳述句）",
			zh_cn: "英式 Tune I 高起滑降（陈述句）",
			en: "British Tune I Falling Statement",
		},
		prompt_text: "The morning express from Oxford arrives on platform four.",
		visual_notation: "The ˉMORning exPRESS from OXford / aRRIVES on PLATform ↘FOUR. ↘",
		focus_words: &["morning", "express", "Oxford", "arrives", "platform", "four"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英式 Tune I 從第一個重音高起並逐級微降，在最後核重音 four 俐落滑落至低音域。",
			zh_cn: "英式 Tune I 从第一个重音高起并逐级微降，在最后核重音 four 利落滑落至低音域。",
			en: "Begin high on the first stressed syllable, step gently downward, and drop decisively on the nuclear word four.",
		},
	},
	CourseDrillItem {
		id: "uk_u1_d2",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "英式 Tune II 友善升調（一般問句）",
			zh_cn: "英式 Tune II 友善升调（一般问句）",
			en: "British Tune II Rising Yes/No Question",
		},
		prompt_text: "Would you care for a fresh cup of tea before we begin?",
		visual_notation: "Would you CARE for a FRESH cup of TEA / before we be↗GIN? ↗",
		focus_words: &["care", "fresh", "cup", "tea", "begin"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "在核重音 beGIN 先微沉再輕巧上揚，展現標準英式詢問的禮貌與親切感。",
			zh_cn: "在核重音 beGIN 先微沉再轻巧上扬，展现标准英式询问的礼貌与亲切感。",
			en: "Dip slightly into the nucleus -GIN and glide smoothly upward for a warm, polite British Tune II question.",
		},
	},
	CourseDrillItem {
		id: "uk_u1_d3",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "英式核重音對比焦點",
			zh_cn: "英式核重音对比焦点",
			en: "British Nuclear Stress Placement",
		},
		prompt_text: "We booked the Tuesday concert, not the Thursday lecture.",
		visual_notation: "We BOOKED the ↘TUESday concert, / NOT the ↘THURSday lecture. ↘",
		focus_words: &["booked", "Tuesday", "concert", "Thursday", "lecture"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "核重音落在對比詞 Tuesday 與 Thursday 上，後方的 concert 與 lecture 隨即進入低平尾音。",
			zh_cn: "核重音落在对比词 Tuesday 与 Thursday 上，后方的 concert 与 lecture 随即进入低平尾音。",
			en: "Place the pitch fall on Tuesday and Thursday, letting concert and lecture stay low and de-accented in the tail.",
		},
	},
	CourseDrillItem {
		id: "uk_u1_d4",
		kind: CourseDrillKind::IntonationContour,
		title: LocalizedText {
			zh_tw: "英式委婉確認與禮貌上揚",
			zh_cn: "英式委婉确认与礼貌上扬",
			en: "Polite British Rising Confirmation",
		},
		prompt_text: "You'll let me know if the timetable changes, won't you?",
		visual_notation: "You'll let me KNOW if the TIMEtable CHANges, / ↗WON'T you? ↗",
		focus_words: &["know", "timetable", "changes", "won't"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "附加問句 won't you 採上揚語調表示真誠徵詢確認，避免硬邦邦的命令語氣。",
			zh_cn: "附加问句 won't you 采上扬语调表示真诚征询确认，避免生硬的命令语气。",
			en: "Use a genuine rising tag on won't you to invite confirmation rather than sounding commanding.",
		},
	},
];

const UK_U2_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u2_d1",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "英美異位重音核心字（一）",
			zh_cn: "英美异位重音核心词（一）",
			en: "British-Specific Word Stress I",
		},
		prompt_text: "The clever advertisement promoted a classical ballet near the railway garage.",
		visual_notation: "The CLEver adVERtisement / proMOted a CLAssical BALlet / near the RAILway GArage. ↘",
		focus_words: &["advertisement", "classical", "ballet", "railway", "garage"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英音重音落在 ad-VER-tisement、BAL-let 與 GA-rage，與美音的第三或最末音節重讀明顯不同。",
			zh_cn: "英音重音落在 ad-VER-tisement、BAL-let 与 GA-rage，与美音的第三或最末音节重读明显不同。",
			en: "Use British stress in adVERtisement, BALlet, and GArage (first syllable) rather than the American patterns.",
		},
	},
	CourseDrillItem {
		id: "uk_u2_d2",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "英美異位重音核心字（二）",
			zh_cn: "英美异位重音核心词（二）",
			en: "British-Specific Word Stress II",
		},
		prompt_text: "The heated controversy lasted an entire weekend across the university laboratory.",
		visual_notation: "The HEAted conTROversy / LASted an enTIRE weekEND / across the uniVERsity laBOratory. ↘",
		focus_words: &["controversy", "lasted", "weekend", "university", "laboratory"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英式常見 la-BO-ra-tory（四音節輕快收尾）與 week-END，留意非重讀音節俐落壓縮。",
			zh_cn: "英式常见 la-BO-ra-tory（四音节轻快收尾）与 week-END，留意非重读音节利落压缩。",
			en: "Practice British laBOratory (often four syllables, /ləˈbɒrətri/) and end-stressed weekEND.",
		},
	},
	CourseDrillItem {
		id: "uk_u2_d3",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "英式複合名詞與修飾片語對比",
			zh_cn: "英式复合名词与修饰短语对比",
			en: "British Compound vs. Descriptive Phrase",
		},
		prompt_text: "She bought a darkroom lamp inside the dark room beside the tea shop.",
		visual_notation: "She BOUGHT a DARKroom lamp / inSIDE the dark ROOM / beSIDE the TEA shop. ↘",
		focus_words: &["bought", "darkroom", "dark", "room", "tea", "shop"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "暗房 DARKroom 與茶室 TEA shop 重音在前；純形容「昏暗的房間」dark ROOM 則重音落在 ROOM。",
			zh_cn: "暗房 DARKroom 与茶室 TEA shop 重音在前；纯形容“昏暗的房间”dark ROOM 则重音落在 ROOM。",
			en: "Keep primary stress early in compounds (DARKroom, TEA shop) and shift it to the noun in dark ROOM.",
		},
	},
	CourseDrillItem {
		id: "uk_u2_d4",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "-ary / -ory 字尾英式輕音壓縮",
			zh_cn: "-ary / -ory 词尾英式轻音压缩",
			en: "British -ary and -ory Compression",
		},
		prompt_text: "The secretary checked the dictionary and wrote a brief summary for the library.",
		visual_notation: "The SEcret'ry CHECKED the DICtion'ry / and WROTE a brief SUMmary / for the LIbr'ry. ↘",
		focus_words: &["secretary", "dictionary", "summary", "library"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英音的 secretary、dictionary、library 不像美音給字尾次重音，而是把 -ary 俐落壓縮成輕短音節。",
			zh_cn: "英音的 secretary、dictionary、library 不像美音给词尾次重音，而是把 -ary 利落压缩成轻短音节。",
			en: "Compress -ary in secretary, dictionary, and library without giving it an American secondary stress.",
		},
	},
];

const UK_U3_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u3_d1",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "英式意群切分與等時重音",
			zh_cn: "英式意群切分与等时重音",
			en: "British Sense Groups and Isochrony",
		},
		prompt_text: "Before boarding the coach, Oliver checked his ticket, bought a paper, and waited by the gate.",
		visual_notation: "Before BOARding the COACH, / Ol'ver CHECKED his TIcket, / BOUGHT a PAper, / and WAIted by the GATE. ↘",
		focus_words: &["boarding", "coach", "ticket", "paper", "waited", "gate"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "讓四個意群保持均衡的節拍推進，重音音節清楚飽滿、非重音音節快速帶過。",
			zh_cn: "让四个意群保持均衡的节拍推进，重音音节清晰饱满、非重音音节快速带过。",
			en: "Move evenly across four sense groups, giving full time to stressed syllables while skimming unstressed beats.",
		},
	},
	CourseDrillItem {
		id: "uk_u3_d2",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "英式強讀與弱讀對比（at / for / from）",
			zh_cn: "英式强读与弱读对比（at / for / from）",
			en: "Strong vs. Weak Forms in Context",
		},
		prompt_text: "This parcel is for Hannah from London, though I wonder who it is really for.",
		visual_notation: "This PA(r)cel is [fə] HANnah [frəm] LONdon, / though I WONder who it is REAlly [fɔː]. ↘",
		focus_words: &["parcel", "Hannah", "London", "wonder", "really", "for"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "句中介系詞 for 弱讀成 /fə/、from 弱讀成 /frəm/；句尾懸置的 for 則必須恢復強讀 /fɔː/。",
			zh_cn: "句中介词 for 弱读成 /fə/、from 弱读成 /frəm/；句尾悬置的 for 则必须恢复强读 /fɔː/。",
			en: "Weaken mid-clause for (/fə/) and from (/frəm/), then restore the full strong form /fɔː/ on clause-final for.",
		},
	},
	CourseDrillItem {
		id: "uk_u3_d3",
		kind: CourseDrillKind::StressContrast,
		title: LocalizedText {
			zh_tw: "英式高節拍強弱交替",
			zh_cn: "英式高节拍强弱交替",
			en: "Stress-Timed Rhythm Contrast",
		},
		prompt_text: "Trains leave prompt, and the commuter trains will usually leave remarkably prompt.",
		visual_notation: "TRAINS LEAVE PROMPT, / and the comMUter TRAINS will Usually LEAVE reMARkably PROMPT. ↘",
		focus_words: &["Trains", "leave", "prompt", "commuter", "usually", "remarkably"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "前後兩半句主節拍數相近，練習在後半句流暢壓縮 and、the、will，同時保住清脆子音。",
			zh_cn: "前后两半句主节拍数相近，练习在后半句流畅压缩 and、the、will，同时保住清脆辅音。",
			en: "Keep the main beats steady across both clauses, compressing unstressed syllables cleanly without blurring consonants.",
		},
	},
	CourseDrillItem {
		id: "uk_u3_d4",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "自然口語節奏中的助動詞弱化",
			zh_cn: "自然口语节奏中的助动词弱化",
			en: "Auxiliary Weakening in Natural Rhythm",
		},
		prompt_text: "They were meant to meet us at the gallery half an hour ago.",
		visual_notation: "They [wə] MEANT [tə] MEET‿us [ət] the GAllery / HA(l)F‿[ən] OUR‿aGO. ↘",
		focus_words: &["meant", "meet", "gallery", "half", "hour", "ago"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "were /wə/、to /tə/、at /ət/、an /ən/ 全部縮成輕央母音，讓句子的英式韻律自然跳動起來。",
			zh_cn: "were /wə/、to /tə/、at /ət/、an /ən/ 全部缩成轻央元音，让句子的英式韵律自然跳动起来。",
			en: "Reduce were, to, at, and an to swift schwa forms so the stressed words carry clean British rhythm.",
		},
	},
];

const UK_U4_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u4_d1",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "英式連音 R（Linking R）",
			zh_cn: "英式连音 R（Linking R）",
			en: "British Linking R",
		},
		prompt_text: "Her car is parked near our office, just four hours away from here.",
		visual_notation: "Her ca[r]‿is pa(r)ked nea[r]‿our OFfice, / just fou[r]‿hours aWAY from HERE. ↘",
		focus_words: &["car", "parked", "near", "four", "hours", "here"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "非捲舌英音中，字尾 R 碰到下一個字開頭母音時會現身連音（car is、near our、four hours），句尾 here 則保持無捲舌。",
			zh_cn: "非卷舌英音中，词尾 R 碰到下一个词开头元音时会现身连读（car is、near our、four hours），句尾 here 则保持无卷舌。",
			en: "Pronounce linking /r/ before vowels (car is, near our, four hours) while keeping R silent before consonants and pauses (parked, here).",
		},
	},
	CourseDrillItem {
		id: "uk_u4_d2",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "英式插入 R（Intrusive R）",
			zh_cn: "英式插入 R（Intrusive R）",
			en: "British Intrusive R",
		},
		prompt_text: "I love the idea of visiting China and India in autumn for a media event.",
		visual_notation: "I LOVE the idea[r]‿of VIsiting China[r]‿and India[r]‿in AUtumn / for a media[r]‿eVENT. ↘",
		focus_words: &["idea", "China", "India", "autumn", "media", "event"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "現代標準英音常在 /ə, ɑː, ɔː/ 接母音時順勢補出輕滑的 [r]（idea_of、China_and、media_event）以消除喉塞斷層。",
			zh_cn: "现代标准英音常在 /ə, ɑː, ɔː/ 接元音时顺势补出轻滑的 [r]（idea_of、China_and、media_event）以消除喉塞断层。",
			en: "Modern SSB speakers naturally bridge /ə/ + vowel with a light intrusive /r/ in idea of, China and, and media event.",
		},
	},
	CourseDrillItem {
		id: "uk_u4_d3",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "子音接母音順滑連音（C+V）",
			zh_cn: "辅音接元音顺滑连读（C+V）",
			en: "Smooth Consonant-to-Vowel Linking",
		},
		prompt_text: "Pop in around eight and pick up an umbrella before it pours.",
		visual_notation: "Po‿pi‿naROUND‿EIGHT / and pi‿cku‿pa‿numBRELla / before‿it POURS. ↘",
		focus_words: &["Pop", "around", "eight", "pick", "umbrella", "pours"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "把字尾 /p, n, k, d/ 平穩接到後續母音開頭，同時維持英式短促俐落的母音音色。",
			zh_cn: "把词尾 /p, n, k, d/ 平稳接到后续元音开头，同时维持英式短促利落的元音音色。",
			en: "Link final consonants cleanly onto following vowels while keeping British vowel quality crisp and un-flapped.",
		},
	},
	CourseDrillItem {
		id: "uk_u4_d4",
		kind: CourseDrillKind::LinkingDrill,
		title: LocalizedText {
			zh_tw: "子音叢集省音（Elision：next day / last week）",
			zh_cn: "辅音丛集省音（Elision：next day / last week）",
			en: "Cluster Elision in Connected Speech",
		},
		prompt_text: "We finished the last draft the next day and sent the best proposal onward.",
		visual_notation: "We FInished the las(t) DRAFT / the nex(t) DAY / and SENT the bes(t) proPOsal ONward. ↘",
		focus_words: &["last", "draft", "next", "day", "best", "proposal"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "在自然語速下，三子音夾心的 /t/（last draft、next day、best proposal）可自然省略以維持連貫流暢。",
			zh_cn: "在自然语速下，三辅音夹心的 /t/（last draft、next day、best proposal）可自然省略以维持连贯流畅。",
			en: "Elide /t/ cleanly inside three-consonant clusters (last draft, next day, best proposal) for natural British fluency.",
		},
	},
];

const UK_U5_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u5_d1",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "英式 TRAP /a/ 對比 BATH /ɑː/",
			zh_cn: "英式 TRAP /a/ 对比 BATH /ɑː/",
			en: "British TRAP /a/ vs. BATH /ɑː/",
		},
		prompt_text: "Hannah sat on the damp grass and had a glass of apple juice after class.",
		visual_notation: "H[a]nnah s[a]t on the d[a]mp gr[ɑː]ss / and h[a]d a gl[ɑː]ss of [a]pple juice [ɑː]fter cl[ɑː]ss. ↘",
		focus_words: &["Hannah", "damp", "grass", "glass", "after", "class"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "現代英音 TRAP（sat、damp、apple）發短而開放的前 /a/；BATH（grass、glass、after、class）則發深後長母音 /ɑː/。",
			zh_cn: "现代英音 TRAP（sat、damp、apple）发短而开放的前 /a/；BATH（grass、glass、after、class）则发深后长元音 /ɑː/。",
			en: "Contrast short open TRAP /a/ (sat, damp, apple) with long back BATH /ɑː/ (grass, glass, after, class).",
		},
	},
	CourseDrillItem {
		id: "uk_u5_d2",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "英式短圓唇 LOT /ɒ/ 對比長圓唇 THOUGHT /ɔː/",
			zh_cn: "英式短圆唇 LOT /ɒ/ 对比长圆唇 THOUGHT /ɔː/",
			en: "British Short /ɒ/ vs. Long /ɔː/",
		},
		prompt_text: "Tom bought a hot pot of broth and walked across the quiet court at dawn.",
		visual_notation: "T[ɒ]m b[ɔː]t a h[ɒ]t p[ɒ]t of br[ɒ]th / and w[ɔː]lked acr[ɒ]ss the quiet c[ɔː]t at d[ɔː]n. ↘",
		focus_words: &["Tom", "bought", "hot", "pot", "walked", "court", "dawn"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英式 LOT（Tom、hot、pot）短促圓唇且不張大成美式 /ɑː/；THOUGHT（bought、walked、court、dawn）唇更圓且明顯拉長。",
			zh_cn: "英式 LOT（Tom、hot、pot）短促圆唇且不张大成美式 /ɑː/；THOUGHT（bought、walked、court、dawn）唇更圆且明显拉长。",
			en: "Keep LOT /ɒ/ (Tom, hot, pot) short and lightly rounded; round more tightly and lengthen THOUGHT /ɔː/ (bought, walked, dawn).",
		},
	},
	CourseDrillItem {
		id: "uk_u5_d3",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "英式長短音 /iː/ 對比 /ɪ/ 與 /uː/ 對比 /ʊ/",
			zh_cn: "英式长短音 /iː/ 对比 /ɪ/ 与 /uː/ 对比 /ʊ/",
			en: "British High Vowel Length Contrasts",
		},
		prompt_text: "She slipped her green boots beside the neat wooden bench near the deep pool.",
		visual_notation: "She sl[ɪ]pped her gr[iː]n b[uː]ts / beside the n[iː]t w[ʊ]den bench / near the d[iː]p p[uː]l. ↘",
		focus_words: &["slipped", "green", "boots", "neat", "wooden", "pool"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英式母音長度對比鮮明：green、neat、deep、pool 穩定拉長，slipped、wooden 則輕短俐落。",
			zh_cn: "英式元音长度对比鲜明：green、neat、deep、pool 稳定拉长，slipped、wooden 则轻短利落。",
			en: "Maintain clear length and tension contrast between long /iː, uː/ (green, neat, pool) and short /ɪ, ʊ/ (slipped, wooden).",
		},
	},
	CourseDrillItem {
		id: "uk_u5_d4",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "無捲舌長央母音 NURSE /ɜː/ 對比 STRUT /ʌ/",
			zh_cn: "无卷舌长央元音 NURSE /ɜː/ 对比 STRUT /ʌ/",
			en: "Non-Rhotic NURSE /ɜː/ vs. STRUT /ʌ/",
		},
		prompt_text: "The young nurse turned left at the bustling junction for her first Monday shift.",
		visual_notation: "The y[ʌ]ng n[ɜː]se t[ɜː]ned left / at the b[ʌ]stling j[ʌ]nction / for her f[ɜː]st M[ʌ]nday shift. ↘",
		focus_words: &["young", "nurse", "turned", "junction", "first", "Monday"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "nurse、turned、first 的 /ɜː/ 保持舌身平展拉長、完全不捲舌；young、junction、Monday 的 /ʌ/ 短促清亮。",
			zh_cn: "nurse、turned、first 的 /ɜː/ 保持舌身平展拉长、完全不卷舌；young、junction、Monday 的 /ʌ/ 短促清亮。",
			en: "Hold a flat, non-rhotic long /ɜː/ in nurse, turned, and first, contrasting with crisp short /ʌ/ in young and Monday.",
		},
	},
];

const UK_U6_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u6_d1",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "現代英音標誌雙母音 GOAT /əʊ/",
			zh_cn: "现代英音标志双元音 GOAT /əʊ/",
			en: "Modern British GOAT /əʊ/",
		},
		prompt_text: "Slowly fold the yellow coat and place the old note beside the phone at home.",
		visual_notation: "Sl[əʊ]ly f[əʊ]ld the yell[əʊ] c[əʊ]t / and place the [əʊ]ld n[əʊ]te / beside the ph[əʊ]ne at h[əʊ]me. ↘",
		focus_words: &["Slowly", "fold", "coat", "note", "phone", "home"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英式 GOAT 從放鬆央母音 /ə/ 起音再收向微圓 /ʊ/，起音切勿像美音般一開始就撮圓嘴巴。",
			zh_cn: "英式 GOAT 从放松央元音 /ə/ 起音再收向微圆 /ʊ/，起音切勿像美音般一开始就撮圆嘴巴。",
			en: "Start British /əʊ/ unrounded in the centre of the mouth before gliding gently toward /ʊ/ in coat, note, phone, and home.",
		},
	},
	CourseDrillItem {
		id: "uk_u6_d2",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "前滑雙母音 FACE /eɪ/ 與 PRICE /aɪ/",
			zh_cn: "前滑双元音 FACE /eɪ/ 与 PRICE /aɪ/",
			en: "Closing Diphthongs FACE /eɪ/ and PRICE /aɪ/",
		},
		prompt_text: "Jane waited by the lakeside railway station until the bright Friday twilight faded.",
		visual_notation: "J[eɪ]ne w[eɪ]ted by the l[eɪ]ks[aɪ]de r[eɪ]lw[eɪ] st[eɪ]tion / until the br[aɪ]ght Fr[aɪ]d[eɪ] tw[aɪ]l[aɪ]ght f[eɪ]ded. ↘",
		focus_words: &["Jane", "waited", "railway", "station", "bright", "Friday"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "讓 /eɪ/ 與 /aɪ/ 都有清楚的兩段滑動軌跡，避免把 station、waited 壓扁成單母音。",
			zh_cn: "让 /eɪ/ 与 /aɪ/ 都有清晰的两段滑动轨迹，避免把 station、waited 压扁成单元音。",
			en: "Give both /eɪ/ and /aɪ/ a clean upward glide so waited, railway, station, and Friday never flatten into monophthongs.",
		},
	},
	CourseDrillItem {
		id: "uk_u6_d3",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "英式向心雙母音 NEAR /ɪə/ 與現代 SQUARE /ɛː/",
			zh_cn: "英式向心双元音 NEAR /ɪə/ 与现代 SQUARE /ɛː/",
			en: "British NEAR /ɪə/ and Modern SQUARE /ɛː/",
		},
		prompt_text: "It is clear we should steer near the pier and share a spare chair by the stairs.",
		visual_notation: "It is cl[ɪə] we should st[ɪə] n[ɪə] the p[ɪə] / and sh[ɛː] a sp[ɛː] ch[ɛː] by the st[ɛː]s. ↘",
		focus_words: &["clear", "steer", "near", "pier", "share", "chair", "stairs"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "NEAR（clear、pier）滑向央母音 /ə/；現代 SSB 的 SQUARE（share、chair、stairs）則平穩拉長成無捲舌 /ɛː/。",
			zh_cn: "NEAR（clear、pier）滑向央元音 /ə/；现代 SSB 的 SQUARE（share、chair、stairs）则平稳拉长成无卷舌 /ɛː/。",
			en: "Glide toward schwa in NEAR (clear, near, pier) and hold a steady non-rhotic long /ɛː/ in SQUARE (share, chair, stairs).",
		},
	},
	CourseDrillItem {
		id: "uk_u6_d4",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "CHOICE /ɔɪ/ 與 MOUTH /aʊ/ 清楚對比",
			zh_cn: "CHOICE /ɔɪ/ 与 MOUTH /aʊ/ 清晰对比",
			en: "CHOICE /ɔɪ/ and MOUTH /aʊ/ Clarity",
		},
		prompt_text: "The loud crowd outside the royal townhouse enjoyed the joyful voice of the choir.",
		visual_notation: "The l[aʊ]d cr[aʊ]d [aʊ]tside the r[ɔɪ]al t[aʊ]nh[aʊ]se / enj[ɔɪ]ed the j[ɔɪ]ful v[ɔɪ]ce of the choir. ↘",
		focus_words: &["loud", "crowd", "royal", "townhouse", "enjoyed", "voice"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "MOUTH /aʊ/ 先大口發 /a/ 再收圓唇；CHOICE /ɔɪ/ 先圓唇起音再迅速展唇滑向 /ɪ/。",
			zh_cn: "MOUTH /aʊ/ 先大口发 /a/ 再收圆唇；CHOICE /ɔɪ/ 先圆唇起音再迅速展唇滑向 /ɪ/。",
			en: "Open cleanly into /aʊ/ (loud, crowd, townhouse) and pivot crisply from rounded /ɔ/ to /ɪ/ in royal, enjoyed, and voice.",
		},
	},
];

const UK_U7_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u7_d1",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "英式母音間清脆 /t/（絕不美式彈舌）",
			zh_cn: "英式元音间清脆 /t/（绝不美式闪音）",
			en: "Crisp Intervocalic British /t/",
		},
		prompt_text: "A little bit of butter makes the hot water kettle whistle better in winter.",
		visual_notation: "A li[t]le bit of bu[t]er / makes the hot wa[t]er ke[t]le / whistle be[t]er in win[t]er. ↘",
		focus_words: &["little", "butter", "water", "kettle", "better", "winter"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "與美音相反，現代標準英音在 little、butter、water、better 中維持清脆無聲爆破 /t/，不可濁化成 /d/ 彈舌。",
			zh_cn: "与美音相反，现代标准英音在 little、butter、water、better 中维持清脆清爆破 /t/，不可浊化成 /d/ 闪音。",
			en: "Release a clean voiceless /t/ in little, butter, water, kettle, and better rather than an American flap.",
		},
	},
	CourseDrillItem {
		id: "uk_u7_d2",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "英式字尾喉塞音 [ʔ] 的自然邊界",
			zh_cn: "英式词尾喉塞音 [ʔ] 的自然边界",
			en: "Natural Word-Final T-Glottaling Boundaries",
		},
		prompt_text: "That bright spotlight sat right outside the quiet flat before midnight.",
		visual_notation: "Tha[ʔ] brigh[ʔ] spo[ʔ]ligh[t] / sa[t] righ[ʔ] outside / the quie[ʔ] fla[t] before midnigh[t]. ↘",
		focus_words: &["bright", "spotlight", "right", "quiet", "flat", "midnight"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "現代 SSB 允許字尾 T 接子音時輕微喉塞（that bright、quiet flat），但詞中母音間仍保持清脆 /t/。",
			zh_cn: "现代 SSB 允许词尾 T 接辅音时轻微喉塞（that bright、quiet flat），但词中元音间仍保持清脆 /t/。",
			en: "Light pre-consonantal glottal reinforcement (that bright, quiet flat) is natural in modern SSB, while word-internal /t/ stays crisp.",
		},
	},
	CourseDrillItem {
		id: "uk_u7_d3",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "完全無捲舌的母音後 R（Non-Rhotic）",
			zh_cn: "完全无卷舌的元音后 R（Non-Rhotic）",
			en: "Silent Post-Vocalic R",
		},
		prompt_text: "Mark parked his dark car near the market square before the northern storm started.",
		visual_notation: "Ma[ɑː]k pa[ɑː]ked his da[ɑː]k ca[ɑː] / near the ma[ɑː]ket squa[ɛː] / before the no[ɔː]thern sto[ɔː]m sta[ɑː]ted. ↘",
		focus_words: &["Mark", "parked", "dark", "market", "storm", "started"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "母音後的 R 在子音前完全靜音並轉化為長母音，確保舌尖平放齒後，切勿在 parked、storm、started 帶出捲舌。",
			zh_cn: "元音后的 R 在辅音前完全静音并转化为长元音，确保舌尖平放齿后，切勿在 parked、storm、started 带出卷舌。",
			en: "Keep the tongue relaxed and non-rhotic on every pre-consonantal R (Mark, parked, dark, market, storm, started).",
		},
	},
	CourseDrillItem {
		id: "uk_u7_d4",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "英式 Yod 保留（new / tune / duty / studio）",
			zh_cn: "英式 Yod 保留（new / tune / duty / studio）",
			en: "British Yod Retention (/juː/)",
		},
		prompt_text: "The new student played a lovely tune in the Tuesday music studio.",
		visual_notation: "The n[juː] st[juː]dent / played a lovely t[juː]ne / in the T[juː]sday music st[juː]dio. ↘",
		focus_words: &["new", "student", "tune", "Tuesday", "studio"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英式發音在 new /njuː/、student /stjuːdənt/、tune /tjuːn/、Tuesday 保留滑音 /j/（或現代柔和 /tʃuːn/）。",
			zh_cn: "英式发音在 new /njuː/、student /stjuːdənt/、tune /tjuːn/、Tuesday 保留滑音 /j/（或现代柔和 /tʃuːn/）。",
			en: "Retain the /j/ glide in new, student, tune, Tuesday, and studio rather than dropping it as in General American.",
		},
	},
];

const UK_U8_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u8_d1",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "英式無捲舌弱讀（for /fə/, was /wəz/, from /frəm/）",
			zh_cn: "英式无卷舌弱读（for /fə/, was /wəz/, from /frəm/）",
			en: "British Non-Rhotic Weak Forms",
		},
		prompt_text: "She was looking for a quiet room from three to five for the rehearsal.",
		visual_notation: "She [wəz] LOOKing [fə]r‿a QUIet ROOM / [frəm] THREE [tə] FIVE [fə] the reHEARsal. ↘",
		focus_words: &["looking", "quiet", "room", "three", "rehearsal"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "for 在母音前連音為 /fər/、子音前弱成無捲舌 /fə/，was 與 from 同步壓縮為 /wəz/、/frəm/。",
			zh_cn: "for 在元音前连读为 /fər/、辅音前弱成无卷舌 /fə/，was 与 from 同步压缩为 /wəz/、/frəm/。",
			en: "Use non-rhotic /fə/ before consonants, linking /fər/ before vowels, and light schwa forms for was and from.",
		},
	},
	CourseDrillItem {
		id: "uk_u8_d2",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "英式詞中央母音弱化與輕尾音",
			zh_cn: "英式词中央元音弱化与轻尾音",
			en: "Unstressed Schwa and Soft Endings",
		},
		prompt_text: "A polite passenger offered an extra umbrella to the clever photographer.",
		visual_notation: "A p[ə]LITE PAsseng[ə] / OFfered [ən] EXtr[ə] umBRELl[ə] / [tə] the CLEv[ə] ph[ə]TOgraph[ə]. ↘",
		focus_words: &["polite", "passenger", "extra", "umbrella", "photographer"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "英音字尾 -er（passenger、clever、photographer）全部收成柔和無捲舌 /ə/，輕鬆不費力。",
			zh_cn: "英音词尾 -er（passenger、clever、photographer）全部收成柔和无卷舌 /ə/，轻松不费力。",
			en: "End passenger, clever, and photographer on a clean, uncurled schwa /ə/ while keeping pre-stress vowels light.",
		},
	},
	CourseDrillItem {
		id: "uk_u8_d3",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "過去式 -ed 清濁與加音節規則",
			zh_cn: "过去式 -ed 清浊与加音节规则",
			en: "British -ed Ending Voicing Rules",
		},
		prompt_text: "Arthur checked the map, booked a cab, walked home, and rested by the fire.",
		visual_notation: "A(r)thur check[t] the MAP, / book[t] a CAB, / walk[t] HOME, / and rest[ɪd] by the FIre. ↘",
		focus_words: &["checked", "booked", "walked", "rested", "fire"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "checked、booked、walked 乾脆收在 /t/ 不多音節；只有 t/d 結尾的 rested 才發兩音節 /ɪd/。",
			zh_cn: "checked、booked、walked 干脆收在 /t/ 不多音节；只有 t/d 结尾的 rested 才发两音节 /ɪd/。",
			en: "Keep checked, booked, and walked strictly one syllable ending in /t/, reserving /ɪd/ for rested.",
		},
	},
	CourseDrillItem {
		id: "uk_u8_d4",
		kind: CourseDrillKind::ReductionDrill,
		title: LocalizedText {
			zh_tw: "複數與動詞 -s 清濁與 /ɪz/ 規則",
			zh_cn: "复数与动词 -s 清浊与 /ɪz/ 规则",
			en: "British -s Ending Voicing Rules",
		},
		prompt_text: "Emma packs two small cases, checks the watches, and brings fresh figs and pears.",
		visual_notation: "Emma pack[s] two small cas[ɪz], / check[s] the watch[ɪz], / and bring[z] fresh fig[z] and pear[z]. ↘",
		focus_words: &["packs", "cases", "checks", "watches", "brings", "figs", "pears"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "清楚區分清尾 /s/（packs、checks）、加音節 /ɪz/（cases、watches）與濁尾 /z/（brings、figs、pears）。",
			zh_cn: "清晰区分清尾 /s/（packs、checks）、加音节 /ɪz/（cases、watches）与浊尾 /z/（brings、figs、pears）。",
			en: "Contrast crisp /s/ (packs, checks), extra-syllable /ɪz/ (cases, watches), and voiced /z/ (brings, figs, pears).",
		},
	},
];

const UK_U9_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u9_d1",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "咬舌音 /θ/ 與 /ð/ 英式精準發音",
			zh_cn: "咬舌音 /θ/ 与 /ð/ 英式精准发音",
			en: "Dental /θ/ and /ð/ Precision for British English",
		},
		prompt_text: "I think both brothers gathered their thick coats near the south bathhouse.",
		visual_notation: "I [θ]ink bo[θ] bro[ð]ers ga[ð]ered [ð]eir [θ]ick coats / near the sou[θ] ba[ɑː][θ]house. ↘",
		focus_words: &["think", "both", "brothers", "gathered", "thick", "south"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "保持舌尖輕觸門牙送氣或震動，同時留意 brothers、gathered 詞尾無捲舌 /əz/ 與 /əd/。",
			zh_cn: "保持舌尖轻触门牙送气或振动，同时留意 brothers、gathered 词尾无卷舌 /əz/ 与 /əd/。",
			en: "Articulate crisp /θ/ and voiced /ð/ while keeping brothers and gathered completely non-rhotic.",
		},
	},
	CourseDrillItem {
		id: "uk_u9_d2",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "唇齒音 /v/ 對比圓唇 /w/（英式詞彙）",
			zh_cn: "唇齿音 /v/ 对比圆唇 /w/（英式词汇）",
			en: "Labiodental /v/ vs. Rounded /w/",
		},
		prompt_text: "Vivian walked past the village shop wearing a warm velvet scarf in winter.",
		visual_notation: "[v]ivian [w]alked pa[ɑː]st the [v]illage shop / [w]earing a [w]arm [v]el[v]et sca[ɑː]f in [w]inter. ↘",
		focus_words: &["Vivian", "walked", "village", "wearing", "velvet", "winter"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "發 Vivian、village、velvet 上齒輕壓下唇振動聲帶；發 walked、wearing、warm、winter 則雙唇撮圓不咬唇。",
			zh_cn: "发 Vivian、village、velvet 上齿轻压下唇振动声带；发 walked、wearing、warm、winter 则双唇撮圆不咬唇。",
			en: "Keep clear upper-teeth contact for /v/ (Vivian, village, velvet) and pure lip rounding for /w/ (walked, wearing, winter).",
		},
	},
	CourseDrillItem {
		id: "uk_u9_d3",
		kind: CourseDrillKind::ConsonantDrill,
		title: LocalizedText {
			zh_tw: "戒除習慣性美式捲舌（car / park / work / bird）",
			zh_cn: "戒除习惯性美式卷舌（car / park / work / bird）",
			en: "Eliminating Unwanted Rhotic Curl",
		},
		prompt_text: "A smart red bird perched near the park gate while our car waited by the work yard.",
		visual_notation: "A sma[ɑː]t red b[ɜː]d p[ɜː]ched / near the pa[ɑː]k gate / while our ca[ɑː] waited by the w[ɜː]k ya[ɑː]d. ↘",
		focus_words: &["smart", "bird", "perched", "park", "car", "work", "yard"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "許多華語學習者切換英音時仍會在 bird、work、park 偷捲舌；練習全程讓舌尖安靜停在下門牙後方。",
			zh_cn: "许多中文学习者切换英音时仍会在 bird、work、park 偷卷舌；练习全程让舌尖安静停在下门牙后方。",
			en: "Rest the tongue tip behind the lower teeth during smart, bird, perched, park, work, and yard to avoid rhotic curl.",
		},
	},
	CourseDrillItem {
		id: "uk_u9_d4",
		kind: CourseDrillKind::MinimalPairSentence,
		title: LocalizedText {
			zh_tw: "英式短圓唇 /ɒ/ 與乾淨收尾塞音",
			zh_cn: "英式短圆唇 /ɒ/ 与干净收尾塞音",
			en: "Clean Short /ɒ/ and Crisp Final Stops",
		},
		prompt_text: "Rob dropped his pocket watch on the top cobble beside the locked clock shop.",
		visual_notation: "R[ɒ]b dr[ɒ]pped his p[ɒ]cket w[ɒ]tch / on the t[ɒ]p c[ɒ]bble / beside the l[ɒ]cked cl[ɒ]ck sh[ɒ]p. ↘",
		focus_words: &["Rob", "dropped", "pocket", "watch", "locked", "clock", "shop"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "同時鎖定兩個華語常見盲點：每個 /ɒ/ 都要短促圓唇不扁開，且字尾 /b, t, k, p/ 乾淨截音不拖母音。",
			zh_cn: "同时锁定两个中文常见盲点：每个 /ɒ/ 都要短促圆唇不扁开，且词尾 /b, t, k, p/ 干净截音不拖元音。",
			en: "Round every /ɒ/ concisely (Rob, pocket, watch, clock, shop) and close final stops cleanly without trailing vowels.",
		},
	},
];

const UK_U10_DRILLS: &[CourseDrillItem] = &[
	CourseDrillItem {
		id: "uk_u10_d1",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "倫敦職場早晨進度同步",
			zh_cn: "伦敦职场早晨进度同步",
			en: "London Workplace Standup",
		},
		prompt_text: "Morning everyone, I've sorted out the database chart, spotted a minor timing glitch, and booked a quick chat with Clara after lunch.",
		visual_notation: "MO(r)ning EVeryone, / I've SO(r)[t]ed‿out the DA[t]abase CHA[ɑː]t, / SPO[t]ed a MInor TIming GLITCH, / and BOOKED a quick CHAT with CLAra [ɑː]fter LUNCH. ↘",
		focus_words: &["sorted", "database", "chart", "spotted", "Clara", "after"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "結合清脆 /t/（sorted、spotted）、無捲舌長母音（chart、after）與穩健的英式高起降調。",
			zh_cn: "结合清脆 /t/（sorted、spotted）、无卷舌长元音（chart、after）与稳健的英式高起降调。",
			en: "Blend crisp /t/ (sorted, spotted), non-rhotic BATH/START vowels (chart, after), and grounded British Tune I pacing.",
		},
	},
	CourseDrillItem {
		id: "uk_u10_d2",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "午後茶敘與自然寒暄",
			zh_cn: "午后茶叙与自然寒暄",
			en: "Afternoon Tea Conversation",
		},
		prompt_text: "If the drizzle clears up around four, shall we wander through the park and stop by that little bookshop near the square?",
		visual_notation: "If the DRIzzle CLEA[r]s‿up aROUND FOU(r), / shall we WANder through the PA[ɑː]k / and STOP by that LI[t]le BOOKshop near the SQUA[ɛː]? ↗",
		focus_words: &["clears", "four", "wander", "park", "little", "bookshop", "square"],
		expected_contour: ExpectedContour::Rising,
		coaching_note: LocalizedText {
			zh_tw: "句中自然切換無捲舌（park、four）、清脆 /t/（little）、/ɛː/（square），並以友善英式 Tune II 升調結尾。",
			zh_cn: "句中自然切换无卷舌（park、four）、清脆 /t/（little）、/ɛː/（square），并以友善英式 Tune II 升调结尾。",
			en: "Weave together non-rhotic park and four, crisp /t/ in little, modern SQUARE /ɛː/, and a warm rising Tune II close.",
		},
	},
	CourseDrillItem {
		id: "uk_u10_d3",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "英式商務簡報與委婉收束",
			zh_cn: "英式商务演示与委婉收束",
			en: "British Presentation Wrap-Up",
		},
		prompt_text: "Overall, the autumn rollout performed rather well, though we ought to polish the onboarding notes before we launch next quarter.",
		visual_notation: "OverALL, / the AU[t]umn ROLL[əʊ]t perFO(r)med RA[ɑː]ther WELL, / though we OUGHT [tə] POlish the ONbo(r)ding N[əʊ]tes / before we LAUNCH next QUA(r)[t]er. ↘",
		focus_words: &["autumn", "rollout", "rather", "polish", "notes", "quarter"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "同時展現 GOAT /əʊ/（rollout、notes）、BATH /ɑː/（rather）、LOT /ɒ/（polish）與清脆 /t/（autumn、quarter）。",
			zh_cn: "同时展现 GOAT /əʊ/（rollout、notes）、BATH /ɑː/（rather）、LOT /ɒ/（polish）与清脆 /t/（autumn、quarter）。",
			en: "Showcase /əʊ/ (rollout, notes), /ɑː/ (rather), /ɒ/ (polish), and crisp /t/ (autumn, quarter) in fluent cadence.",
		},
	},
	CourseDrillItem {
		id: "uk_u10_d4",
		kind: CourseDrillKind::ShadowingPassage,
		title: LocalizedText {
			zh_tw: "英式連貫敘事總驗收",
			zh_cn: "英式连贯叙事总验收",
			en: "Connected British Storytelling Capstone",
		},
		prompt_text: "As the evening train glided past the harbour lights, a gentle breeze drifted across the platform and the whole coastal town fell quiet.",
		visual_notation: "As the EVening TRAIN GLIded pa[ɑː]st the HA[ɑː]bour LIGHTS, / a GENtle BREEZE DRIFted aCR[ɒ]ss the PLATform / and the H[əʊ]l C[əʊ]stal TOWN fell QUIet. ↘",
		focus_words: &["past", "harbour", "across", "platform", "whole", "coastal", "quiet"],
		expected_contour: ExpectedContour::Falling,
		coaching_note: LocalizedText {
			zh_tw: "完整融合無捲舌音系、BATH/LOT/GOAT 母音系統、連音與優雅的英式三段降調收束。",
			zh_cn: "完整融合无卷舌音系、BATH/LOT/GOAT 元音系统、连读与优雅的英式三段降调收束。",
			en: "Integrate non-rhotic length, BATH/LOT/GOAT vowels, smooth linking, and a poised falling British cadence.",
		},
	},
];

pub const US_COURSE_UNITS: &[CourseUnit] = &[
	CourseUnit {
		id: "us_u0_diagnostic",
		unit_number: 0,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Diagnostic,
		title: LocalizedText {
			zh_tw: "美式發音基線診斷",
			zh_cn: "美式发音基线诊断",
			en: "Diagnostic Baseline",
		},
		subtitle: LocalizedText {
			zh_tw: "用經典公版文本與探針句，找出你的重音、語調與音素盲點",
			zh_cn: "用经典公版文本与探针句，找出你的重音、语调与音素盲点",
			en: "Benchmark your stress, intonation, flap T, and core vowels with classic diagnostic prompts",
		},
		lesson_summary: LocalizedText {
			zh_tw: "開始系統訓練前，先錄下《北風與太陽》與兩句美式特徵探針，建立個人音高曲線與音素分數起點。",
			zh_cn: "开始系统训练前，先录下《北风与太阳》与两句美式特征探针，建立个人音高曲线与音素分数起点。",
			en: "Before training individual rules, record The North Wind and the Sun plus targeted American probes to establish your baseline.",
		},
		key_rule: LocalizedText {
			zh_tw: "不刻意放慢或字正腔圓，以你真實溝通時的自然語速與音量完成診斷。",
			zh_cn: "不刻意放慢或字正腔圆，以你真实沟通时的自然语速与音量完成诊断。",
			en: "Speak at your normal conversational speed so the baseline reflects your real-world speaking habits.",
		},
		source_attribution: "The North Wind and the Sun (Public Domain); Teaching Pronunciation with Confidence (CC BY 4.0)",
		drills: US_U0_DRILLS,
	},
	CourseUnit {
		id: "us_u1_intonation",
		unit_number: 1,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Prosody,
		title: LocalizedText {
			zh_tw: "美式語調階梯與音高曲線",
			zh_cn: "美式语调阶梯与音高曲线",
			en: "American Speech Music & Pitch Staircase",
		},
		subtitle: LocalizedText {
			zh_tw: "先學旋律再修單音：陳述降調、是非升調、Wh- 降調與對比高峰",
			zh_cn: "先学旋律再修单音：陈述降调、是非升调、Wh- 降调与对比高峰",
			en: "Master speech melody first: falling statements, rising yes/no, falling wh-questions, and contrast peaks",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英語聽起來道地與否，最大關鍵是音高階梯而非單一子音。美式語調以重音高起、階梯滑降為骨架，只在確認與列舉未完時上揚。",
			zh_cn: "英语听起来地道与否，最大关键是音高阶梯而非单一辅音。美式语调以重音高起、阶梯滑降为骨架，只在确认与列举未完时上扬。",
			en: "American speech rides a pitch staircase: step up onto key information words and glide down to close statements and wh-questions, rising on yes/no checks.",
		},
		key_rule: LocalizedText {
			zh_tw: "陳述句與 Wh- 問句收降調（↘）；一般是非問句從最後重音起升調（↗）；對比詞抬高音高。",
			zh_cn: "陈述句与 Wh- 问句收降调（↘）；一般是非问句从最后重音起升调（↗）；对比词抬高音高。",
			en: "Fall on statements and wh-questions, rise from the final stressed syllable on yes/no questions, and elevate contrasted words.",
		},
		source_attribution: "Common American English Pronunciation Patterns (CC BY 4.0); Teaching Pronunciation with Confidence (CC BY 4.0)",
		drills: US_U1_DRILLS,
	},
	CourseUnit {
		id: "us_u2_stress",
		unit_number: 2,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Prosody,
		title: LocalizedText {
			zh_tw: "單字重音與複合名詞對比",
			zh_cn: "单词重音与复合名词对比",
			en: "Word Stress & Compound Contrasts",
		},
		subtitle: LocalizedText {
			zh_tw: "掌握 HOT dog vs. hot DOG、GREENhouse vs. green HOUSE 與名動異音",
			zh_cn: "掌握 HOT dog vs. hot DOG、GREENhouse vs. green HOUSE 与名动异音",
			en: "Distinguish compounds from descriptive phrases and master noun-verb stress shifts",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英語重音靠「拉長、抬高、清晰」三要素同時實現。複合名詞重音在前，形容詞加名詞重音在後，位置一錯語意立刻改變。",
			zh_cn: "英语重音靠“拉长、抬高、清晰”三要素同时实现。复合名词重音在前，形容词加名词重音在后，位置一错语义立刻改变。",
			en: "English stress combines longer duration, higher pitch, and full vowel clarity. Compounds stress the first word; descriptive phrases stress the noun.",
		},
		key_rule: LocalizedText {
			zh_tw: "複合名詞看前字（GREENhouse），修飾片語看後字（green HOUSE），-tion 固定重讀前一音節。",
			zh_cn: "复合名词看前词（GREENhouse），修饰短语看后词（green HOUSE），-tion 固定重读前一音节。",
			en: "Stress the first element in compounds, the noun in adjective+noun phrases, and the syllable right before -tion.",
		},
		source_attribution: "Common American English Pronunciation Patterns (CC BY 4.0); A Short Introduction to English Pronunciation (CC BY 4.0)",
		drills: US_U2_DRILLS,
	},
	CourseUnit {
		id: "us_u3_rhythm",
		unit_number: 3,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Prosody,
		title: LocalizedText {
			zh_tw: "意群切分與重音節拍韻律",
			zh_cn: "意群切分与重音节拍韵律",
			en: "Thought Groups & Stress-Timed Rhythm",
		},
		subtitle: LocalizedText {
			zh_tw: "打破中文「字字等長」慣性，用實詞主拍與意群停頓說出流暢感",
			zh_cn: "打破中文“字字等长”惯性，用实词主拍与意群停顿说出流畅感",
			en: "Replace syllable-by-syllable pacing with thought groups and compressed function words",
		},
		lesson_summary: LocalizedText {
			zh_tw: "華語偏向音節等時，英語則是重音等時。把長句切成 3 至 5 字的意群，每組給出一個焦點實詞，並把介系詞、冠詞輕輕壓縮在拍點之間。",
			zh_cn: "中文偏向音节等时，英语则是重音等时。把长句切成 3 至 5 词的意群，每组给出一个焦点实词，并把介词、冠词轻轻压缩在拍点之间。",
			en: "Unlike syllable-timed Chinese, English keeps intervals between stressed content words steady by grouping phrases and compressing function words.",
		},
		key_rule: LocalizedText {
			zh_tw: "每個意群只突顯核心實詞，功能詞輕短滑過，停頓落在語意邊界而非單字之間。",
			zh_cn: "每个意群只凸显核心实词，功能词轻短滑过，停顿落在语义边界而非单词之间。",
			en: "Highlight content words as rhythmic beats, compress function words between them, and pause only at thought-group boundaries.",
		},
		source_attribution: "Teaching Pronunciation with Confidence (CC BY 4.0); Common American English Pronunciation Patterns (CC BY 4.0)",
		drills: US_U3_DRILLS,
	},
	CourseUnit {
		id: "us_u4_linking",
		unit_number: 4,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::ConnectedSpeech,
		title: LocalizedText {
			zh_tw: "美式連音與詞界滑動",
			zh_cn: "美式连读与词界滑动",
			en: "Word Connections & Liaisons",
		},
		subtitle: LocalizedText {
			zh_tw: "C+V 借音、C+C 合音、V+V /w/ /j/ 滑音與 did you 顎化同化",
			zh_cn: "C+V 借音、C+C 合音、V+V /w/ /j/ 滑音与 did you 腭化同化",
			en: "Connect words seamlessly through C+V linking, gemination, vowel glides, and palatalization",
		},
		lesson_summary: LocalizedText {
			zh_tw: "母語者說話不是逐字切開，而是在同一意群內讓氣流不斷線。學會四種美式連音規則，就能立刻消除生硬的「單字朗讀腔」。",
			zh_cn: "母语者说话不是逐字切开，而是在同一意群内让气流不断线。学会四种美式连读规则，就能立刻消除生硬的“单词朗读腔”。",
			en: "Native speakers stream words together inside each thought group. Mastering four core linking mechanisms removes choppy word-by-word delivery.",
		},
		key_rule: LocalizedText {
			zh_tw: "意群內保持氣流連貫：子音借給母音、同子音合併延長、母音間加微弱 /w/ /j/、/d,t/+you 柔和顎化。",
			zh_cn: "意群内保持气流连贯：辅音借给元音、同辅音合并延长、元音间加轻微 /w/ /j/、/d,t/+you 柔和腭化。",
			en: "Keep airflow unbroken inside thought groups: shift C onto V, hold twin Cs once, insert light /w, j/ glides, and palatalize /d, t/ + you.",
		},
		source_attribution: "Common American English Pronunciation Patterns (CC BY 4.0); A Short Introduction to English Pronunciation (CC BY 4.0)",
		drills: US_U4_DRILLS,
	},
	CourseUnit {
		id: "us_u5_vowels",
		unit_number: 5,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Vowels,
		title: LocalizedText {
			zh_tw: "核心美式母音系統",
			zh_cn: "核心美式元音系统",
			en: "Core American Vowels",
		},
		subtitle: LocalizedText {
			zh_tw: "拉開 /æ/ vs /ɑː/ vs /ʌ/、緊鬆 /iː/-/ɪ/、/uː/-/ʊ/ 與 R 化母音差距",
			zh_cn: "拉开 /æ/ vs /ɑː/ vs /ʌ/、紧松 /iː/-/ɪ/、/uː/-/ʊ/ 与 R 化元音差距",
			en: "Sharpen American low vowels, tense vs. lax high pairs, and r-colored vowels",
		},
		lesson_summary: LocalizedText {
			zh_tw: "美式母音不僅有長短之分，更有口腔張合與肌肉張力的「緊／鬆」對立。透過最小對立實戰句把最常混淆的母音精準分開。",
			zh_cn: "美式元音不仅有长短之分，更有口腔张合与肌肉张力的“紧/松”对立。通过最小对立实战句把最常混淆的元音精准分开。",
			en: "American vowels contrast in tongue tension and jaw opening, not just length. Train the highest-impact pairs inside full sentences.",
		},
		key_rule: LocalizedText {
			zh_tw: "緊母音（/iː, uː/）肌肉拉緊帶滑動；鬆母音（/ɪ, ʊ, ʌ/）短促放鬆；/æ/ 壓低開展；R 化母音同步捲舌。",
			zh_cn: "紧元音（/iː, uː/）肌肉拉紧带滑动；松元音（/ɪ, ʊ, ʌ/）短促放松；/æ/ 压低开展；R 化元音同步卷舌。",
			en: "Keep tense vowels firm, lax vowels relaxed and brief, /æ/ wide and low, and r-colored vowels rhotic from onset.",
		},
		source_attribution: "A Short Introduction to English Pronunciation (CC BY 4.0); Common American English Pronunciation Patterns (CC BY 4.0)",
		drills: US_U5_DRILLS,
	},
	CourseUnit {
		id: "us_u6_american_t",
		unit_number: 6,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Consonants,
		title: LocalizedText {
			zh_tw: "美式 T 的四種變體",
			zh_cn: "美式 T 的四种变体",
			en: "The Four American T Sounds",
		},
		subtitle: LocalizedText {
			zh_tw: "送氣 [tʰ]、彈舌 [ɾ]、收氣不爆破 [t̚] 與 N 後省音 T",
			zh_cn: "送气 [tʰ]、闪音 [ɾ]、收气不爆破 [t̚] 与 N 后省音 T",
			en: "Master aspirated T, intervocalic flap [ɾ], held final T, and silent T after N",
		},
		lesson_summary: LocalizedText {
			zh_tw: "美式發音最具辨識度的特徵就是依音節位置切換的四種 T。過度把每個 T 都用力爆破，反而會讓口語生硬不自然。",
			zh_cn: "美式发音最具辨识度的特征就是依音节位置切换的四种 T。过度把每个 T 都用力爆破，反而会让口语生硬不自然。",
			en: "American /t/ shifts predictably by position: strong aspiration at stressed onsets, quick flap [ɾ] between vowels, held stop at ends, and softened after /n/.",
		},
		key_rule: LocalizedText {
			zh_tw: "重讀開頭送氣 [tʰ]；母音間弱音節彈舌 [ɾ]；字尾截氣不加母音；重音後 nt+弱母音可柔化省 T。",
			zh_cn: "重读开头送气 [tʰ]；元音间弱音节闪音 [ɾ]；词尾截气不加元音；重音后 nt+弱元音可柔化省 T。",
			en: "Aspirate stressed initial T, flap unstressed intervocalic T, hold final T cleanly, and soften T in stressed-vowel + nt + unstressed-vowel.",
		},
		source_attribution: "Common American English Pronunciation Patterns (CC BY 4.0)",
		drills: US_U6_DRILLS,
	},
	CourseUnit {
		id: "us_u7_r_and_l",
		unit_number: 7,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Consonants,
		title: LocalizedText {
			zh_tw: "美式捲舌 /ɹ/ 與暗 L [ɫ]",
			zh_cn: "美式卷舌 /ɹ/ 与暗 L [ɫ]",
			en: "American Rhotic /ɹ/ & Dark /ɫ/",
		},
		subtitle: LocalizedText {
			zh_tw: "聚攏舌體 /ɹ/、子音叢集對比、音節尾暗 L 與 world/pearl 連發",
			zh_cn: "聚拢舌体 /ɹ/、辅音丛集对比、音节尾暗 L 与 world/pearl 连发",
			en: "Coordinate bunched /ɹ/, R/L clusters, velarized dark [ɫ], and R+L transitions",
		},
		lesson_summary: LocalizedText {
			zh_tw: "美式 /ɹ/ 與暗 /ɫ/ 是建立立體口腔共鳴的關鍵。掌握舌尖懸空（/ɹ/）與舌尖點齒齦兼舌根後抬（[ɫ]）的身體記憶，就能攻克 world、hotel 等高難度字。",
			zh_cn: "美式 /ɹ/ 与暗 /ɫ/ 是建立立体口腔共鸣的关键。掌握舌尖悬空（/ɹ/）与舌尖抵齿龈兼舌根后抬（[ɫ]）的肌肉记忆，就能攻克 world、hotel 等高难度词。",
			en: "American /ɹ/ and dark [ɫ] shape resonant vocal quality. Separating tip-free bunched /ɹ/ from velarized ridge-contact [ɫ] unlocks tough clusters and words like world.",
		},
		key_rule: LocalizedText {
			zh_tw: "發 /ɹ/ 舌尖絕不碰上顎；發暗 [ɫ] 先拉舌根再點齒齦；R+L 組合分兩拍順滑過渡。",
			zh_cn: "发 /ɹ/ 舌尖绝不碰上腭；发暗 [ɫ] 先拉舌根再抵齿龈；R+L 组合分两拍顺滑过渡。",
			en: "Keep the tip free for /ɹ/, add back-tongue resonance before ridge contact for dark [ɫ], and glide cleanly across R+L.",
		},
		source_attribution: "A Short Introduction to English Pronunciation (CC BY 4.0); Common American English Pronunciation Patterns (CC BY 4.0)",
		drills: US_U7_DRILLS,
	},
	CourseUnit {
		id: "us_u8_reductions",
		unit_number: 8,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::ConnectedSpeech,
		title: LocalizedText {
			zh_tw: "央母音弱讀與 -s / -ed 字尾",
			zh_cn: "央元音弱读与 -s / -ed 词尾",
			en: "Schwa, Weak Forms & -s/-ed Endings",
		},
		subtitle: LocalizedText {
			zh_tw: "把 to/for/can/of 縮成自然央母音，精準掌控三種 -ed 與 -s 規則",
			zh_cn: "把 to/for/can/of 缩成自然央元音，精准掌控三种 -ed 与 -s 规则",
			en: "Reduce high-frequency function words and pronounce grammatical -ed and -s endings cleanly",
		},
		lesson_summary: LocalizedText {
			zh_tw: "非重讀音節的央母音 /ə/ 是英語出現頻率最高的音，而 -s 與 -ed 字尾則決定聽眾能否精準聽出時態與單複數。",
			zh_cn: "非重读音节的央元音 /ə/ 是英语出现频率最高的音，而 -s 与 -ed 词尾则决定听众能否精准听出时态与单复数。",
			en: "Schwa /ə/ is the most common sound in spoken English, while accurate -ed and -s endings keep tense and plural cues unmistakable.",
		},
		key_rule: LocalizedText {
			zh_tw: "功能詞輕化為 /ə/；-ed 與 -s 依前一個音的清濁決定發清音、濁音或加音節 /ɪd, ɪz/。",
			zh_cn: "功能词弱化为 /ə/；-ed 与 -s 依前一个音的清浊决定发清音、浊音或加音节 /ɪd, ɪz/。",
			en: "Reduce unstressed function words to schwa; match -ed and -s voicing to the preceding sound, adding a syllable only after /t, d/ or sibilants.",
		},
		source_attribution: "Common American English Pronunciation Patterns (CC BY 4.0); Teaching Pronunciation with Confidence (CC BY 4.0)",
		drills: US_U8_DRILLS,
	},
	CourseUnit {
		id: "us_u9_l1_chinese",
		unit_number: 9,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Consonants,
		title: LocalizedText {
			zh_tw: "華語母語者高頻發音排雷",
			zh_cn: "中文母语者高频发音排雷",
			en: "Mandarin/Taiwanese L1 Interference Fixes",
		},
		subtitle: LocalizedText {
			zh_tw: "集中修正 /θ/-/s/、/ð/-/d/、/v/-/w/ 混淆與字尾塞音多餘拖音",
			zh_cn: "集中修正 /θ/-/s/、/ð/-/d/、/v/-/w/ 混淆与词尾塞音多余拖音",
			en: "Resolve the four highest-frequency L1 Chinese consonant transfers in American English",
		},
		lesson_summary: LocalizedText {
			zh_tw: "針對華語母語者最常被誤聽的四個音素干擾設計高密度句型，讓你不再把 think 念成 sink、vest 念成 west，或幫字尾塞音加上多餘母音。",
			zh_cn: "针对中文母语者最常被误听的四个音素干扰设计高密度句型，让你不再把 think 念成 sink、vest 念成 west，或帮词尾塞音加上多余元音。",
			en: "Target the four consonant transfers that most often lower intelligibility for Mandarin and Taiwanese speakers, trained inside natural clauses.",
		},
		key_rule: LocalizedText {
			zh_tw: "咬舌音舌尖必露齒緣；/v/ 上牙觸下唇、/w/ 雙唇撮圓；字尾塞音閉口停氣不加尾母音。",
			zh_cn: "咬舌音舌尖必触齿缘；/v/ 上牙触下唇、/w/ 双唇撮圆；词尾塞音闭口停气不加尾元音。",
			en: "Place tongue tip at teeth for /θ, ð/, separate teeth-lip /v/ from rounded /w/, and end final stops without epenthetic vowels.",
		},
		source_attribution: "Teaching Pronunciation with Confidence (CC BY 4.0); A Short Introduction to English Pronunciation (CC BY 4.0)",
		drills: US_U9_DRILLS,
	},
	CourseUnit {
		id: "us_u10_fluency",
		unit_number: 10,
		accent: TargetAccent::GeneralAmerican,
		phase: CoursePhase::Fluency,
		title: LocalizedText {
			zh_tw: "美式連貫口語總成實戰",
			zh_cn: "美式连贯口语总成实战",
			en: "Connected Speech Mastery",
		},
		subtitle: LocalizedText {
			zh_tw: "透過職場站會、咖啡寒暄、簡報提問與敘事段落整合全部技巧",
			zh_cn: "通过职场站会、咖啡闲聊、演示提问与叙事段落整合全部技巧",
			en: "Integrate stress, linking, flap T, reductions, and intonation across realistic multi-clause passages",
		},
		lesson_summary: LocalizedText {
			zh_tw: "最後一單元不再拆解單一規則，而是將語調、節拍、連音、彈舌音與精準母音融入真實工作與生活長句，練成肌肉記憶。",
			zh_cn: "最后一单元不再拆解单一规则，而是将语调、节拍、连读、闪音与精准元音融入真实工作与生活长句，练成肌肉记忆。",
			en: "Bring every skill together in multi-clause workplace and everyday passages so accurate American prosody becomes automatic.",
		},
		key_rule: LocalizedText {
			zh_tw: "先抓意群與焦點重音，再讓連音與弱讀順著自然語速帶出整句旋律。",
			zh_cn: "先抓意群与焦点重音，再让连读与弱读顺着自然语速带出整句旋律。",
			en: "Anchor thought groups and focus stress first, then let linking, flaps, and reductions flow at natural speed.",
		},
		source_attribution: "Teaching Pronunciation with Confidence (CC BY 4.0); Common American English Pronunciation Patterns (CC BY 4.0)",
		drills: US_U10_DRILLS,
	},
];

pub const UK_COURSE_UNITS: &[CourseUnit] = &[
	CourseUnit {
		id: "uk_u0_diagnostic",
		unit_number: 0,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Diagnostic,
		title: LocalizedText {
			zh_tw: "英式發音基線診斷",
			zh_cn: "英式发音基线诊断",
			en: "Diagnostic Baseline",
		},
		subtitle: LocalizedText {
			zh_tw: "透過《北風與太陽》與英式音系探針，檢視無捲舌、BATH 母音與清脆 /t/",
			zh_cn: "通过《北风与太阳》与英式音系探针，检视无卷舌、BATH 元音与清脆 /t/",
			en: "Benchmark non-rhotic length, BATH/LOT vowels, crisp /t/, and linking R",
		},
		lesson_summary: LocalizedText {
			zh_tw: "以現代標準南英音（SSB/RP）為基準，錄下四組診斷文本，找出殘留的美式捲舌、母音長度與語調落差。",
			zh_cn: "以现代标准南英音（SSB/RP）为基准，录下四组诊断文本，找出残留的美式卷舌、元音长度与语调落差。",
			en: "Record four Modern Standard Southern British diagnostic prompts to spot leftover rhoticity, vowel splits, and intonation habits.",
		},
		key_rule: LocalizedText {
			zh_tw: "自然朗讀並留意母音後 R 是否靜音、/t/ 是否清脆不彈舌。",
			zh_cn: "自然朗读并留意元音后 R 是否静音、/t/ 是否清脆不闪音。",
			en: "Read naturally and pay attention to silent post-vocalic R and crisp un-flapped /t/.",
		},
		source_attribution: "The North Wind and the Sun (Public Domain); Dictionary of the British English Spelling System (CC BY 4.0)",
		drills: UK_U0_DRILLS,
	},
	CourseUnit {
		id: "uk_u1_intonation",
		unit_number: 1,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Prosody,
		title: LocalizedText {
			zh_tw: "英式語調曲型（Tune I 與 Tune II）",
			zh_cn: "英式语调曲型（Tune I 与 Tune II）",
			en: "British Intonation Tunes",
		},
		subtitle: LocalizedText {
			zh_tw: "現代化 Palmer 與 Armstrong & Ward 體系：高起滑降、禮貌升調與核重音",
			zh_cn: "现代化 Palmer 与 Armstrong & Ward 体系：高起滑降、礼貌升调与核重音",
			en: "Master modernized Tune I falls, Tune II polite rises, and nuclear stress placement",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英式語調的高低跨度鮮明：Tune I 從首個重音高起並階梯下降至核重音，Tune II 則在核重音先微沉再優雅上揚，傳達禮貌與親切。",
			zh_cn: "英式语调的高低跨度鲜明：Tune I 从首个重音高起并阶梯下降至核重音，Tune II 则在核重音先微沉再优雅上扬，传达礼貌与亲切。",
			en: "British intonation features expressive pitch range: Tune I steps down from a high onset to a nuclear fall, while Tune II dips and rises for polite questions and open tags.",
		},
		key_rule: LocalizedText {
			zh_tw: "陳述與對比焦點用 Tune I 高起降落；是非問句與禮貌確認用 Tune II 核重音上揚。",
			zh_cn: "陈述与对比焦点用 Tune I 高起降落；是非问句与礼貌确认用 Tune II 核重音上扬。",
			en: "Use Tune I high-onset falls for statements and focus contrasts, and Tune II nuclear rises for polite yes/no queries and tags.",
		},
		source_attribution: "Palmer (1922) & Armstrong & Ward (1926) (Public Domain); Teaching Pronunciation with Confidence (CC BY 4.0)",
		drills: UK_U1_DRILLS,
	},
	CourseUnit {
		id: "uk_u2_stress",
		unit_number: 2,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Prosody,
		title: LocalizedText {
			zh_tw: "英式單字與片語重音特色",
			zh_cn: "英式单词与短语重音特色",
			en: "British Word & Phrase Stress",
		},
		subtitle: LocalizedText {
			zh_tw: "精準切換 adVERtisement、BALlet、GArage、laBOratory 與 -ary 壓縮",
			zh_cn: "精准切换 adVERtisement、BALlet、GArage、laBOratory 与 -ary 压缩",
			en: "Adopt UK-specific stress placements, compound contrasts, and -ary/-ory compression",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英式與美式在許多高頻字的重音位置及次重音保留上截然不同。說對英式重音與輕快的 -ary 字尾，立刻顯露純正英倫質地。",
			zh_cn: "英式与美式在许多高频词的重音位置及次重音保留上截然不同。说对英式重音与轻快的 -ary 词尾，立刻显露纯正英伦质地。",
			en: "Several everyday words shift stress between US and UK English, and British English compresses -ary/-ory endings without secondary stress.",
		},
		key_rule: LocalizedText {
			zh_tw: "牢記高頻英式重音位（adVERtisement、BALlet、GArage、laBOratory）並壓縮 -ary/-ory 尾音。",
			zh_cn: "牢记高频英式重音位（adVERtisement、BALlet、GArage、laBOratory）并压缩 -ary/-ory 尾音。",
			en: "Use British stress in adVERtisement, BALlet, GArage, and laBOratory, and compress unstressed -ary/-ory suffixes.",
		},
		source_attribution: "Dictionary of the British English Spelling System (CC BY 4.0); Britfone (MIT)",
		drills: UK_U2_DRILLS,
	},
	CourseUnit {
		id: "uk_u3_rhythm",
		unit_number: 3,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Prosody,
		title: LocalizedText {
			zh_tw: "英式意群節拍與強弱讀式",
			zh_cn: "英式意群节拍与强弱读式",
			en: "Sense Groups, Strong vs. Weak Forms & Rhythm",
		},
		subtitle: LocalizedText {
			zh_tw: "以清楚的意群推進與強弱切換，說出俐落的英式重音等時節奏",
			zh_cn: "以清晰的意群推进与强弱切换，说出利落的英式重音等时节奏",
			en: "Balance crisp stressed beats with compressed weak forms and strong clause-final prepositions",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英式節奏極度仰賴強弱讀式的鮮明對比：句中功能詞輕短縮成央母音，但一旦出現在句尾或對比焦點就立即恢復完整強讀。",
			zh_cn: "英式节奏极度依赖强弱读式的鲜明对比：句中功能词轻短缩成央元音，但一旦出现在句尾或对比焦点就立即恢复完整强读。",
			en: "British rhythm thrives on strong/weak contrast: compress mid-clause prepositions and auxiliaries into schwa, and restore full vowels at clause ends.",
		},
		key_rule: LocalizedText {
			zh_tw: "句中介系詞與助動詞一律弱讀（for /fə/, from /frəm/, were /wə/）；句尾懸置時回復強讀。",
			zh_cn: "句中介词与助动词一律弱读（for /fə/, from /frəm/, were /wə/）；句尾悬置时回复强读。",
			en: "Weaken mid-clause function words to schwa and restore their strong forms when stranded at the end of a clause.",
		},
		source_attribution: "Teaching Pronunciation with Confidence (CC BY 4.0); Palmer (1922) (Public Domain)",
		drills: UK_U3_DRILLS,
	},
	CourseUnit {
		id: "uk_u4_linking",
		unit_number: 4,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::ConnectedSpeech,
		title: LocalizedText {
			zh_tw: "英式非捲舌連音系統",
			zh_cn: "英式非卷舌连读系统",
			en: "Non-Rhotic Connected Speech",
		},
		subtitle: LocalizedText {
			zh_tw: "連音 R（car_is）、插入 R（idea_of）、C+V 連音與叢集省音（next_day）",
			zh_cn: "连音 R（car_is）、插入 R（idea_of）、C+V 连读与丛集省音（next_day）",
			en: "Connect British phrases smoothly with linking R, intrusive R, C+V liaison, and elision",
		},
		lesson_summary: LocalizedText {
			zh_tw: "無捲舌英音並不代表字字斷開；相反地，它透過連音 R、插入 R 與三子音省音讓整句話如絲綢般順滑流動。",
			zh_cn: "无卷舌英音并不代表字字断开；相反地，它通过连音 R、插入 R 与三辅音省音让整句话如丝绸般顺滑流动。",
			en: "Non-rhotic British speech stays fluid across word boundaries using linking R, intrusive R after /ə, ɑː, ɔː/, C+V linking, and cluster elision.",
		},
		key_rule: LocalizedText {
			zh_tw: "字尾 R 遇母音發連音 R，遇子音或停頓靜音；三子音中間的 /t/ 可在流暢口語中輕巧省略。",
			zh_cn: "词尾 R 遇元音发连音 R，遇辅音或停顿静音；三辅音中间的 /t/ 可在流畅口语中轻巧省略。",
			en: "Activate linking R before vowels, silence R before consonants/pauses, and elide /t/ inside dense three-consonant clusters.",
		},
		source_attribution: "Dictionary of the British English Spelling System (CC BY 4.0); Britfone (MIT)",
		drills: UK_U4_DRILLS,
	},
	CourseUnit {
		id: "uk_u5_vowels_length",
		unit_number: 5,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Vowels,
		title: LocalizedText {
			zh_tw: "英式母音長短與 BATH / LOT 對比",
			zh_cn: "英式元音长短与 BATH / LOT 对比",
			en: "British Vowel Length & BATH/TRAP/LOT/THOUGHT",
		},
		subtitle: LocalizedText {
			zh_tw: "拉開現代 SSB /a/ vs /ɑː/、短圓唇 /ɒ/ vs 長 /ɔː/ 與無捲舌 /ɜː/",
			zh_cn: "拉开现代 SSB /a/ vs /ɑː/、短圆唇 /ɒ/ vs 长 /ɔː/ 与无卷舌 /ɜː/",
			en: "Master the signature British vowel splits and crisp short-vs-long duration contrasts",
		},
		lesson_summary: LocalizedText {
			zh_tw: "BATH 詞組的長 /ɑː/ 與 LOT 詞組的短圓唇 /ɒ/ 是最能瞬間聽出英式口音的兩大音色，搭配明確長短比例就能立體呈現現代英音。",
			zh_cn: "BATH 词组的长 /ɑː/ 与 LOT 词组的短圆唇 /ɒ/ 是最能瞬间听出英式口音的两大音色，搭配明确长短比例就能立体呈现现代英音。",
			en: "The TRAP/BATH split (/a/ vs /ɑː/) and rounded short LOT /ɒ/ vs long THOUGHT /ɔː/ define modern Standard Southern British vowel clarity.",
		},
		key_rule: LocalizedText {
			zh_tw: "glass/after/path 發深長 /ɑː/；hot/pot/watch 發短圓唇 /ɒ/；nurse/first 發平展長 /ɜː/。",
			zh_cn: "glass/after/path 发深长 /ɑː/；hot/pot/watch 发短圆唇 /ɒ/；nurse/first 发平展长 /ɜː/。",
			en: "Use long back /ɑː/ in BATH words, short rounded /ɒ/ in LOT words, and flat non-rhotic /ɜː/ in NURSE words.",
		},
		source_attribution: "Dictionary of the British English Spelling System (CC BY 4.0); Britfone (MIT)",
		drills: UK_U5_DRILLS,
	},
	CourseUnit {
		id: "uk_u6_diphthongs",
		unit_number: 6,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Vowels,
		title: LocalizedText {
			zh_tw: "現代英式雙母音與向心母音",
			zh_cn: "现代英式双元音与向心元音",
			en: "Modern British Diphthongs & Centring Vowels",
		},
		subtitle: LocalizedText {
			zh_tw: "練出靈魂 GOAT /əʊ/、清晰 FACE /eɪ/、NEAR /ɪə/ 與現代 SQUARE /ɛː/",
			zh_cn: "练出灵魂 GOAT /əʊ/、清晰 FACE /eɪ/、NEAR /ɪə/ 与现代 SQUARE /ɛː/",
			en: "Shape modern SSB GOAT /əʊ/, closing diphthongs, NEAR /ɪə/, and monophthongal SQUARE /ɛː/",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英式雙母音最具代表性的是央位起音的 GOAT /əʊ/（coat、phone、home），以及由失落 R 轉化而成的 NEAR /ɪə/ 與長音 SQUARE /ɛː/。",
			zh_cn: "英式双元音最具代表性的是央位起音的 GOAT /əʊ/（coat、phone、home），以及由失落 R 转化而成的 NEAR /ɪə/ 与长音 SQUARE /ɛː/。",
			en: "Modern SSB stands out for its central-onset GOAT /əʊ/ and its non-rhotic NEAR /ɪə/ and long SQUARE /ɛː/ vowels.",
		},
		key_rule: LocalizedText {
			zh_tw: "GOAT /əʊ/ 放鬆不圓唇起音再收圓；NEAR 滑向 /ə/；SQUARE 拉長成平穩 /ɛː/ 不捲舌。",
			zh_cn: "GOAT /əʊ/ 放松不圆唇起音再收圆；NEAR 滑向 /ə/；SQUARE 拉长成平稳 /ɛː/ 不卷舌。",
			en: "Start GOAT /əʊ/ centrally unrounded, glide toward schwa in NEAR /ɪə/, and hold SQUARE steady as non-rhotic /ɛː/.",
		},
		source_attribution: "Dictionary of the British English Spelling System (CC BY 4.0); Britfone (MIT)",
		drills: UK_U6_DRILLS,
	},
	CourseUnit {
		id: "uk_u7_t_and_r",
		unit_number: 7,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Consonants,
		title: LocalizedText {
			zh_tw: "清脆英式 /t/、喉塞邊界與無捲舌 R",
			zh_cn: "清脆英式 /t/、喉塞边界与无卷舌 R",
			en: "Crisp British /t/, T-Glottaling & Non-Rhotic /r/",
		},
		subtitle: LocalizedText {
			zh_tw: "區分不彈舌的 water/better、自然字尾喉塞、靜音 R 與英式 Yod /juː/",
			zh_cn: "区分不闪音的 water/better、自然词尾喉塞、静音 R 与英式 Yod /juː/",
			en: "Keep intervocalic /t/ crisp, apply natural pre-consonantal glottal T, silence coda R, and retain /juː/",
		},
		lesson_summary: LocalizedText {
			zh_tw: "這四項子音與滑音規則直接決定你的口音聽起來像倫敦還是紐約：母音間清脆 /t/、恰當的字尾喉塞、徹底無捲舌與保留 new /njuː/ 滑音。",
			zh_cn: "这四项辅音与滑音规则直接决定你的口音听起来像伦敦还是纽约：元音间清脆 /t/、恰当的词尾喉塞、彻底无卷舌与保留 new /njuː/ 滑音。",
			en: "Four consonant markers instantly separate British from American speech: crisp word-internal /t/, bounded final glottal T, silent coda R, and retained /j/ in new and tune.",
		},
		key_rule: LocalizedText {
			zh_tw: "詞中母音間 /t/ 保持清脆不彈舌；字尾接子音可輕微喉塞；母音後接子音 R 全靜音；new/tune 保留 /j/。",
			zh_cn: "词中元音间 /t/ 保持清脆不闪音；词尾接辅音可轻微喉塞；元音后接辅音 R 全静音；new/tune 保留 /j/。",
			en: "Keep intervocalic /t/ crisp, allow light glottal T only before consonants, silence coda R, and keep /j/ in new, student, and tune.",
		},
		source_attribution: "Dictionary of the British English Spelling System (CC BY 4.0); Britfone (MIT)",
		drills: UK_U7_DRILLS,
	},
	CourseUnit {
		id: "uk_u8_reductions",
		unit_number: 8,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::ConnectedSpeech,
		title: LocalizedText {
			zh_tw: "英式弱讀、央母音與 -s / -ed 字尾",
			zh_cn: "英式弱读、央元音与 -s / -ed 词尾",
			en: "British Weak Forms, Schwa & -s/-ed Endings",
		},
		subtitle: LocalizedText {
			zh_tw: "無捲舌弱讀（for /fə/, from /frəm/, was /wəz/）與精準清濁字尾",
			zh_cn: "无卷舌弱读（for /fə/, from /frəm/, was /wəz/）与精准清浊词尾",
			en: "Master non-rhotic weak forms, relaxed schwa endings, and grammatical -ed/-s voicing",
		},
		lesson_summary: LocalizedText {
			zh_tw: "英式弱讀和美式最大的差別在於無捲舌央母音：for、her、-er 字尾都收在純淨 /ə/，同時以乾脆的 /t, d, ɪd/ 與 /s, z, ɪz/ 保住文法精確度。",
			zh_cn: "英式弱读和美式最大的差别在于无卷舌央元音：for、her、-er 词尾都收在纯净 /ə/，同时以干脆的 /t, d, ɪd/ 与 /s, z, ɪz/ 保住语法精确度。",
			en: "British weak forms and -er suffixes end in pure uncurled schwa /ə/, paired with crisp grammatical -ed and -s voicing.",
		},
		key_rule: LocalizedText {
			zh_tw: "非重讀 -er 與 for/was/from 保持無捲舌 /ə/；-ed 與 -s 嚴格依前音清濁分流。",
			zh_cn: "非重读 -er 与 for/was/from 保持无卷舌 /ə/；-ed 与 -s 严格依前音清浊分流。",
			en: "Keep unstressed -er and weak forms cleanly non-rhotic /ə/, and match -ed and -s endings strictly to stem voicing.",
		},
		source_attribution: "Dictionary of the British English Spelling System (CC BY 4.0); Teaching Pronunciation with Confidence (CC BY 4.0)",
		drills: UK_U8_DRILLS,
	},
	CourseUnit {
		id: "uk_u9_l1_chinese",
		unit_number: 9,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Consonants,
		title: LocalizedText {
			zh_tw: "華語母語者英音專項排雷",
			zh_cn: "中文母语者英音专项排雷",
			en: "Mandarin/Taiwanese L1 Fixes for British RP",
		},
		subtitle: LocalizedText {
			zh_tw: "掃除 /θ, ð/、/v, w/、無意識美式捲舌殘留與 /ɒ/ 扁化問題",
			zh_cn: "扫除 /θ, ð/、/v, w/、无意识美式卷舌残留与 /ɒ/ 扁化问题",
			en: "Fix dental fricatives, /v/-/w/, involuntary rhotic curl, and crisp short /ɒ/ for Chinese L1 learners",
		},
		lesson_summary: LocalizedText {
			zh_tw: "多數華語學習者從小接觸美音，轉練英音時常在 bird、park、work 不自覺捲舌，或把短圓唇 /ɒ/ 發成扁平音。本單元一次對症修正。",
			zh_cn: "多数中文学习者从小接触美音，转练英音时常在 bird、park、work 不自觉卷舌，或把短圆唇 /ɒ/ 发成扁平音。本单元一次对症修正。",
			en: "Chinese learners switching toward British English often carry over rhotic curl on car/park/work alongside /θ, ð/ and /v, w/ interference. Drill them cleanly here.",
		},
		key_rule: LocalizedText {
			zh_tw: "咬舌到位、/v/ 與 /w/ 分家、遇 R 靜音舌尖平放齒後、短 /ɒ/ 圓唇且字尾塞音不拖音。",
			zh_cn: "咬舌到位、/v/ 与 /w/ 分家、遇 R 静音舌尖平放齿后、短 /ɒ/ 圆唇且词尾塞音不拖音。",
			en: "Keep dental contact for /θ, ð/, separate /v/ and /w/, hold the tongue flat on coda R, and round short /ɒ/ cleanly.",
		},
		source_attribution: "Teaching Pronunciation with Confidence (CC BY 4.0); Dictionary of the British English Spelling System (CC BY 4.0)",
		drills: UK_U9_DRILLS,
	},
	CourseUnit {
		id: "uk_u10_fluency",
		unit_number: 10,
		accent: TargetAccent::BritishRp,
		phase: CoursePhase::Fluency,
		title: LocalizedText {
			zh_tw: "英式連貫口語總成實戰",
			zh_cn: "英式连贯口语总成实战",
			en: "Connected British Speech Mastery",
		},
		subtitle: LocalizedText {
			zh_tw: "在倫敦職場、午後茶敘、商務簡報與敘事長句中自然融合全部英音技巧",
			zh_cn: "在伦敦职场、午后茶叙、商务演示与叙事长句中自然融合全部英音技巧",
			en: "Apply modern SSB prosody, vowels, crisp /t/, and non-rhotic linking in natural passages",
		},
		lesson_summary: LocalizedText {
			zh_tw: "將前十個單元的英式語調、重音、非捲舌連音、長短母音與雙母音全面融會貫通，在自然語速下流暢自信地開口。",
			zh_cn: "将前十个单元的英式语调、重音、非卷舌连读、长短元音与双元音全面融会贯通，在自然语速下流畅自信地开口。",
			en: "Synthesize British tunes, stress compression, non-rhotic linking, and modern SSB vowels across authentic workplace and conversational passages.",
		},
		key_rule: LocalizedText {
			zh_tw: "以從容清晰的意群切分帶動英式語調起伏，在自然流暢中穩住每個關鍵母音與清脆 /t/。",
			zh_cn: "以从容清晰的意群切分带动英式语调起伏，在自然流畅中稳住每个关键元音与清脆 /t/。",
			en: "Let poised sense groups carry British pitch movement while keeping key vowels, non-rhotic endings, and crisp /t/ steady.",
		},
		source_attribution: "Teaching Pronunciation with Confidence (CC BY 4.0); Dictionary of the British English Spelling System (CC BY 4.0); Palmer (1922) (Public Domain)",
		drills: UK_U10_DRILLS,
	},
];

pub fn course_units_for_accent(accent: TargetAccent) -> &'static [CourseUnit] {
	match accent {
		TargetAccent::GeneralAmerican => US_COURSE_UNITS,
		TargetAccent::BritishRp => UK_COURSE_UNITS,
	}
}

pub fn all_course_units() -> impl Iterator<Item = &'static CourseUnit> {
	US_COURSE_UNITS.iter().chain(UK_COURSE_UNITS.iter())
}

pub fn find_course_unit(unit_id: &str) -> Option<&'static CourseUnit> {
	all_course_units().find(|unit| unit.id == unit_id)
}

pub fn find_course_drill(drill_id: &str) -> Option<(&'static CourseUnit, &'static CourseDrillItem)> {
	all_course_units().find_map(|unit| {
		unit.drills
			.iter()
			.find(|drill| drill.id == drill_id)
			.map(|drill| (unit, drill))
	})
}

pub fn unit_completion_stats(
	unit: &CourseUnit,
	progress: &HashMap<String, CourseDrillProgress>,
) -> (usize, usize) {
	let passed = unit
		.drills
		.iter()
		.filter(|drill| progress.get(drill.id).is_some_and(|p| p.passed))
		.count();
	(passed, unit.drills.len())
}

pub fn track_completion_stats(
	accent: TargetAccent,
	progress: &HashMap<String, CourseDrillProgress>,
) -> (usize, usize) {
	let mut passed = 0usize;
	let mut total = 0usize;
	for unit in course_units_for_accent(accent) {
		let (unit_passed, unit_total) = unit_completion_stats(unit, progress);
		passed += unit_passed;
		total += unit_total;
	}
	(passed, total)
}

pub fn next_drill_in_track(
	accent: TargetAccent,
	current_drill_id: &str,
) -> Option<(&'static CourseUnit, &'static CourseDrillItem)> {
	let mut iter = course_units_for_accent(accent)
		.iter()
		.flat_map(|unit| unit.drills.iter().map(move |drill| (unit, drill)));
	iter.find(|(_, drill)| drill.id == current_drill_id)?;
	iter.next()
}

fn normalize_token(raw: &str) -> String {
	raw.trim_matches(|c: char| !c.is_alphanumeric())
		.to_ascii_lowercase()
}

pub fn evaluate_course_drill(
	words: &[WordTiming],
	prosody: Option<&ProsodySummary>,
	item: &CourseDrillItem,
) -> CourseDrillEvaluation {
	let focus_set: HashSet<String> = item
		.focus_words
		.iter()
		.map(|w| normalize_token(w))
		.filter(|w| !w.is_empty())
		.collect();

	let pronunciation_score = if words.is_empty() {
		0.0
	} else {
		let mut weighted_sum = 0.0_f32;
		let mut total_weight = 0.0_f32;
		for word in words {
			let normalized = normalize_token(&word.word);
			let weight = if !normalized.is_empty() && focus_set.contains(&normalized) {
				2.0_f32
			} else {
				1.0_f32
			};
			weighted_sum += word.pronunciation_score.clamp(0.0, 1.0) * weight;
			total_weight += weight;
		}
		if total_weight > 0.0 {
			(weighted_sum / total_weight).clamp(0.0, 1.0)
		} else {
			0.0
		}
	};

	let ending_contour = prosody.map(|p| p.ending_contour);
	let contour_matched = ending_contour.and_then(|c| item.expected_contour.matches(c));

	let overall_score = match contour_matched {
		Some(true) => 0.85 * pronunciation_score + 0.15 * 1.0,
		Some(false) => 0.85 * pronunciation_score + 0.15 * 0.35,
		None => pronunciation_score,
	}
	.clamp(0.0, 1.0);

	let passed = overall_score >= COURSE_PASS_THRESHOLD && contour_matched.unwrap_or(true);

	CourseDrillEvaluation {
		pronunciation_score,
		contour_matched,
		ending_contour,
		overall_score,
		passed,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::models::{Millis, TrafficLight};

	fn make_word(word: &str, score: f32) -> WordTiming {
		WordTiming {
			word: word.to_string(),
			start_ms: Millis(0),
			end_ms: Millis(200),
			pronunciation_score: score,
			traffic_light: TrafficLight::from_score(score),
			phonemes: Vec::new(),
		}
	}

	fn make_prosody(ending_contour: EndingContour) -> ProsodySummary {
		ProsodySummary {
			wpm: 145.0,
			pause_events: Vec::new(),
			pitch_semitones: Vec::new(),
			ending_contour,
			median_f0_hz: Some(180.0),
			npvi_rhythm: 55.0,
			stress_mismatches: Vec::new(),
			articulation_rate_wpm: 160.0,
			mean_length_of_run: 7.0,
			phonation_time_ratio: 0.85,
			filler_count: 0,
			repetition_count: 0,
		}
	}

	fn assert_localized_non_empty(text: LocalizedText, context: &str) {
		for locale in UiLocale::ALL {
			assert!(
				!text.get(locale).trim().is_empty(),
				"{context} missing localized text for {:?}",
				locale
			);
		}
	}

	#[test]
	fn registry_integrity_covers_both_accents_and_all_drills() {
		let mut unit_ids = HashSet::new();
		let mut drill_ids = HashSet::new();

		for accent in [TargetAccent::GeneralAmerican, TargetAccent::BritishRp] {
			let units = course_units_for_accent(accent);
			assert_eq!(units.len(), 11);

			for (idx, unit) in units.iter().enumerate() {
				assert_eq!(unit.unit_number, idx as u8);
				assert_eq!(unit.accent, accent);
				assert!(
					unit_ids.insert(unit.id),
					"duplicate unit id {}",
					unit.id
				);
				assert!(!unit.source_attribution.trim().is_empty());
				assert_localized_non_empty(unit.title, unit.id);
				assert_localized_non_empty(unit.subtitle, unit.id);
				assert_localized_non_empty(unit.lesson_summary, unit.id);
				assert_localized_non_empty(unit.key_rule, unit.id);
				assert_eq!(unit.drills.len(), 4, "unit {} must have 4 drills", unit.id);

				for drill in unit.drills {
					assert!(
						drill_ids.insert(drill.id),
						"duplicate drill id {}",
						drill.id
					);
					assert_localized_non_empty(drill.title, drill.id);
					assert_localized_non_empty(drill.coaching_note, drill.id);
					assert!(!drill.prompt_text.trim().is_empty(), "{} empty prompt", drill.id);
					assert!(
						!drill.visual_notation.trim().is_empty(),
						"{} empty notation",
						drill.id
					);
					assert!(
						!drill.focus_words.is_empty(),
						"{} empty focus_words",
						drill.id
					);

					let prompt_tokens: HashSet<String> = drill
						.prompt_text
						.split_whitespace()
						.map(normalize_token)
						.collect();
					for focus in drill.focus_words {
						let norm = normalize_token(focus);
						assert!(
							prompt_tokens.contains(&norm),
							"focus word '{focus}' not found in prompt of {}",
							drill.id
						);
					}
				}
			}
		}

		assert_eq!(all_course_units().count(), 22);
		assert_eq!(unit_ids.len(), 22);
		assert_eq!(drill_ids.len(), 88);
		assert_eq!(COURSE_LICENSE_NOTICES.len(), 7);
		for notice in COURSE_LICENSE_NOTICES {
			assert!(!notice.title.trim().is_empty());
			assert!(!notice.authors.trim().is_empty());
			assert!(!notice.license.trim().is_empty());
			assert!(!notice.url.trim().is_empty());
			assert_localized_non_empty(notice.role, notice.title);
		}
	}

	#[test]
	fn phase_and_drill_kind_labels_exist_for_all_locales() {
		let phases = [
			CoursePhase::Diagnostic,
			CoursePhase::Prosody,
			CoursePhase::ConnectedSpeech,
			CoursePhase::Vowels,
			CoursePhase::Consonants,
			CoursePhase::Fluency,
		];
		for phase in phases {
			for locale in UiLocale::ALL {
				assert!(!phase.label(locale).trim().is_empty());
			}
		}

		let kinds = [
			CourseDrillKind::DiagnosticPassage,
			CourseDrillKind::IntonationContour,
			CourseDrillKind::StressContrast,
			CourseDrillKind::LinkingDrill,
			CourseDrillKind::MinimalPairSentence,
			CourseDrillKind::ConsonantDrill,
			CourseDrillKind::ReductionDrill,
			CourseDrillKind::ShadowingPassage,
		];
		for kind in kinds {
			for locale in UiLocale::ALL {
				assert!(!kind.label(locale).trim().is_empty());
			}
		}
	}

	#[test]
	fn lookup_navigation_and_completion_stats_work() {
		let unit = find_course_unit("us_u6_american_t").expect("US unit 6 must exist");
		assert_eq!(unit.unit_number, 6);
		assert_eq!(unit.accent, TargetAccent::GeneralAmerican);
		assert!(find_course_unit("nonexistent_unit").is_none());

		let (found_unit, found_drill) =
			find_course_drill("uk_u4_d2").expect("UK unit 4 drill 2 must exist");
		assert_eq!(found_unit.id, "uk_u4_linking");
		assert_eq!(found_drill.id, "uk_u4_d2");
		assert!(find_course_drill("missing_drill").is_none());

		let (next_same_unit, next_drill) =
			next_drill_in_track(TargetAccent::GeneralAmerican, "us_u0_d1")
				.expect("next drill in same unit");
		assert_eq!(next_same_unit.id, "us_u0_diagnostic");
		assert_eq!(next_drill.id, "us_u0_d2");

		let (next_cross_unit, next_cross_drill) =
			next_drill_in_track(TargetAccent::GeneralAmerican, "us_u0_d4")
				.expect("next drill crosses into unit 1");
		assert_eq!(next_cross_unit.id, "us_u1_intonation");
		assert_eq!(next_cross_drill.id, "us_u1_d1");

		assert!(next_drill_in_track(TargetAccent::GeneralAmerican, "us_u10_d4").is_none());
		assert!(next_drill_in_track(TargetAccent::BritishRp, "us_u0_d1").is_none());

		let mut progress = HashMap::new();
		progress.insert(
			"us_u0_d1".to_string(),
			CourseDrillProgress {
				drill_id: "us_u0_d1".to_string(),
				accent: TargetAccent::GeneralAmerican,
				unit_id: "us_u0_diagnostic".to_string(),
				best_score: 0.85,
				attempts: 2,
				passed: true,
				last_practiced_at_ms: 1_700_000_000_000,
			},
		);
		progress.insert(
			"us_u0_d2".to_string(),
			CourseDrillProgress {
				drill_id: "us_u0_d2".to_string(),
				accent: TargetAccent::GeneralAmerican,
				unit_id: "us_u0_diagnostic".to_string(),
				best_score: 0.60,
				attempts: 1,
				passed: false,
				last_practiced_at_ms: 1_700_000_000_100,
			},
		);
		progress.insert(
			"us_u1_d1".to_string(),
			CourseDrillProgress {
				drill_id: "us_u1_d1".to_string(),
				accent: TargetAccent::GeneralAmerican,
				unit_id: "us_u1_intonation".to_string(),
				best_score: 0.91,
				attempts: 1,
				passed: true,
				last_practiced_at_ms: 1_700_000_000_200,
			},
		);

		let us_u0 = find_course_unit("us_u0_diagnostic").expect("us_u0 exists");
		assert_eq!(unit_completion_stats(us_u0, &progress), (1, 4));
		assert_eq!(
			track_completion_stats(TargetAccent::GeneralAmerican, &progress),
			(2, 44)
		);
		assert_eq!(
			track_completion_stats(TargetAccent::BritishRp, &progress),
			(0, 44)
		);
	}

	#[test]
	fn evaluate_course_drill_handles_weighting_contours_and_empty_words() {
		let (_, rising_drill) = find_course_drill("us_u1_d2").expect("rising drill");
		assert_eq!(rising_drill.expected_contour, ExpectedContour::Rising);

		let words = vec![
			make_word("Are", 0.50),
			make_word("you", 0.50),
			make_word("TAKING", 1.0),
			make_word("early,", 1.0),
		];
		let prosody_rising = make_prosody(EndingContour::Rising);
		let eval_pass = evaluate_course_drill(&words, Some(&prosody_rising), rising_drill);

		let expected_pron = (0.50 + 0.50 + 2.0 * 1.0 + 2.0 * 1.0) / 6.0;
		assert!((eval_pass.pronunciation_score - expected_pron).abs() < 1e-5);
		assert_eq!(eval_pass.contour_matched, Some(true));
		assert_eq!(eval_pass.ending_contour, Some(EndingContour::Rising));
		let expected_overall = 0.85 * expected_pron + 0.15;
		assert!((eval_pass.overall_score - expected_overall).abs() < 1e-5);
		assert!(eval_pass.passed);

		let prosody_falling = make_prosody(EndingContour::Falling);
		let eval_wrong_contour =
			evaluate_course_drill(&words, Some(&prosody_falling), rising_drill);
		assert_eq!(eval_wrong_contour.contour_matched, Some(false));
		let expected_fail_overall = 0.85 * expected_pron + 0.15 * 0.35;
		assert!((eval_wrong_contour.overall_score - expected_fail_overall).abs() < 1e-5);
		assert!(!eval_wrong_contour.passed);

		let (_, falling_drill) = find_course_drill("uk_u1_d1").expect("falling drill");
		assert_eq!(falling_drill.expected_contour, ExpectedContour::Falling);
		let high_words = vec![make_word("four.", 0.90)];
		let eval_falling_ok =
			evaluate_course_drill(&high_words, Some(&prosody_falling), falling_drill);
		assert_eq!(eval_falling_ok.contour_matched, Some(true));
		assert!(eval_falling_ok.passed);

		let prosody_flat = make_prosody(EndingContour::Flat);
		let eval_falling_flat =
			evaluate_course_drill(&high_words, Some(&prosody_flat), falling_drill);
		assert_eq!(eval_falling_flat.contour_matched, Some(false));
		assert!(!eval_falling_flat.passed);

		let eval_no_prosody = evaluate_course_drill(&high_words, None, falling_drill);
		assert_eq!(eval_no_prosody.contour_matched, None);
		assert_eq!(eval_no_prosody.ending_contour, None);
		assert!((eval_no_prosody.overall_score - 0.90).abs() < 1e-5);
		assert!(eval_no_prosody.passed);

		let eval_empty = evaluate_course_drill(&[], Some(&prosody_rising), rising_drill);
		assert_eq!(eval_empty.pronunciation_score, 0.0);
		assert!(!eval_empty.passed);

		assert_eq!(ExpectedContour::Any.matches(EndingContour::Flat), None);
		assert_eq!(ExpectedContour::Falling.matches(EndingContour::Falling), Some(true));
		assert_eq!(ExpectedContour::Rising.matches(EndingContour::Flat), Some(false));
	}
}
