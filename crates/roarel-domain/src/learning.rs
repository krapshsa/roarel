use crate::config::UiLocale;
use crate::interview_rubric::{
	CUSTOM_ROLEPLAY_PRESETS, GeneratedCustomScenario, TechnicalInterviewKind,
	build_custom_scenario_tag, fallback_custom_scenario, parse_custom_scenario_tag,
};
use crate::leetcode::{
	LeetCodeInterviewStyle, ResolvedLeetCodeProblem, build_leetcode_interviewer_directive,
	build_leetcode_scenario_tag, default_leetcode_problem, parse_leetcode_scenario_tag,
};
use crate::models::{
	AnalysisStatus, CoachDiagnosis, MaterialCard, ReviewItem, TrafficLight, TurnId, TurnRecord,
	TurnRole,
};
use crate::scenarios::{
	SubScenarioSpec, build_sub_scenario_tag, default_sub_scenario, find_sub_scenario,
	parse_sub_scenario_tag,
};
use crate::system_design::{
	ResolvedSystemDesignProblem, SystemDesignLevel, build_system_design_directive,
	build_system_design_scenario_tag, default_system_design_problem,
	parse_system_design_scenario_tag,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScenarioId {
	SmallTalk,
	Interview,
	Standup,
	Debate,
	Circumlocution,
	LeetCode,
	SystemDesign,
	Custom,
}

impl ScenarioId {
	pub const ALL: [ScenarioId; 8] = [
		Self::SmallTalk,
		Self::Interview,
		Self::Standup,
		Self::Debate,
		Self::Circumlocution,
		Self::LeetCode,
		Self::SystemDesign,
		Self::Custom,
	];

	pub fn slug(self) -> &'static str {
		match self {
			Self::SmallTalk => "small_talk",
			Self::Interview => "interview",
			Self::Standup => "standup",
			Self::Debate => "debate",
			Self::Circumlocution => "circumlocution",
			Self::LeetCode => "leetcode",
			Self::SystemDesign => "system_design",
			Self::Custom => "custom",
		}
	}

	pub fn english_prompt_desc(self) -> &'static str {
		match self {
			Self::SmallTalk => "Daily conversation and workplace small talk",
			Self::Interview => "Job interview and behavioral storytelling",
			Self::Standup => "Daily engineering standup and concise status updates",
			Self::Debate => "Structured opinion sharing and respectful debate",
			Self::Circumlocution => "Zero-L1 circumlocution and paraphrasing game (describe ideas without naming the exact word so the partner guesses it)",
			Self::LeetCode => "LeetCode technical algorithm interview",
			Self::SystemDesign => "System design architecture interview",
			Self::Custom => "Custom freeform English roleplay",
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalizedText {
	pub zh_tw: &'static str,
	pub zh_cn: &'static str,
	pub en: &'static str,
}

impl LocalizedText {
	pub fn get(self, locale: UiLocale) -> &'static str {
		match locale {
			UiLocale::ZhTw => self.zh_tw,
			UiLocale::ZhCn => self.zh_cn,
			UiLocale::En => self.en,
		}
	}
}

#[derive(Debug, Clone, Copy)]
pub struct WorkedExample {
	pub phrase: &'static str,
	pub example_sentence: &'static str,
	pub meaning: LocalizedText,
}

#[derive(Debug, Clone, Copy)]
pub struct ScenarioMissionSpec {
	pub id: ScenarioId,
	pub title: LocalizedText,
	pub subtitle: LocalizedText,
	pub mission_goal: LocalizedText,
	pub starter_question: &'static str,
	pub examples: &'static [WorkedExample],
}

const SMALL_TALK_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "wind down",
		example_sentence: "I usually grab tea and wind down with a podcast after work.",
		meaning: LocalizedText {
			zh_tw: "下班後慢慢放鬆、沉澱心情",
			zh_cn: "下班后慢慢放松、放空心情",
			en: "relax gradually after a busy period",
		},
	},
	WorkedExample {
		phrase: "catch up on",
		example_sentence: "I spent Saturday morning catching up on sleep and reading.",
		meaning: LocalizedText {
			zh_tw: "補回之前沒時間做的事（如補眠、追進度）",
			zh_cn: "补回之前没时间做的事（如补觉、追进度）",
			en: "do something you fell behind on",
		},
	},
	WorkedExample {
		phrase: "cut down on",
		example_sentence: "I'm trying to cut down on late-night screen time this month.",
		meaning: LocalizedText {
			zh_tw: "減少攝取或使用某樣東西",
			zh_cn: "减少摄入或使用某样东西",
			en: "reduce how much of something you consume or do",
		},
	},
];

const INTERVIEW_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "take ownership of",
		example_sentence: "I stepped up to take ownership of the migration timeline.",
		meaning: LocalizedText {
			zh_tw: "主動扛起責任並主導推進",
			zh_cn: "主动扛起责任并主导推进",
			en: "take full responsibility for driving something to completion",
		},
	},
	WorkedExample {
		phrase: "narrow down",
		example_sentence: "We narrowed down the root cause to a caching race condition.",
		meaning: LocalizedText {
			zh_tw: "逐步縮小範圍以鎖定關鍵原因",
			zh_cn: "逐步缩小范围以锁定关键原因",
			en: "reduce options or causes to the most likely one",
		},
	},
	WorkedExample {
		phrase: "pay off",
		example_sentence: "Investing a week in automated tests really paid off before launch.",
		meaning: LocalizedText {
			zh_tw: "先前的投入帶來回報、見效",
			zh_cn: "先前的投入带来回报、见效",
			en: "produce a worthwhile result after sustained effort",
		},
	},
];

const STANDUP_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "on track to",
		example_sentence: "We're on track to ship the beta build by Thursday afternoon.",
		meaning: LocalizedText {
			zh_tw: "按進度推進、預計能準時達成",
			zh_cn: "按进度推进、预计能按时达成",
			en: "making steady progress toward a planned deadline",
		},
	},
	WorkedExample {
		phrase: "run into",
		example_sentence: "I ran into a flaky integration test on the auth endpoint.",
		meaning: LocalizedText {
			zh_tw: "意外遇到問題或卡關狀況",
			zh_cn: "意外遇到问题或阻塞情况",
			en: "unexpectedly encounter a problem or blocker",
		},
	},
	WorkedExample {
		phrase: "circle back",
		example_sentence: "Let's circle back after standup to align on the API schema.",
		meaning: LocalizedText {
			zh_tw: "稍後再回頭討論並確認細節",
			zh_cn: "稍后再回头讨论并确认细节",
			en: "return to a topic later to finalize details",
		},
	},
];

const DEBATE_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "fair point",
		example_sentence: "That's a fair point, though async writing also helps quieter teammates.",
		meaning: LocalizedText {
			zh_tw: "這個觀點有道理（禮貌認同後再轉折）",
			zh_cn: "这个观点有道理（礼貌认同后再转折）",
			en: "a valid argument worth acknowledging before countering",
		},
	},
	WorkedExample {
		phrase: "at the expense of",
		example_sentence: "Moving too fast shouldn't come at the expense of maintainability.",
		meaning: LocalizedText {
			zh_tw: "以犧牲某件事為代價",
			zh_cn: "以牺牲某件事为代价",
			en: "causing harm to one thing while pursuing another",
		},
	},
	WorkedExample {
		phrase: "strike a balance",
		example_sentence: "The real challenge is striking a balance between autonomy and alignment.",
		meaning: LocalizedText {
			zh_tw: "在兩者之間取得平衡",
			zh_cn: "在两者之间取得平衡",
			en: "find a sensible middle ground between competing goals",
		},
	},
];

const SMALL_TALK_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::SmallTalk,
	title: LocalizedText {
		zh_tw: "日常寒暄",
		zh_cn: "日常寒暄",
		en: "Workplace Small Talk",
	},
	subtitle: LocalizedText {
		zh_tw: "咖啡茶水間、週末近況與輕鬆破冰",
		zh_cn: "茶水间闲聊、周末近况与轻松破冰",
		en: "Coffee chats, weekend plans, and natural icebreakers",
	},
	mission_goal: LocalizedText {
		zh_tw: "自然接話並主動追問，練習用道地片語聊近況",
		zh_cn: "自然接话并主动追问，练习用地道表达聊近况",
		en: "Keep the conversation flowing with follow-up questions and everyday idioms",
	},
	starter_question: "Hey! How did your week go? Did you manage to unwind at all over the weekend?",
	examples: SMALL_TALK_EXAMPLES,
};

const INTERVIEW_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::Interview,
	title: LocalizedText {
		zh_tw: "行為面試",
		zh_cn: "行为面试",
		en: "Job Interview",
	},
	subtitle: LocalizedText {
		zh_tw: "STAR 故事框架、權衡取捨與量化成果",
		zh_cn: "STAR 故事框架、权衡取舍与量化成果",
		en: "STAR storytelling, trade-offs, and measurable impact",
	},
	mission_goal: LocalizedText {
		zh_tw: "用結構化敘述交代背景、關鍵行動與具體影響",
		zh_cn: "用结构化叙述交代背景、关键行动与具体影响",
		en: "Tell clear, structured stories highlighting your actions and measurable outcomes",
	},
	starter_question: "Tell me about a challenging project where priorities shifted unexpectedly. How did you handle it?",
	examples: INTERVIEW_EXAMPLES,
};

const STANDUP_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::Standup,
	title: LocalizedText {
		zh_tw: "每日站會",
		zh_cn: "每日站会",
		en: "Daily Standup",
	},
	subtitle: LocalizedText {
		zh_tw: "精準同步進度、阻塞點與下一步協作",
		zh_cn: "精准同步进度、阻塞点与下一步协作",
		en: "Crisp progress updates, blockers, and team handoffs",
	},
	mission_goal: LocalizedText {
		zh_tw: "簡潔回報已完成事項、卡關原因與今日目標",
		zh_cn: "简洁汇报已完成事项、阻塞原因与今日目标",
		en: "Deliver concise updates covering progress, blockers, and next steps",
	},
	starter_question: "Morning! What's your quick update from yesterday, and is anything blocking your work today?",
	examples: STANDUP_EXAMPLES,
};

const DEBATE_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::Debate,
	title: LocalizedText {
		zh_tw: "觀點思辨",
		zh_cn: "观点思辨",
		en: "Structured Debate",
	},
	subtitle: LocalizedText {
		zh_tw: "表達立場、禮貌反駁與權衡利弊",
		zh_cn: "表达立场、礼貌反驳与权衡利弊",
		en: "State a position, weigh trade-offs, and disagree diplomatically",
	},
	mission_goal: LocalizedText {
		zh_tw: "先肯定對方論點再提出反例，有條理地深化立場",
		zh_cn: "先肯定对方论点再提出反例，有条理地深化立场",
		en: "Acknowledge the other view, introduce trade-offs, and defend your stance clearly",
	},
	starter_question: "Do you think remote-first teams innovate as effectively as teams working in the same office?",
	examples: DEBATE_EXAMPLES,
};

const CIRCUMLOCUTION_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "it's basically",
		example_sentence: "It's basically a small device you put in your ears to block out noise on a flight.",
		meaning: LocalizedText {
			zh_tw: "簡單來說它就是…（卡詞時最萬用的迂迴起手式）",
			zh_cn: "简单来说它就是…（卡词时最万能的迂回起手式）",
			en: "a versatile starter to paraphrase an idea when the exact word slips your mind",
		},
	},
	WorkedExample {
		phrase: "the kind of thing that",
		example_sentence: "It's the kind of thing that saves you ten minutes every single morning.",
		meaning: LocalizedText {
			zh_tw: "那種用來…的東西（用功能描述替代專有名詞）",
			zh_cn: "那种用来…的东西（用功能描述替代专有名词）",
			en: "describe an object or concept by its everyday function instead of its exact name",
		},
	},
	WorkedExample {
		phrase: "what I mean is",
		example_sentence: "What I mean is, you don't need the exact term if you explain how it feels.",
		meaning: LocalizedText {
			zh_tw: "我的意思是…（重新換句話說、維持全英語思考流）",
			zh_cn: "我的意思是…（重新换句话说、维持全英语思考流）",
			en: "rephrase smoothly in English instead of pausing to translate from Chinese",
		},
	},
];

const CIRCUMLOCUTION_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::Circumlocution,
	title: LocalizedText {
		zh_tw: "英語迂迴（卡詞救星）",
		zh_cn: "英语迂回（卡词救星）",
		en: "Zero-L1 Circumlocution",
	},
	subtitle: LocalizedText {
		zh_tw: "不查字典、用英文換句話說讓對方秒懂",
		zh_cn: "不查词典、用英文换句话说让对方秒懂",
		en: "Explain around missing words in pure English without freezing",
	},
	mission_goal: LocalizedText {
		zh_tw: "忘詞時絕不切回中文，用功能、比喻與換句話說持續輸出",
		zh_cn: "忘词时绝不切回中文，用功能、比喻与换句话说持续输出",
		en: "Stay in monolingual mode by describing function, context, and analogies instead of stopping",
	},
	starter_question: "Let's practice circumlocution! Describe an everyday object, food, or tech tool without saying its name, and I'll try to guess it!",
	examples: CIRCUMLOCUTION_EXAMPLES,
};

const LEETCODE_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "trade space for time",
		example_sentence: "We can trade space for time by storing seen values in a hash map.",
		meaning: LocalizedText {
			zh_tw: "以空間換取時間（說明最佳化權衡的核心說法）",
			zh_cn: "以空间换取时间（说明优化权衡的核心说法）",
			en: "use extra memory to reduce time complexity",
		},
	},
	WorkedExample {
		phrase: "in amortized O(1) time",
		example_sentence: "With a hash map and a doubly linked list, both get and put run in amortized O(1) time.",
		meaning: LocalizedText {
			zh_tw: "以均攤常數時間完成操作",
			zh_cn: "以均摊常数时间完成操作",
			en: "achieve constant time per operation on average across a sequence of calls",
		},
	},
	WorkedExample {
		phrase: "walk through an edge case",
		example_sentence: "Let me walk through an edge case where the input array is empty or has duplicates.",
		meaning: LocalizedText {
			zh_tw: "口頭演練邊界案例以驗證演算法正確性",
			zh_cn: "口头演练边界案例以验证算法正确性",
			en: "trace the algorithm step by step on a tricky boundary input",
		},
	},
];

const LEETCODE_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::LeetCode,
	title: LocalizedText {
		zh_tw: "LeetCode 面試",
		zh_cn: "LeetCode 面试",
		en: "LeetCode Interview",
	},
	subtitle: LocalizedText {
		zh_tw: "指定任意題目或盲抽高頻題，實戰英文演算法白板口說面試",
		zh_cn: "指定任意题目或盲抽高频题，实战英文算法白板口语面试",
		en: "Pick any LeetCode problem or draw a classic for a realistic spoken technical interview",
	},
	mission_goal: LocalizedText {
		zh_tw: "用流暢英文釐清限制、推導最佳解、交代 Big-O 複雜度並演練邊界條件",
		zh_cn: "用流畅英文厘清限制、推导最优解、交代 Big-O 复杂度并演练边界条件",
		en: "Clarify constraints, evolve brute force to optimal, justify Big-O complexity, and dry-run edge cases aloud",
	},
	starter_question: "Let's dive into LeetCode 146, LRU Cache. You need to design a fixed-capacity cache supporting get and put in O(1) average time. Before choosing data structures, what clarifying questions would you ask?",
	examples: LEETCODE_EXAMPLES,
};

const SYSTEM_DESIGN_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "read-heavy workload",
		example_sentence: "Since this is a read-heavy workload, I'd put a write-through cache in front of the primary database.",
		meaning: LocalizedText {
			zh_tw: "讀多寫少的負載特性（決定快取與分片策略的關鍵說法）",
			zh_cn: "读多写少的负载特性（决定缓存与分片策略的关键说法）",
			en: "traffic dominated by reads over writes, guiding caching and replication",
		},
	},
	WorkedExample {
		phrase: "single point of failure",
		example_sentence: "To avoid a single point of failure, we should replicate the coordinator across availability zones.",
		meaning: LocalizedText {
			zh_tw: "單點故障（系統高可用設計必提關鍵詞）",
			zh_cn: "单点故障（系统高可用设计必提关键词）",
			en: "a component whose failure would bring down the entire system",
		},
	},
	WorkedExample {
		phrase: "trade consistency for availability",
		example_sentence: "For a social feed, we can trade consistency for availability so users still see updates during a partition.",
		meaning: LocalizedText {
			zh_tw: "以一致性換取高可用性（CAP 權衡最道地口說表達）",
			zh_cn: "以一致性换取高可用性（CAP 权衡最地道口语表达）",
			en: "accept eventual consistency to keep the service responsive under faults",
		},
	},
];

const SYSTEM_DESIGN_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::SystemDesign,
	title: LocalizedText {
		zh_tw: "系統設計",
		zh_cn: "系统设计",
		en: "System Design",
	},
	subtitle: LocalizedText {
		zh_tw: "從需求估算、高階架構、分片擴展到容錯權衡的英文白板面試",
		zh_cn: "从需求估算、高层架构、分片扩展到容错权衡的英文白板面试",
		en: "Lead an end-to-end architecture interview covering scale, APIs, sharding, and resilience",
	},
	mission_goal: LocalizedText {
		zh_tw: "有條理地主導架構設計，量化估算流量、主動權衡一致性與擴展性",
		zh_cn: "有条理地主导架构设计，量化估算流量、主动权衡一致性与扩展性",
		en: "Drive the design proactively with clear scale estimates, architecture choices, and fault trade-offs",
	},
	starter_question: "Let's design a distributed rate limiter that protects our public APIs across multiple regions. Before drawing components, what functional and non-functional requirements would you clarify?",
	examples: SYSTEM_DESIGN_EXAMPLES,
};

const CUSTOM_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "to make sure we're aligned",
		example_sentence: "Just to make sure we're aligned, are we aiming to wrap this up by Friday?",
		meaning: LocalizedText {
			zh_tw: "為了確保我們共識一致（開啟重要對話最實用的確認句）",
			zh_cn: "为了确保我们共识一致（开启重要对话最实用的确认句）",
			en: "confirm shared understanding before moving forward",
		},
	},
	WorkedExample {
		phrase: "from my perspective",
		example_sentence: "From my perspective, phasing the rollout cuts the risk without blowing the budget.",
		meaning: LocalizedText {
			zh_tw: "從我的角度來看（溫和提出立場的萬用起手式）",
			zh_cn: "从我的角度来看（温和提出立场的万能起手式）",
			en: "frame your viewpoint clearly and diplomatically",
		},
	},
	WorkedExample {
		phrase: "meet halfway",
		example_sentence: "If we can't extend the deadline, maybe we can meet halfway and trim two secondary items.",
		meaning: LocalizedText {
			zh_tw: "各退一步、達成折衷共識",
			zh_cn: "各退一步、达成折中共识",
			en: "reach a practical compromise that works for both sides",
		},
	},
];

const CUSTOM_SPEC: ScenarioMissionSpec = ScenarioMissionSpec {
	id: ScenarioId::Custom,
	title: LocalizedText {
		zh_tw: "自訂情境",
		zh_cn: "自定义场景",
		en: "Custom Roleplay",
	},
	subtitle: LocalizedText {
		zh_tw: "一句話描述任何生活、職場或旅遊情境，即時生成專屬角色與片語",
		zh_cn: "一句话描述任何生活、职场或旅行场景，即时生成专属角色与表达",
		en: "Describe any situation in one line to generate a custom persona, opener, and target phrases",
	},
	mission_goal: LocalizedText {
		zh_tw: "針對你真實即將面對的英文對話，提前演練立場表達與臨場應對",
		zh_cn: "针对你真实即将面对的英文对话，提前演练立场表达与临场应对",
		en: "Rehearse your exact upcoming real-world conversation with tailored phrasing and pushback",
	},
	starter_question: "Thanks for making time to talk today. Walk me through what you have in mind and what outcome you're hoping for.",
	examples: CUSTOM_EXAMPLES,
};

pub fn scenario_spec(id: ScenarioId) -> &'static ScenarioMissionSpec {
	match id {
		ScenarioId::SmallTalk => &SMALL_TALK_SPEC,
		ScenarioId::Interview => &INTERVIEW_SPEC,
		ScenarioId::Standup => &STANDUP_SPEC,
		ScenarioId::Debate => &DEBATE_SPEC,
		ScenarioId::Circumlocution => &CIRCUMLOCUTION_SPEC,
		ScenarioId::LeetCode => &LEETCODE_SPEC,
		ScenarioId::SystemDesign => &SYSTEM_DESIGN_SPEC,
		ScenarioId::Custom => &CUSTOM_SPEC,
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetPhrase {
	pub phrase: String,
	pub example_sentence: String,
	pub hint: String,
	pub is_fsrs_review: bool,
	pub hit_turn_ids: Vec<TurnId>,
}

impl TargetPhrase {
	pub fn is_used(&self) -> bool {
		!self.hit_turn_ids.is_empty()
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TurnLearningStage {
	#[default]
	Analyzing,
	NeedsUptake,
	Drilled,
	Mastered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearningStageEvent {
	DiagnosisCompleted,
	ListenedNative,
	RetryDrillFinished,
	RatedFsrs,
	MarkedUnderstood,
}

pub fn advance_stage(current: TurnLearningStage, event: LearningStageEvent) -> TurnLearningStage {
	match (current, event) {
		(TurnLearningStage::Mastered, _) => TurnLearningStage::Mastered,
		(TurnLearningStage::Analyzing, LearningStageEvent::DiagnosisCompleted) => {
			TurnLearningStage::NeedsUptake
		}
		(TurnLearningStage::Analyzing, _) => TurnLearningStage::Analyzing,
		(
			TurnLearningStage::NeedsUptake,
			LearningStageEvent::ListenedNative | LearningStageEvent::RetryDrillFinished,
		) => TurnLearningStage::Drilled,
		(
			TurnLearningStage::NeedsUptake | TurnLearningStage::Drilled,
			LearningStageEvent::RatedFsrs | LearningStageEvent::MarkedUnderstood,
		) => TurnLearningStage::Mastered,
		(TurnLearningStage::NeedsUptake, LearningStageEvent::DiagnosisCompleted) => {
			TurnLearningStage::NeedsUptake
		}
		(
			TurnLearningStage::Drilled,
			LearningStageEvent::DiagnosisCompleted
			| LearningStageEvent::ListenedNative
			| LearningStageEvent::RetryDrillFinished,
		) => TurnLearningStage::Drilled,
	}
}

#[derive(Debug, Clone)]
pub struct SessionMission {
	pub scenario_id: Option<ScenarioId>,
	pub sub_scenario_id: Option<&'static str>,
	pub leetcode_problem: Option<ResolvedLeetCodeProblem>,
	pub leetcode_style: LeetCodeInterviewStyle,
	pub system_design_problem: Option<ResolvedSystemDesignProblem>,
	pub system_design_level: SystemDesignLevel,
	pub custom_scenario: Option<GeneratedCustomScenario>,
	pub scenario_directive: Option<String>,
	pub custom_title: Option<String>,
	pub starter_question: String,
	pub target_turns: u8,
	pub extra_turns_added: u8,
	pub targets: Vec<TargetPhrase>,
}

fn append_due_review_targets(
	targets: &mut Vec<TargetPhrase>,
	seen: &mut HashSet<String>,
	due_reviews: &[ReviewItem],
) {
	let mut added_reviews = 0usize;
	for item in due_reviews {
		if added_reviews >= 2 {
			break;
		}
		let Some(raw_phrase) = item
			.key
			.strip_prefix("collocation:")
			.or_else(|| item.key.strip_prefix("word:"))
		else {
			continue;
		};
		let phrase = raw_phrase.trim();
		if phrase.is_empty() || !seen.insert(phrase.to_ascii_lowercase()) {
			continue;
		}
		targets.push(TargetPhrase {
			phrase: phrase.to_string(),
			example_sentence: item.examples.first().cloned().unwrap_or_default(),
			hint: item.prompt_hint.clone(),
			is_fsrs_review: true,
			hit_turn_ids: Vec::new(),
		});
		added_reviews += 1;
	}
}

fn build_target_phrases(
	examples: &[WorkedExample],
	locale: UiLocale,
	due_reviews: &[ReviewItem],
) -> Vec<TargetPhrase> {
	let mut seen = HashSet::new();
	let mut targets = Vec::with_capacity(examples.len() + 2);

	for ex in examples {
		seen.insert(ex.phrase.to_ascii_lowercase());
		targets.push(TargetPhrase {
			phrase: ex.phrase.to_string(),
			example_sentence: ex.example_sentence.to_string(),
			hint: ex.meaning.get(locale).to_string(),
			is_fsrs_review: false,
			hit_turn_ids: Vec::new(),
		});
	}

	append_due_review_targets(&mut targets, &mut seen, due_reviews);
	targets
}

impl SessionMission {
	pub fn for_scenario(
		id: ScenarioId,
		locale: UiLocale,
		target_turns: u8,
		due_reviews: &[ReviewItem],
	) -> Self {
		if id == ScenarioId::LeetCode {
			return Self::for_leetcode(
				default_leetcode_problem(),
				LeetCodeInterviewStyle::default(),
				locale,
				target_turns,
				due_reviews,
			);
		}
		if id == ScenarioId::SystemDesign {
			return Self::for_system_design(
				default_system_design_problem(),
				SystemDesignLevel::default(),
				locale,
				target_turns,
				due_reviews,
			);
		}
		if id == ScenarioId::Custom {
			let preset = CUSTOM_ROLEPLAY_PRESETS[0].get(locale);
			return Self::for_custom_scenario(
				fallback_custom_scenario(preset, locale),
				target_turns,
				due_reviews,
			);
		}
		if let Some(sub) = default_sub_scenario(id) {
			return Self::for_sub_scenario(sub, locale, target_turns, due_reviews);
		}
		let spec = scenario_spec(id);
		Self {
			scenario_id: Some(id),
			sub_scenario_id: None,
			leetcode_problem: None,
			leetcode_style: LeetCodeInterviewStyle::default(),
			system_design_problem: None,
			system_design_level: SystemDesignLevel::default(),
			custom_scenario: None,
			scenario_directive: None,
			custom_title: None,
			starter_question: spec.starter_question.to_string(),
			target_turns: target_turns.max(1),
			extra_turns_added: 0,
			targets: build_target_phrases(spec.examples, locale, due_reviews),
		}
	}

	pub fn for_sub_scenario(
		sub: &'static SubScenarioSpec,
		locale: UiLocale,
		target_turns: u8,
		due_reviews: &[ReviewItem],
	) -> Self {
		Self {
			scenario_id: Some(sub.category),
			sub_scenario_id: Some(sub.id),
			leetcode_problem: None,
			leetcode_style: LeetCodeInterviewStyle::default(),
			system_design_problem: None,
			system_design_level: SystemDesignLevel::default(),
			custom_scenario: None,
			scenario_directive: Some(sub.interlocutor_role.to_string()),
			custom_title: None,
			starter_question: sub.starter_question.to_string(),
			target_turns: target_turns.max(1),
			extra_turns_added: 0,
			targets: build_target_phrases(sub.examples, locale, due_reviews),
		}
	}

	pub fn for_leetcode(
		problem: ResolvedLeetCodeProblem,
		style: LeetCodeInterviewStyle,
		locale: UiLocale,
		target_turns: u8,
		due_reviews: &[ReviewItem],
	) -> Self {
		let examples = problem.examples();
		let directive = build_leetcode_interviewer_directive(&problem, style);
		let starter = problem.starter_question.clone();
		Self {
			scenario_id: Some(ScenarioId::LeetCode),
			sub_scenario_id: None,
			leetcode_problem: Some(problem),
			leetcode_style: style,
			system_design_problem: None,
			system_design_level: SystemDesignLevel::default(),
			custom_scenario: None,
			scenario_directive: Some(directive),
			custom_title: None,
			starter_question: starter,
			target_turns: target_turns.max(1),
			extra_turns_added: 0,
			targets: build_target_phrases(examples, locale, due_reviews),
		}
	}

	pub fn for_system_design(
		problem: ResolvedSystemDesignProblem,
		level: SystemDesignLevel,
		locale: UiLocale,
		target_turns: u8,
		due_reviews: &[ReviewItem],
	) -> Self {
		let examples = problem.examples();
		let directive = build_system_design_directive(&problem, level);
		let starter = problem.starter_question.clone();
		Self {
			scenario_id: Some(ScenarioId::SystemDesign),
			sub_scenario_id: None,
			leetcode_problem: None,
			leetcode_style: LeetCodeInterviewStyle::default(),
			system_design_problem: Some(problem),
			system_design_level: level,
			custom_scenario: None,
			scenario_directive: Some(directive),
			custom_title: None,
			starter_question: starter,
			target_turns: target_turns.max(1),
			extra_turns_added: 0,
			targets: build_target_phrases(examples, locale, due_reviews),
		}
	}

	pub fn for_custom_scenario(
		generated: GeneratedCustomScenario,
		target_turns: u8,
		due_reviews: &[ReviewItem],
	) -> Self {
		let mut seen = HashSet::new();
		let mut targets = Vec::with_capacity(generated.target_phrases.len() + 2);
		for tp in &generated.target_phrases {
			let phrase = tp.phrase.trim();
			if phrase.is_empty() || !seen.insert(phrase.to_ascii_lowercase()) {
				continue;
			}
			targets.push(TargetPhrase {
				phrase: phrase.to_string(),
				example_sentence: tp.example_sentence.clone(),
				hint: tp.meaning.clone(),
				is_fsrs_review: false,
				hit_turn_ids: Vec::new(),
			});
		}
		append_due_review_targets(&mut targets, &mut seen, due_reviews);
		let directive = generated.interlocutor_role.clone();
		let starter = generated.starter_question.clone();
		Self {
			scenario_id: Some(ScenarioId::Custom),
			sub_scenario_id: None,
			leetcode_problem: None,
			leetcode_style: LeetCodeInterviewStyle::default(),
			system_design_problem: None,
			system_design_level: SystemDesignLevel::default(),
			custom_scenario: Some(generated),
			scenario_directive: Some(directive),
			custom_title: None,
			starter_question: starter,
			target_turns: target_turns.max(1),
			extra_turns_added: 0,
			targets,
		}
	}

	pub fn for_saved_scenario(
		scenario_str: &str,
		locale: UiLocale,
		target_turns: u8,
		due_reviews: &[ReviewItem],
	) -> Self {
		if let Some((problem, style)) = parse_leetcode_scenario_tag(scenario_str) {
			return Self::for_leetcode(problem, style, locale, target_turns, due_reviews);
		}
		if let Some((problem, level)) = parse_system_design_scenario_tag(scenario_str) {
			return Self::for_system_design(problem, level, locale, target_turns, due_reviews);
		}
		if let Some(title) = parse_custom_scenario_tag(scenario_str) {
			return Self::for_custom_scenario(
				fallback_custom_scenario(title, locale),
				target_turns,
				due_reviews,
			);
		}
		if let Some(sub) = parse_sub_scenario_tag(scenario_str) {
			return Self::for_sub_scenario(sub, locale, target_turns, due_reviews);
		}
		let lower = scenario_str.to_ascii_lowercase();
		let id = ScenarioId::ALL
			.iter()
			.copied()
			.find(|id| {
				scenario_str.eq_ignore_ascii_case(id.english_prompt_desc())
					|| lower.contains(id.slug())
			})
			.unwrap_or(ScenarioId::SmallTalk);
		Self::for_scenario(id, locale, target_turns, due_reviews)
	}

	pub fn for_warmup(card: &MaterialCard, target_turns: u8) -> Self {
		let mut seen = HashSet::new();
		let mut targets = Vec::new();
		for col in &card.collocations {
			let phrase = col.trim();
			if phrase.is_empty() || !seen.insert(phrase.to_ascii_lowercase()) {
				continue;
			}
			targets.push(TargetPhrase {
				phrase: phrase.to_string(),
				example_sentence: String::new(),
				hint: String::new(),
				is_fsrs_review: false,
				hit_turn_ids: Vec::new(),
			});
		}

		Self {
			scenario_id: None,
			sub_scenario_id: None,
			leetcode_problem: None,
			leetcode_style: LeetCodeInterviewStyle::default(),
			system_design_problem: None,
			system_design_level: SystemDesignLevel::default(),
			custom_scenario: None,
			scenario_directive: None,
			custom_title: Some(card.title.clone()),
			starter_question: card.discussion_prompt.clone(),
			target_turns: target_turns.max(1),
			extra_turns_added: 0,
			targets,
		}
	}

	pub fn active_sub_scenario(&self) -> Option<&'static SubScenarioSpec> {
		let cat = self.scenario_id?;
		let sub_id = self.sub_scenario_id?;
		find_sub_scenario(cat, sub_id)
	}

	pub fn technical_interview_kind(&self) -> Option<TechnicalInterviewKind> {
		match self.scenario_id {
			Some(ScenarioId::LeetCode) => Some(TechnicalInterviewKind::LeetCode),
			Some(ScenarioId::SystemDesign) => Some(TechnicalInterviewKind::SystemDesign),
			_ => None,
		}
	}

	pub fn is_technical_interview(&self) -> bool {
		self.technical_interview_kind().is_some()
	}

	pub fn scenario_storage_tag(&self) -> String {
		if let Some(problem) = &self.leetcode_problem {
			return build_leetcode_scenario_tag(problem, self.leetcode_style);
		}
		if let Some(problem) = &self.system_design_problem {
			return build_system_design_scenario_tag(problem, self.system_design_level);
		}
		if let Some(custom) = &self.custom_scenario {
			return build_custom_scenario_tag(&custom.title);
		}
		if let Some(sub) = self.active_sub_scenario() {
			return build_sub_scenario_tag(sub);
		}
		if let Some(id) = self.scenario_id {
			return id.english_prompt_desc().to_string();
		}
		self.custom_title
			.clone()
			.unwrap_or_else(|| ScenarioId::SmallTalk.english_prompt_desc().to_string())
	}

	pub fn effective_target_turns(&self) -> u8 {
		self.target_turns.saturating_add(self.extra_turns_added)
	}

	pub fn extend_turns(&mut self, extra: u8) {
		self.extra_turns_added = self.extra_turns_added.saturating_add(extra);
	}

	pub fn used_target_count(&self) -> usize {
		self.targets.iter().filter(|t| t.is_used()).count()
	}

	pub fn relocalize_hints(&mut self, locale: UiLocale) {
		let examples: Option<&[WorkedExample]> = if let Some(problem) = &self.leetcode_problem {
			Some(problem.examples())
		} else if let Some(problem) = &self.system_design_problem {
			Some(problem.examples())
		} else if let Some(sub) = self.active_sub_scenario() {
			Some(sub.examples)
		} else if self.custom_scenario.is_some() {
			None
		} else {
			self.scenario_id.map(|id| scenario_spec(id).examples)
		};
		let Some(examples) = examples else {
			return;
		};
		for target in &mut self.targets {
			if target.is_fsrs_review {
				continue;
			}
			if let Some(ex) = examples
				.iter()
				.find(|ex| ex.phrase.eq_ignore_ascii_case(&target.phrase))
			{
				target.hint = ex.meaning.get(locale).to_string();
			}
		}
	}

	pub fn record_utterance(&mut self, turn_id: TurnId, text: &str) -> Vec<String> {
		let text_tokens = normalize_tokens(text);
		if text_tokens.is_empty() {
			return Vec::new();
		}

		let mut newly_activated = Vec::new();
		for target in &mut self.targets {
			if target.hit_turn_ids.contains(&turn_id) {
				continue;
			}
			if phrase_matches_tokens(&target.phrase, &text_tokens) {
				let was_used = target.is_used();
				target.hit_turn_ids.push(turn_id);
				if !was_used {
					newly_activated.push(target.phrase.clone());
				}
			}
		}
		newly_activated
	}
}

fn normalize_tokens(s: &str) -> Vec<String> {
	s.split(|c: char| !c.is_alphanumeric())
		.filter(|tok| !tok.is_empty())
		.map(|tok| tok.to_ascii_lowercase())
		.collect()
}

fn is_article(tok: &str) -> bool {
	matches!(tok, "a" | "an" | "the")
}

fn is_particle_or_prep(tok: &str) -> bool {
	matches!(
		tok,
		"in" | "on" | "at" | "to" | "of" | "up" | "by" | "for" | "off" | "out" | "into" | "with"
			| "from" | "over" | "down"
	)
}

fn token_matches_inflected(phrase_tok: &str, text_tok: &str) -> bool {
	if phrase_tok == text_tok {
		return true;
	}
	if is_particle_or_prep(phrase_tok) {
		return false;
	}
	let irregular_match = matches!(
		(phrase_tok, text_tok),
		("run", "ran")
			| ("pay", "paid")
			| ("take", "took" | "taken")
			| ("catch", "caught")
			| ("strike", "struck")
			| ("wind", "wound")
	);
	if irregular_match {
		return true;
	}
	if phrase_tok.len() >= 4 {
		let stem = phrase_tok.strip_suffix('e').unwrap_or(phrase_tok);
		text_tok.starts_with(&phrase_tok[..4])
			|| (stem.len() >= 3 && text_tok.starts_with(stem))
	} else if phrase_tok.len() == 3 {
		text_tok.starts_with(phrase_tok) && text_tok.len() > 3
	} else {
		false
	}
}

fn phrase_matches_tokens(phrase: &str, text_tokens: &[String]) -> bool {
	let phrase_tokens = normalize_tokens(phrase);
	if phrase_tokens.is_empty() {
		return false;
	}
	if text_tokens.len() >= phrase_tokens.len()
		&& text_tokens
			.windows(phrase_tokens.len())
			.any(|w| w == phrase_tokens.as_slice())
	{
		return true;
	}

	let required: Vec<&str> = phrase_tokens
		.iter()
		.map(String::as_str)
		.filter(|tok| !is_article(tok))
		.collect();
	if required.is_empty() {
		return false;
	}
	required
		.iter()
		.all(|pt| text_tokens.iter().any(|tt| token_matches_inflected(pt, tt)))
}

#[derive(Debug, Clone, PartialEq)]
pub struct TakeawayUpgrade {
	pub turn_id: TurnId,
	pub original: String,
	pub upgraded: String,
	pub explanation: String,
	pub retry_delta_pct: Option<f32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SessionLearningSummary {
	pub user_turns: usize,
	pub target_turns: u8,
	pub mission_completed: bool,
	pub targets_used: usize,
	pub targets_total: usize,
	pub uptake_completed: usize,
	pub total_diagnosed_turns: usize,
	pub avg_pronunciation_pct: Option<f32>,
	pub best_retry_gain_pct: Option<f32>,
	pub upgrades: Vec<TakeawayUpgrade>,
	pub saved_collocations: Vec<String>,
	pub weak_words: Vec<String>,
}

pub fn build_session_summary(
	mission: &SessionMission,
	turns: &[TurnRecord],
	cards: &[&CoachDiagnosis],
	stages: &HashMap<TurnId, TurnLearningStage>,
	retry_gains: &HashMap<TurnId, f32>,
) -> SessionLearningSummary {
	let user_turns = turns.iter().filter(|t| t.role == TurnRole::User).count();
	let target_turns = mission.effective_target_turns();
	let mission_completed = user_turns >= target_turns as usize;
	let targets_used = mission.used_target_count();
	let targets_total = mission.targets.len();

	let mut total_diagnosed_turns = 0usize;
	let mut uptake_completed = 0usize;
	let mut pron_sum = 0.0_f64;
	let mut pron_count = 0usize;
	let mut upgrades = Vec::new();
	let mut saved_collocations = Vec::new();
	let mut seen_collocations = HashSet::new();
	let mut weak_words = Vec::new();
	let mut seen_weak_words = HashSet::new();

	for card in cards {
		for w in &card.words {
			pron_sum += (w.pronunciation_score * 100.0) as f64;
			pron_count += 1;
			if w.pronunciation_score < 0.72 || w.traffic_light == TrafficLight::Red {
				let clean = w
					.word
					.trim_matches(|c: char| !c.is_alphanumeric())
					.to_ascii_lowercase();
				if !clean.is_empty() && seen_weak_words.insert(clean.clone()) {
					weak_words.push(clean);
				}
			}
		}

		if card.status != AnalysisStatus::Completed {
			continue;
		}
		total_diagnosed_turns += 1;
		if matches!(
			stages.get(&card.turn_id),
			Some(TurnLearningStage::Drilled | TurnLearningStage::Mastered)
		) {
			uptake_completed += 1;
		}

		let original = if card.grammar_original.trim().is_empty() {
			card.verbatim_text.trim()
		} else {
			card.grammar_original.trim()
		};
		let upgraded = pick_upgrade_text(original, card);
		if let Some(upgraded) = upgraded {
			let explanation = if !card.grammar_explanation_zh.trim().is_empty() {
				card.grammar_explanation_zh.trim().to_string()
			} else {
				card.chinglish_note_zh.trim().to_string()
			};
			upgrades.push(TakeawayUpgrade {
				turn_id: card.turn_id,
				original: original.to_string(),
				upgraded,
				explanation,
				retry_delta_pct: retry_gains.get(&card.turn_id).copied(),
			});
		}

		for col in &card.collocations_to_save {
			let trimmed = col.trim();
			if !trimmed.is_empty() && seen_collocations.insert(trimmed.to_ascii_lowercase()) {
				saved_collocations.push(trimmed.to_string());
			}
		}
	}

	let avg_pronunciation_pct = if pron_count > 0 {
		Some((pron_sum / pron_count as f64) as f32)
	} else {
		None
	};

	let best_retry_gain_pct = retry_gains
		.values()
		.copied()
		.filter(|v| v.is_finite())
		.max_by(f32::total_cmp);

	SessionLearningSummary {
		user_turns,
		target_turns,
		mission_completed,
		targets_used,
		targets_total,
		uptake_completed,
		total_diagnosed_turns,
		avg_pronunciation_pct,
		best_retry_gain_pct,
		upgrades,
		saved_collocations,
		weak_words,
	}
}

fn pick_upgrade_text(original: &str, card: &CoachDiagnosis) -> Option<String> {
	for candidate in [
		card.grammar_corrected.trim(),
		card.native_casual.trim(),
		card.native_workplace.trim(),
	] {
		if !candidate.is_empty() && !candidate.eq_ignore_ascii_case(original) {
			return Some(candidate.to_string());
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::models::{FsrsState, Millis, ReviewItemId, ReviewItemKind, SessionId, WordTiming};

	fn sample_review(key: &str, hint: &str, example: &str) -> ReviewItem {
		ReviewItem {
			id: ReviewItemId::new_v7(),
			session_id: None,
			kind: ReviewItemKind::Collocation,
			key: key.to_string(),
			prompt_hint: hint.to_string(),
			examples: vec![example.to_string()],
			focus_words: Vec::new(),
			stability: 1.0,
			difficulty: 5.0,
			reps: 1,
			lapses: 0,
			state: FsrsState::Review,
			due_at_ms: 0,
			last_reviewed_at_ms: None,
		}
	}

	#[test]
	fn record_utterance_handles_exact_case_inflected_and_dedupes() {
		let reviews = vec![
			sample_review("collocation:work remotely", "遠距辦公", "I work remotely twice a week."),
			sample_review("word:maintainability", "Pronounce maintainability clearly", ""),
			sample_review("grammar:skip me", "ignored grammar key", ""),
			sample_review("collocation:third ignored", "capped at two", ""),
		];
		let mut mission = SessionMission::for_scenario(ScenarioId::SmallTalk, UiLocale::ZhTw, 5, &reviews);
		assert_eq!(mission.targets.len(), 5);
		assert_eq!(mission.targets.iter().filter(|t| t.is_fsrs_review).count(), 2);

		let t1 = TurnId::new_v7();
		let hits1 = mission.record_utterance(t1, "I finally SWITCHED off on Sunday!");
		assert_eq!(hits1, vec!["switch off".to_string()]);
		assert_eq!(mission.used_target_count(), 1);

		let dup = mission.record_utterance(t1, "Still switching off on Sunday.");
		assert!(dup.is_empty());
		let switch_target = mission
			.targets
			.iter()
			.find(|t| t.phrase == "switch off")
			.unwrap();
		assert_eq!(switch_target.hit_turn_ids, vec![t1]);

		let t2 = TurnId::new_v7();
		let hits2 = mission.record_utterance(t2, "We played it by ear and I also work remotely.");
		assert_eq!(
			hits2,
			vec!["play it by ear".to_string(), "work remotely".to_string()]
		);
		assert_eq!(mission.used_target_count(), 3);

		let t3 = TurnId::new_v7();
		let no_false_pos = mission.record_utterance(t3, "I flipped the switch yesterday.");
		assert!(no_false_pos.is_empty());
	}

	#[test]
	fn advance_stage_is_monotonic_state_machine() {
		let s0 = TurnLearningStage::default();
		assert_eq!(s0, TurnLearningStage::Analyzing);

		assert_eq!(
			advance_stage(s0, LearningStageEvent::ListenedNative),
			TurnLearningStage::Analyzing
		);
		let s1 = advance_stage(s0, LearningStageEvent::DiagnosisCompleted);
		assert_eq!(s1, TurnLearningStage::NeedsUptake);

		let s2 = advance_stage(s1, LearningStageEvent::ListenedNative);
		assert_eq!(s2, TurnLearningStage::Drilled);
		assert_eq!(
			advance_stage(s2, LearningStageEvent::DiagnosisCompleted),
			TurnLearningStage::Drilled
		);

		let s3 = advance_stage(s2, LearningStageEvent::RatedFsrs);
		assert_eq!(s3, TurnLearningStage::Mastered);
		assert_eq!(
			advance_stage(s3, LearningStageEvent::ListenedNative),
			TurnLearningStage::Mastered
		);
		assert_eq!(
			advance_stage(s1, LearningStageEvent::MarkedUnderstood),
			TurnLearningStage::Mastered
		);
	}

	#[test]
	fn relocalize_hints_updates_scenario_hints_without_losing_hits() {
		let reviews = vec![sample_review("collocation:keep in touch", "custom fsrs hint", "")];
		let mut mission = SessionMission::for_scenario(ScenarioId::Debate, UiLocale::ZhTw, 5, &reviews);
		let first_phrase = mission.targets[0].phrase.clone();
		let t1 = TurnId::new_v7();
		mission.record_utterance(t1, &format!("I think {first_phrase} is key here."));
		assert!(mission.used_target_count() >= 1);

		mission.relocalize_hints(UiLocale::En);
		let first = mission.targets.iter().find(|t| t.phrase == first_phrase).unwrap();
		assert_eq!(first.hit_turn_ids, vec![t1]);
		let expected_en = default_sub_scenario(ScenarioId::Debate)
			.unwrap()
			.examples[0]
			.meaning
			.get(UiLocale::En);
		assert_eq!(first.hint, expected_en);
		let fsrs = mission
			.targets
			.iter()
			.find(|t| t.phrase == "keep in touch")
			.unwrap();
		assert_eq!(fsrs.hint, "custom fsrs hint");
	}

	#[test]
	fn saved_scenario_restores_sub_scenario_and_leetcode_missions() {
		let lunch = find_sub_scenario(ScenarioId::SmallTalk, "lunch_food_spot").unwrap();
		let mission = SessionMission::for_sub_scenario(lunch, UiLocale::ZhTw, 5, &[]);
		let tag = mission.scenario_storage_tag();
		let restored = SessionMission::for_saved_scenario(&tag, UiLocale::En, 5, &[]);
		assert_eq!(restored.scenario_id, Some(ScenarioId::SmallTalk));
		assert_eq!(restored.sub_scenario_id, Some("lunch_food_spot"));
		assert!(restored.scenario_directive.is_some());
		assert!(!restored.is_technical_interview());

		let lc_custom = crate::leetcode::resolve_leetcode_input("560 Subarray Sum Equals K");
		let lc_mission = SessionMission::for_leetcode(
			lc_custom,
			LeetCodeInterviewStyle::BarRaiser,
			UiLocale::ZhTw,
			5,
			&[],
		);
		assert!(lc_mission.is_technical_interview());
		let lc_tag = lc_mission.scenario_storage_tag();
		let lc_restored = SessionMission::for_saved_scenario(&lc_tag, UiLocale::En, 5, &[]);
		assert_eq!(lc_restored.scenario_id, Some(ScenarioId::LeetCode));
		assert_eq!(lc_restored.leetcode_style, LeetCodeInterviewStyle::BarRaiser);
		assert_eq!(
			lc_restored.leetcode_problem.as_ref().map(|p| p.number),
			Some(Some(560))
		);
		assert!(lc_restored.scenario_directive.as_deref().unwrap_or("").contains("560"));
	}

	#[test]
	fn build_session_summary_aggregates_progress_pronunciation_and_takeaways() {
		let mut mission = SessionMission::for_scenario(ScenarioId::Standup, UiLocale::En, 2, &[]);
		let sid = SessionId::new_v7();
		let t1 = TurnId::new_v7();
		let t2 = TurnId::new_v7();
		let a1 = TurnId::new_v7();
		let p1 = mission.targets[0].phrase.clone();
		let p2 = mission.targets[1].phrase.clone();
		mission.record_utterance(t1, &format!("Yesterday we managed to {p1} before lunch."));
		mission.record_utterance(t2, &format!("Today I need to {p2} on the auth service."));

		let turns = vec![
			TurnRecord {
				turn_id: t1,
				session_id: sid,
				seq: 1,
				role: TurnRole::User,
				fast_transcript: "We are on track to finish today.".into(),
				audio_rel_path: None,
				duration_ms: Millis(2000),
				created_at_epoch_ms: 1000,
			},
			TurnRecord {
				turn_id: a1,
				session_id: sid,
				seq: 2,
				role: TurnRole::Assistant,
				fast_transcript: "Great, any blockers?".into(),
				audio_rel_path: None,
				duration_ms: Millis(1200),
				created_at_epoch_ms: 2000,
			},
			TurnRecord {
				turn_id: t2,
				session_id: sid,
				seq: 3,
				role: TurnRole::User,
				fast_transcript: "I ran into a timeout bug.".into(),
				audio_rel_path: None,
				duration_ms: Millis(2100),
				created_at_epoch_ms: 3000,
			},
		];

		let mut card1 = CoachDiagnosis::pending(t1, "We are on track to finish today.".into());
		card1.status = AnalysisStatus::Completed;
		card1.grammar_corrected = "We're on track to finish today.".into();
		card1.grammar_explanation_zh = "口語縮寫更自然。".into();
		card1.collocations_to_save = vec!["on track to".into(), "ship on time".into()];
		card1.words = vec![
			WordTiming {
				word: "track".into(),
				start_ms: Millis(0),
				end_ms: Millis(300),
				pronunciation_score: 0.90,
				traffic_light: TrafficLight::Green,
				phonemes: Vec::new(),
			},
			WordTiming {
				word: "finish,".into(),
				start_ms: Millis(300),
				end_ms: Millis(600),
				pronunciation_score: 0.50,
				traffic_light: TrafficLight::Red,
				phonemes: Vec::new(),
			},
		];

		let mut card2 = CoachDiagnosis::pending(t2, "I ran into a timeout bug.".into());
		card2.status = AnalysisStatus::Completed;
		card2.grammar_corrected = "I ran into a timeout bug.".into();
		card2.native_workplace = "I ran into an intermittent timeout issue.".into();
		card2.chinglish_note_zh = "職場上用 intermittent issue 更精確。".into();
		card2.collocations_to_save = vec!["On Track To".into()];
		card2.words = vec![WordTiming {
			word: "timeout".into(),
			start_ms: Millis(0),
			end_ms: Millis(400),
			pronunciation_score: 0.70,
			traffic_light: TrafficLight::Yellow,
			phonemes: Vec::new(),
		}];

		let mut stages = HashMap::new();
		stages.insert(t1, TurnLearningStage::Mastered);
		stages.insert(t2, TurnLearningStage::NeedsUptake);

		let mut retry_gains = HashMap::new();
		retry_gains.insert(t1, 14.5);
		retry_gains.insert(t2, 6.0);

		let summary = build_session_summary(&mission, &turns, &[&card1, &card2], &stages, &retry_gains);
		assert_eq!(summary.user_turns, 2);
		assert_eq!(summary.target_turns, 2);
		assert!(summary.mission_completed);
		assert_eq!(summary.targets_used, 2);
		assert_eq!(summary.targets_total, 3);
		assert_eq!(summary.total_diagnosed_turns, 2);
		assert_eq!(summary.uptake_completed, 1);
		assert!((summary.avg_pronunciation_pct.unwrap() - 70.0).abs() < 0.01);
		assert_eq!(summary.best_retry_gain_pct, Some(14.5));
		assert_eq!(summary.upgrades.len(), 2);
		assert_eq!(summary.upgrades[0].retry_delta_pct, Some(14.5));
		assert_eq!(
			summary.upgrades[1].upgraded,
			"I ran into an intermittent timeout issue."
		);
		assert_eq!(summary.saved_collocations, vec!["on track to", "ship on time"]);
		assert_eq!(summary.weak_words, vec!["finish", "timeout"]);

		mission.extend_turns(3);
		assert_eq!(mission.effective_target_turns(), 5);
		let extended = build_session_summary(&mission, &turns, &[&card1, &card2], &stages, &retry_gains);
		assert!(!extended.mission_completed);
	}
}
