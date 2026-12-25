use crate::config::UiLocale;
use crate::feedback_parser::{contains_cjk, extract_repaired_json};
use crate::learning::LocalizedText;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TechnicalInterviewKind {
	LeetCode,
	SystemDesign,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RubricDimension {
	pub key: &'static str,
	pub label: LocalizedText,
	pub score_pct: u8,
	pub matched_signals: Vec<String>,
	pub missing_tip: LocalizedText,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TechnicalInterviewScorecard {
	pub kind: TechnicalInterviewKind,
	pub overall_pct: u8,
	pub dimensions: Vec<RubricDimension>,
	pub scratchpad_used: bool,
	pub verdict: LocalizedText,
}

struct SignalGroup {
	label: &'static str,
	patterns: &'static [&'static str],
}

struct DimensionSpec {
	key: &'static str,
	label: LocalizedText,
	signals: &'static [SignalGroup],
	coaching_tip: LocalizedText,
	strong_tip: LocalizedText,
	blend_pronunciation: bool,
	include_turn_depth: bool,
}

const LEETCODE_DIMENSIONS: [DimensionSpec; 4] = [
	DimensionSpec {
		key: "clarification",
		label: LocalizedText {
			zh_tw: "限制條件與邊界案例",
			zh_cn: "限制条件与边界情况",
			en: "Constraints & Edge Cases",
		},
		signals: &[
			SignalGroup { label: "constraints", patterns: &["constraint"] },
			SignalGroup { label: "edge cases", patterns: &["edge case"] },
			SignalGroup { label: "empty input", patterns: &["empty"] },
			SignalGroup { label: "null handling", patterns: &["null"] },
			SignalGroup { label: "duplicates", patterns: &["duplicate"] },
			SignalGroup { label: "sorted order", patterns: &["sorted"] },
			SignalGroup { label: "negative values", patterns: &["negative"] },
			SignalGroup { label: "overflow", patterns: &["overflow"] },
			SignalGroup { label: "value range", patterns: &["range"] },
			SignalGroup { label: "input size", patterns: &["size"] },
			SignalGroup { label: "bounds", patterns: &["bound"] },
			SignalGroup { label: "assumptions", patterns: &["assume"] },
			SignalGroup { label: "clarification", patterns: &["clarify"] },
			SignalGroup { label: "input validity", patterns: &["valid"] },
			SignalGroup { label: "input format", patterns: &["input"] },
			SignalGroup { label: "limits", patterns: &["limit"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "先口頭確認輸入規模、空值、重複元素與邊界條件，再開始寫法討論。",
			zh_cn: "先口头确认输入规模、空值、重复元素与边界条件，再开始讨论解法。",
			en: "Clarify input size, empty/null cases, duplicates, and bounds before jumping into code.",
		},
		strong_tip: LocalizedText {
			zh_tw: "限制條件與邊界案例釐清到位，展現資深工程師的防禦性思維。",
			zh_cn: "限制条件与边界情况澄清到位，展现了资深工程师的防御性思维。",
			en: "Strong upfront clarification of constraints and edge cases.",
		},
		blend_pronunciation: false,
		include_turn_depth: false,
	},
	DimensionSpec {
		key: "approach",
		label: LocalizedText {
			zh_tw: "解題思路與資料結構",
			zh_cn: "解题思路与数据结构",
			en: "Approach & Data Structures",
		},
		signals: &[
			SignalGroup { label: "brute force", patterns: &["brute force"] },
			SignalGroup { label: "optimal approach", patterns: &["optimal"] },
			SignalGroup { label: "hash map", patterns: &["hash map", "hashmap", "dictionary"] },
			SignalGroup { label: "set", patterns: &["set"] },
			SignalGroup { label: "two pointers", patterns: &["two pointer"] },
			SignalGroup { label: "sliding window", patterns: &["sliding window"] },
			SignalGroup { label: "binary search", patterns: &["binary search"] },
			SignalGroup { label: "heap", patterns: &["heap", "priority queue"] },
			SignalGroup { label: "stack", patterns: &["stack"] },
			SignalGroup { label: "queue", patterns: &["queue"] },
			SignalGroup { label: "monotonic", patterns: &["monotonic"] },
			SignalGroup { label: "linked list", patterns: &["linked list"] },
			SignalGroup { label: "tree", patterns: &["tree"] },
			SignalGroup { label: "graph", patterns: &["graph"] },
			SignalGroup { label: "BFS", patterns: &["bfs"] },
			SignalGroup { label: "DFS", patterns: &["dfs"] },
			SignalGroup { label: "dynamic programming", patterns: &["dynamic programming", "dp"] },
			SignalGroup { label: "memoization", patterns: &["memoization"] },
			SignalGroup { label: "greedy", patterns: &["greedy"] },
			SignalGroup { label: "trie", patterns: &["trie"] },
			SignalGroup { label: "invariant", patterns: &["invariant"] },
			SignalGroup { label: "trade-off", patterns: &["trade-off", "tradeoff"] },
			SignalGroup { label: "cache", patterns: &["cache"] },
			SignalGroup { label: "eviction", patterns: &["evict"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "先提暴力解作為基準，再清楚點出選用的資料結構與取捨理由。",
			zh_cn: "先提暴力解作为基准，再清楚点出选用的数据结构与取舍理由。",
			en: "Contrast a brute-force baseline against your optimal data structure and explain the trade-off.",
		},
		strong_tip: LocalizedText {
			zh_tw: "解法脈絡與資料結構選型明確，權衡取捨說服力高。",
			zh_cn: "解法脉络与数据结构选型明确，权衡取舍说服力高。",
			en: "Clear algorithmic direction with well-justified data structure choices.",
		},
		blend_pronunciation: false,
		include_turn_depth: false,
	},
	DimensionSpec {
		key: "complexity",
		label: LocalizedText {
			zh_tw: "時間與空間複雜度",
			zh_cn: "时间与空间复杂度",
			en: "Time & Space Big-O",
		},
		signals: &[
			SignalGroup { label: "O(1)", patterns: &["o(1)", "o of 1"] },
			SignalGroup { label: "O(n)", patterns: &["o(n)", "o of n"] },
			SignalGroup { label: "O(log n)", patterns: &["o(log", "o of log"] },
			SignalGroup { label: "O(n log n)", patterns: &["o(n log"] },
			SignalGroup { label: "O(n^2)", patterns: &["o(n^2)"] },
			SignalGroup { label: "O(m)", patterns: &["o(m"] },
			SignalGroup { label: "O(k)", patterns: &["o(k"] },
			SignalGroup { label: "Big-O", patterns: &["big o"] },
			SignalGroup { label: "time complexity", patterns: &["time complexity"] },
			SignalGroup { label: "space complexity", patterns: &["space complexity"] },
			SignalGroup { label: "linear", patterns: &["linear"] },
			SignalGroup { label: "logarithmic", patterns: &["logarithmic"] },
			SignalGroup { label: "constant time", patterns: &["constant time"] },
			SignalGroup { label: "constant space", patterns: &["constant space"] },
			SignalGroup { label: "quadratic", patterns: &["quadratic"] },
			SignalGroup { label: "amortized", patterns: &["amortized"] },
			SignalGroup { label: "memory", patterns: &["memory"] },
			SignalGroup { label: "auxiliary space", patterns: &["auxiliary"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "明確報出時間與空間複雜度（如 O(n) time、O(1) auxiliary space）並說明瓶頸來源。",
			zh_cn: "明确报出时间与空间复杂度（如 O(n) time、O(1) auxiliary space）并说明瓶颈来源。",
			en: "State both time and space Big-O explicitly and tie each term back to your loops or storage.",
		},
		strong_tip: LocalizedText {
			zh_tw: "時間與空間複雜度分析精準，能自然用英文說明 Big-O 成本。",
			zh_cn: "时间与空间复杂度分析精准，能自然用英文说明 Big-O 成本。",
			en: "Solid Big-O analysis covering both runtime and memory costs.",
		},
		blend_pronunciation: false,
		include_turn_depth: false,
	},
	DimensionSpec {
		key: "delivery",
		label: LocalizedText {
			zh_tw: "手動推演與口說清晰度",
			zh_cn: "手动推演与口语清晰度",
			en: "Dry Run & Spoken Clarity",
		},
		signals: &[
			SignalGroup { label: "example", patterns: &["example"] },
			SignalGroup { label: "walkthrough", patterns: &["walk through", "walkthrough"] },
			SignalGroup { label: "trace", patterns: &["trace"] },
			SignalGroup { label: "dry run", patterns: &["dry run"] },
			SignalGroup { label: "step by step", patterns: &["step by step"] },
			SignalGroup { label: "hypothetical case", patterns: &["suppose"] },
			SignalGroup { label: "branch case", patterns: &["case where"] },
			SignalGroup { label: "pointer state", patterns: &["pointer"] },
			SignalGroup { label: "iteration", patterns: &["iteration"] },
			SignalGroup { label: "return value", patterns: &["return"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "帶一個具體小範例逐步 dry run 指標變化與回傳值，讓面試官聽得見你的推演。",
			zh_cn: "带一个具体小样例逐步 dry run 指针变化与返回值，让面试官听见你的推演过程。",
			en: "Walk through a concrete example step by step, narrating pointer states and return values aloud.",
		},
		strong_tip: LocalizedText {
			zh_tw: "口頭推演條理分明、節奏清楚，整體面試溝通感很流暢。",
			zh_cn: "口头推演条理分明、节奏清楚，整体面试沟通感很流畅。",
			en: "Clear step-by-step dry run and confident spoken communication.",
		},
		blend_pronunciation: true,
		include_turn_depth: true,
	},
];

const SYSTEM_DESIGN_DIMENSIONS: [DimensionSpec; 4] = [
	DimensionSpec {
		key: "requirements",
		label: LocalizedText {
			zh_tw: "需求釐清與規模估算",
			zh_cn: "需求澄清与规模估算",
			en: "Requirements & Scale Estimation",
		},
		signals: &[
			SignalGroup { label: "QPS", patterns: &["qps"] },
			SignalGroup { label: "RPS", patterns: &["rps"] },
			SignalGroup { label: "DAU", patterns: &["dau"] },
			SignalGroup { label: "latency", patterns: &["latency"] },
			SignalGroup { label: "throughput", patterns: &["throughput"] },
			SignalGroup { label: "storage", patterns: &["storage"] },
			SignalGroup { label: "bandwidth", patterns: &["bandwidth"] },
			SignalGroup { label: "read-heavy", patterns: &["read-heavy", "read heavy"] },
			SignalGroup { label: "write-heavy", patterns: &["write-heavy", "write heavy"] },
			SignalGroup { label: "functional", patterns: &["functional"] },
			SignalGroup { label: "non-functional", patterns: &["non-functional"] },
			SignalGroup { label: "SLA", patterns: &["sla"] },
			SignalGroup { label: "availability", patterns: &["availability"] },
			SignalGroup { label: "consistency", patterns: &["consistency"] },
			SignalGroup { label: "estimation", patterns: &["estimate"] },
			SignalGroup { label: "million scale", patterns: &["million"] },
			SignalGroup { label: "billion scale", patterns: &["billion"] },
			SignalGroup { label: "clarification", patterns: &["clarify"] },
			SignalGroup { label: "scope", patterns: &["scope"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "開場先切分功能與非功能需求，並做背信封估算（QPS、延遲目標與儲存量）。",
			zh_cn: "开场先切分功能与非功能需求，并做粗略估算（QPS、延迟目标与存储量）。",
			en: "Open by scoping functional/non-functional goals and estimating QPS, latency targets, and storage.",
		},
		strong_tip: LocalizedText {
			zh_tw: "需求邊界與流量規模估算扎實，為後續架構決策打下清楚依據。",
			zh_cn: "需求边界与流量规模估算扎实，为后续架构决策打下清楚依据。",
			en: "Well-scoped requirements backed by concrete traffic and capacity estimates.",
		},
		blend_pronunciation: false,
		include_turn_depth: false,
	},
	DimensionSpec {
		key: "architecture",
		label: LocalizedText {
			zh_tw: "API、資料模型與架構",
			zh_cn: "API、数据模型与架构",
			en: "API, Data Model & Architecture",
		},
		signals: &[
			SignalGroup { label: "API", patterns: &["api"] },
			SignalGroup { label: "REST", patterns: &["rest"] },
			SignalGroup { label: "gRPC", patterns: &["grpc"] },
			SignalGroup { label: "WebSocket", patterns: &["websocket"] },
			SignalGroup { label: "schema", patterns: &["schema"] },
			SignalGroup { label: "database", patterns: &["database"] },
			SignalGroup { label: "SQL", patterns: &["sql"] },
			SignalGroup { label: "NoSQL", patterns: &["nosql"] },
			SignalGroup { label: "Postgres", patterns: &["postgres"] },
			SignalGroup { label: "Cassandra", patterns: &["cassandra"] },
			SignalGroup { label: "Redis", patterns: &["redis"] },
			SignalGroup { label: "cache", patterns: &["cache"] },
			SignalGroup { label: "CDN", patterns: &["cdn"] },
			SignalGroup { label: "load balancer", patterns: &["load balancer"] },
			SignalGroup { label: "queue", patterns: &["queue"] },
			SignalGroup { label: "Kafka", patterns: &["kafka"] },
			SignalGroup { label: "worker", patterns: &["worker"] },
			SignalGroup { label: "microservice", patterns: &["microservice"] },
			SignalGroup { label: "gateway", patterns: &["gateway"] },
			SignalGroup { label: "index", patterns: &["index"] },
			SignalGroup { label: "table", patterns: &["table"] },
			SignalGroup { label: "endpoint", patterns: &["endpoint"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "補足核心 API 契約、資料表 Schema 與讀寫路徑中的關鍵組件（快取、佇列、閘道）。",
			zh_cn: "补足核心 API 契约、数据表 Schema 与读写路径中的关键组件（缓存、队列、网关）。",
			en: "Define core API endpoints, storage schema, and end-to-end read/write components explicitly.",
		},
		strong_tip: LocalizedText {
			zh_tw: "高階架構與資料流脈絡清晰，組件選型貼合業務讀寫特性。",
			zh_cn: "高层架构与数据流脉络清晰，组件选型贴合业务读写特性。",
			en: "Cohesive end-to-end architecture with clear API, schema, and storage choices.",
		},
		blend_pronunciation: false,
		include_turn_depth: false,
	},
	DimensionSpec {
		key: "scaling",
		label: LocalizedText {
			zh_tw: "瓶頸、分片與權衡取捨",
			zh_cn: "瓶颈、分片与权衡取舍",
			en: "Bottlenecks, Sharding & Trade-offs",
		},
		signals: &[
			SignalGroup { label: "sharding", patterns: &["shard"] },
			SignalGroup { label: "partitioning", patterns: &["partition"] },
			SignalGroup { label: "replication", patterns: &["replication", "replica"] },
			SignalGroup { label: "consistent hashing", patterns: &["consistent hashing"] },
			SignalGroup { label: "hot key", patterns: &["hot key", "hotkey"] },
			SignalGroup { label: "fan-out", patterns: &["fan-out", "fanout"] },
			SignalGroup { label: "rate limiting", patterns: &["rate limit"] },
			SignalGroup { label: "backpressure", patterns: &["backpressure"] },
			SignalGroup { label: "CAP theorem", patterns: &["cap"] },
			SignalGroup { label: "eventual consistency", patterns: &["eventual"] },
			SignalGroup { label: "strong consistency", patterns: &["strong consistency"] },
			SignalGroup { label: "trade-off", patterns: &["trade-off", "tradeoff"] },
			SignalGroup { label: "bottleneck", patterns: &["bottleneck"] },
			SignalGroup { label: "scaling", patterns: &["scale"] },
			SignalGroup { label: "horizontal scaling", patterns: &["horizontal"] },
			SignalGroup { label: "async processing", patterns: &["async"] },
			SignalGroup { label: "batching", patterns: &["batch"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "主動點出單點瓶頸，並說明分片鍵、熱點 key 緩解與一致性／可用性取捨。",
			zh_cn: "主动点出单点瓶颈，并说明分片键、热点 key 缓解与一致性／可用性取舍。",
			en: "Call out scaling bottlenecks proactively and explain sharding keys, hot-key mitigation, and trade-offs.",
		},
		strong_tip: LocalizedText {
			zh_tw: "擴展性與權衡討論深入，能兼顧分片策略、熱點與非同步削峰。",
			zh_cn: "扩展性与权衡讨论深入，能兼顾分片策略、热点与异步削峰。",
			en: "Strong depth on scaling bottlenecks, partitioning strategies, and explicit trade-offs.",
		},
		blend_pronunciation: false,
		include_turn_depth: false,
	},
	DimensionSpec {
		key: "reliability",
		label: LocalizedText {
			zh_tw: "容錯可靠性與口說清晰度",
			zh_cn: "容错可靠性与口语清晰度",
			en: "Fault Tolerance & Spoken Clarity",
		},
		signals: &[
			SignalGroup { label: "failover", patterns: &["failover"] },
			SignalGroup { label: "retries", patterns: &["retry", "retries"] },
			SignalGroup { label: "idempotency", patterns: &["idempoten"] },
			SignalGroup { label: "circuit breaker", patterns: &["circuit breaker"] },
			SignalGroup { label: "dead letter queue", patterns: &["dead letter", "dlq"] },
			SignalGroup { label: "monitoring", patterns: &["monitoring"] },
			SignalGroup { label: "metrics", patterns: &["metric"] },
			SignalGroup { label: "alerting", patterns: &["alert"] },
			SignalGroup { label: "SPOF", patterns: &["single point of failure", "spof"] },
			SignalGroup { label: "graceful degradation", patterns: &["graceful", "degradation"] },
			SignalGroup { label: "outage handling", patterns: &["outage"] },
			SignalGroup { label: "multi-region", patterns: &["multi-region"] },
			SignalGroup { label: "backup", patterns: &["backup"] },
			SignalGroup { label: "quorum", patterns: &["quorum"] },
		],
		coaching_tip: LocalizedText {
			zh_tw: "補上故障演練視角：冪等重試、熔斷降級、監控告警與跨區 failover。",
			zh_cn: "补上故障演练视角：幂等重试、熔断降级、监控告警与跨区 failover。",
			en: "Cover failure modes explicitly: idempotent retries, circuit breakers, monitoring, and failover.",
		},
		strong_tip: LocalizedText {
			zh_tw: "容錯設計與口語表達兼具，能清楚交代故障恢復與可觀測性。",
			zh_cn: "容错设计与口语表达兼具，能清楚交代故障恢复与可观测性。",
			en: "Thorough fault-tolerance reasoning delivered with clear spoken structure.",
		},
		blend_pronunciation: true,
		include_turn_depth: false,
	},
];

fn contains_signal(haystack: &str, pattern: &str) -> bool {
	if pattern.is_empty() || haystack.len() < pattern.len() {
		return false;
	}
	let exact_right = (pattern.len() <= 3 && !pattern.contains('('))
		|| matches!(pattern, "rest" | "grpc" | "spof");
	let bytes = haystack.as_bytes();
	let mut search_from = 0;

	while let Some(rel) = haystack[search_from..].find(pattern) {
		let start = search_from + rel;
		let end = start + pattern.len();
		let left_ok = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
		let right_ok = !exact_right
			|| end >= bytes.len()
			|| !bytes[end].is_ascii_alphanumeric()
			|| (bytes[end] == b's'
				&& (end + 1 >= bytes.len() || !bytes[end + 1].is_ascii_alphanumeric()));
		if left_ok && right_ok {
			return true;
		}
		search_from = start + 1;
	}
	false
}

fn match_signal_group(haystack: &str, group: &SignalGroup) -> bool {
	group.patterns.iter().any(|p| contains_signal(haystack, p))
}

fn score_signal_dimension(
	spoken_hits: usize,
	scratchpad_only_hits: usize,
	spoken_words: usize,
) -> f32 {
	if spoken_words == 0 && spoken_hits == 0 && scratchpad_only_hits == 0 {
		return 0.0;
	}
	let effective_hits = spoken_hits as f32 + scratchpad_only_hits as f32 * 0.75;
	let signal_pts = if effective_hits <= 0.0 {
		0.0
	} else if effective_hits < 1.0 {
		32.0 * effective_hits
	} else if effective_hits < 2.0 {
		32.0 + 26.0 * (effective_hits - 1.0)
	} else if effective_hits < 3.0 {
		58.0 + 20.0 * (effective_hits - 2.0)
	} else if effective_hits < 4.0 {
		78.0 + 12.0 * (effective_hits - 3.0)
	} else {
		(90.0 + 5.0 * (effective_hits - 4.0)).min(95.0)
	};
	let depth_pts = (spoken_words.min(60) as f32 / 60.0) * 12.0;
	(signal_pts + depth_pts).clamp(0.0, 100.0)
}

fn verdict_for_score(overall_pct: u8) -> LocalizedText {
	if overall_pct >= 85 {
		LocalizedText {
			zh_tw: "表現強勁（Strong）",
			zh_cn: "表现强劲（Strong）",
			en: "Strong",
		}
	} else if overall_pct >= 65 {
		LocalizedText {
			zh_tw: "表現穩健（Solid）",
			zh_cn: "表现稳健（Solid）",
			en: "Solid",
		}
	} else if overall_pct >= 40 {
		LocalizedText {
			zh_tw: "持續進步中（Developing）",
			zh_cn: "持续进步中（Developing）",
			en: "Developing",
		}
	} else {
		LocalizedText {
			zh_tw: "需要強化結構（Needs Structure）",
			zh_cn: "需要强化结构（Needs Structure）",
			en: "Needs Structure",
		}
	}
}

pub fn evaluate_technical_interview(
	kind: TechnicalInterviewKind,
	user_utterances: &[&str],
	scratchpad_notes: &str,
	avg_pronunciation_pct: Option<f32>,
) -> TechnicalInterviewScorecard {
	let spoken_trimmed: Vec<&str> = user_utterances
		.iter()
		.map(|u| u.trim())
		.filter(|u| !u.is_empty())
		.collect();
	let spoken_turns = spoken_trimmed.len();
	let spoken_lower = spoken_trimmed.join(" ").to_lowercase();
	let spoken_words = spoken_lower.split_whitespace().count();

	let scratchpad_trimmed = scratchpad_notes.trim();
	let scratchpad_used = !scratchpad_trimmed.is_empty();
	let scratchpad_lower = scratchpad_trimmed.to_lowercase();

	let clean_pron = avg_pronunciation_pct
		.filter(|p| p.is_finite())
		.map(|p| p.clamp(0.0, 100.0));

	let specs = match kind {
		TechnicalInterviewKind::LeetCode => &LEETCODE_DIMENSIONS,
		TechnicalInterviewKind::SystemDesign => &SYSTEM_DESIGN_DIMENSIONS,
	};

	let mut dimensions = Vec::with_capacity(specs.len());
	for spec in specs {
		let mut spoken_hits = 0usize;
		let mut scratchpad_only_hits = 0usize;
		let mut spoken_labels = Vec::new();
		let mut scratchpad_labels = Vec::new();

		for group in spec.signals {
			let in_spoken = match_signal_group(&spoken_lower, group);
			let in_scratchpad = scratchpad_used && match_signal_group(&scratchpad_lower, group);
			if in_spoken {
				spoken_hits += 1;
				if spoken_labels.len() < 4 {
					spoken_labels.push(group.label.to_string());
				}
			} else if in_scratchpad {
				scratchpad_only_hits += 1;
				if scratchpad_labels.len() < 4 {
					scratchpad_labels.push(group.label.to_string());
				}
			}
		}

		let mut matched_signals = spoken_labels;
		for label in scratchpad_labels {
			if matched_signals.len() >= 4 {
				break;
			}
			matched_signals.push(label);
		}

		let mut raw_score = score_signal_dimension(spoken_hits, scratchpad_only_hits, spoken_words);
		if spec.include_turn_depth && spoken_words > 0 {
			let turn_bonus =
				(spoken_turns.min(4) as f32) * 2.0 * (spoken_words.min(30) as f32 / 30.0);
			raw_score = (raw_score + turn_bonus).clamp(0.0, 100.0);
		}
		if spec.blend_pronunciation
			&& spoken_words > 0
			&& let Some(pron) = clean_pron
		{
			raw_score = (raw_score * 0.70 + pron * 0.30).clamp(0.0, 100.0);
		}

		let score_pct = raw_score.round().clamp(0.0, 100.0) as u8;
		let missing_tip = if score_pct >= 80 {
			spec.strong_tip
		} else {
			spec.coaching_tip
		};

		dimensions.push(RubricDimension {
			key: spec.key,
			label: spec.label,
			score_pct,
			matched_signals,
			missing_tip,
		});
	}

	let sum: u32 = dimensions.iter().map(|d| d.score_pct as u32).sum();
	let overall_pct = ((sum + 2) / 4).min(100) as u8;

	TechnicalInterviewScorecard {
		kind,
		overall_pct,
		dimensions,
		scratchpad_used,
		verdict: verdict_for_score(overall_pct),
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InterviewDebrief {
	pub hire_signal: String,
	#[serde(default)]
	pub summary_zh: String,
	#[serde(default)]
	pub strengths_zh: Vec<String>,
	#[serde(default)]
	pub gaps_zh: Vec<String>,
	pub model_answer_en: String,
}

pub fn interview_debrief_json_schema() -> serde_json::Value {
	serde_json::json!({
		"type": "object",
		"additionalProperties": false,
		"required": [
			"hire_signal",
			"summary_zh",
			"strengths_zh",
			"gaps_zh",
			"model_answer_en"
		],
		"properties": {
			"hire_signal": {
				"type": "string",
				"enum": ["Strong Hire", "Hire", "Lean Hire", "No Hire"],
				"description": "Calibrated technical interview hiring signal."
			},
			"summary_zh": {
				"type": "string",
				"description": "Concise 1-2 sentence localized debrief summary for the learner."
			},
			"strengths_zh": {
				"type": "array",
				"items": { "type": "string" },
				"description": "Up to 3 concrete localized strengths observed in the candidate's reasoning or communication."
			},
			"gaps_zh": {
				"type": "array",
				"items": { "type": "string" },
				"description": "Up to 3 concrete localized gaps or actionable next steps for the next mock round."
			},
			"model_answer_en": {
				"type": "string",
				"description": "ENGLISH ONLY. Concise 2-4 sentence executive model answer the learner can listen to and shadow. Never Chinese."
			}
		}
	})
}

fn normalize_hire_signal(raw: &str) -> String {
	let normalized = raw.trim().to_lowercase().replace(['_', '-'], " ");
	if normalized.contains("no hire")
		|| normalized == "no"
		|| normalized.contains("reject")
		|| normalized.contains("not hire")
	{
		"No Hire".to_string()
	} else if normalized.contains("strong") {
		"Strong Hire".to_string()
	} else if normalized.contains("lean") || normalized.contains("borderline") {
		"Lean Hire".to_string()
	} else if normalized.contains("hire") || normalized == "yes" {
		"Hire".to_string()
	} else {
		"Lean Hire".to_string()
	}
}

pub fn parse_interview_debrief_output(raw: &str) -> Result<InterviewDebrief, String> {
	let repaired = extract_repaired_json(raw)?;
	let mut payload: InterviewDebrief = serde_json::from_str(&repaired)
		.map_err(|e| format!("failed parsing interview debrief JSON: {e}"))?;

	payload.model_answer_en = payload.model_answer_en.trim().to_string();
	if payload.model_answer_en.is_empty() || contains_cjk(&payload.model_answer_en) {
		return Err("model_answer_en must be non-empty English".into());
	}

	payload.hire_signal = normalize_hire_signal(&payload.hire_signal);
	payload.summary_zh = payload.summary_zh.trim().to_string();
	payload.strengths_zh = payload
		.strengths_zh
		.into_iter()
		.map(|s| s.trim().to_string())
		.filter(|s| !s.is_empty())
		.take(3)
		.collect();
	payload.gaps_zh = payload
		.gaps_zh
		.into_iter()
		.map(|g| g.trim().to_string())
		.filter(|g| !g.is_empty())
		.take(3)
		.collect();

	Ok(payload)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomTargetPhrase {
	pub phrase: String,
	pub example_sentence: String,
	#[serde(default)]
	pub meaning: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GeneratedCustomScenario {
	pub title: String,
	#[serde(default)]
	pub scene_summary: String,
	pub interlocutor_role: String,
	pub starter_question: String,
	#[serde(default)]
	pub target_phrases: Vec<CustomTargetPhrase>,
}

pub const CUSTOM_ROLEPLAY_PRESETS: &[LocalizedText] = &[
	LocalizedText {
		zh_tw: "向海外客戶談專案報價與排程",
		zh_cn: "向海外客户谈项目报价与排期",
		en: "Negotiating project scope & pricing with an overseas client",
	},
	LocalizedText {
		zh_tw: "向國際投資人做 3 分鐘產品簡報",
		zh_cn: "向国际投资人做 3 分钟产品路演",
		en: "Pitching a 3-minute product demo to an international investor",
	},
	LocalizedText {
		zh_tw: "在機場櫃檯交涉行李遺失與改簽",
		zh_cn: "在机场柜台交涉行李遗失与改签",
		en: "Resolving lost luggage & flight rebooking at an airport counter",
	},
	LocalizedText {
		zh_tw: "向工程主管爭取升遷與調薪",
		zh_cn: "向工程主管争取晋升与调薪",
		en: "Discussing promotion & salary adjustment with an engineering manager",
	},
];

pub fn custom_scenario_json_schema(locale: UiLocale) -> serde_json::Value {
	let ui_lang = match locale {
		UiLocale::ZhTw => "Traditional Chinese (繁體中文)",
		UiLocale::ZhCn => "Simplified Chinese (简体中文)",
		UiLocale::En => "English",
	};
	serde_json::json!({
		"type": "object",
		"additionalProperties": false,
		"required": [
			"title",
			"scene_summary",
			"interlocutor_role",
			"starter_question",
			"target_phrases"
		],
		"properties": {
			"title": {
				"type": "string",
				"description": format!("Short 3-8 word scenario title in {ui_lang}.")
			},
			"scene_summary": {
				"type": "string",
				"description": format!("Concise 1-2 sentence scene setup and user mission in {ui_lang}.")
			},
			"interlocutor_role": {
				"type": "string",
				"description": "ENGLISH ONLY. Roleplay persona instructions for the AI conversation partner."
			},
			"starter_question": {
				"type": "string",
				"description": "ENGLISH ONLY. Natural in-character opening line (1-2 sentences) to start the roleplay. Never Chinese."
			},
			"target_phrases": {
				"type": "array",
				"items": {
					"type": "object",
					"additionalProperties": false,
					"required": ["phrase", "example_sentence", "meaning"],
					"properties": {
						"phrase": {
							"type": "string",
							"description": "ENGLISH ONLY. Short useful idiom or workplace phrase. Never Chinese."
						},
						"example_sentence": {
							"type": "string",
							"description": "ENGLISH ONLY. Natural spoken sentence demonstrating the phrase in this scene. Never Chinese."
						},
						"meaning": {
							"type": "string",
							"description": format!("Concise phrase meaning in {ui_lang}.")
						}
					}
				},
				"description": "3 natural English target phrases tailored to this custom scenario."
			}
		}
	})
}

pub fn parse_custom_scenario_output(raw: &str) -> Result<GeneratedCustomScenario, String> {
	let repaired = extract_repaired_json(raw)?;
	let mut payload: GeneratedCustomScenario = serde_json::from_str(&repaired)
		.map_err(|e| format!("failed parsing custom scenario JSON: {e}"))?;

	payload.title = payload.title.trim().to_string();
	payload.scene_summary = payload.scene_summary.trim().to_string();
	payload.interlocutor_role = payload.interlocutor_role.trim().to_string();
	payload.starter_question = payload.starter_question.trim().to_string();

	if payload.title.is_empty() {
		return Err("title must be non-empty".into());
	}
	if payload.interlocutor_role.is_empty() {
		return Err("interlocutor_role must be non-empty".into());
	}
	if payload.starter_question.is_empty() || contains_cjk(&payload.starter_question) {
		return Err("starter_question must be non-empty English".into());
	}

	let mut cleaned_phrases = Vec::with_capacity(payload.target_phrases.len().min(5));
	for item in payload.target_phrases.into_iter().take(5) {
		let phrase = item.phrase.trim().to_string();
		let example_sentence = item.example_sentence.trim().to_string();
		let meaning = item.meaning.trim().to_string();
		if phrase.is_empty() || contains_cjk(&phrase) {
			return Err("target phrase must be non-empty English".into());
		}
		if example_sentence.is_empty() || contains_cjk(&example_sentence) {
			return Err("target example_sentence must be non-empty English".into());
		}
		cleaned_phrases.push(CustomTargetPhrase {
			phrase,
			example_sentence,
			meaning,
		});
	}
	if cleaned_phrases.is_empty() {
		return Err("target_phrases must contain at least one English phrase".into());
	}
	payload.target_phrases = cleaned_phrases;

	Ok(payload)
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
	let collapsed = text.split_whitespace().collect::<Vec<_>>().join(" ");
	if collapsed.chars().count() <= max_chars {
		return collapsed;
	}
	let prefix: String = collapsed.chars().take(max_chars.saturating_sub(1)).collect();
	format!("{}…", prefix.trim_end())
}

pub fn fallback_custom_scenario(user_prompt: &str, locale: UiLocale) -> GeneratedCustomScenario {
	let cleaned_prompt = user_prompt.split_whitespace().collect::<Vec<_>>().join(" ");
	let title = if cleaned_prompt.is_empty() {
		match locale {
			UiLocale::ZhTw => "自由情境演練".to_string(),
			UiLocale::ZhCn => "自由情境演练".to_string(),
			UiLocale::En => "Custom Freeform Roleplay".to_string(),
		}
	} else {
		truncate_chars(&cleaned_prompt, 48)
	};

	let scene_summary = if cleaned_prompt.is_empty() {
		match locale {
			UiLocale::ZhTw => "與英文對話夥伴即時演練真實溝通情境，清楚表達立場並回應追問。".to_string(),
			UiLocale::ZhCn => "与英文对话伙伴实时演练真实沟通情境，清楚表达立场并回应追问。".to_string(),
			UiLocale::En => "Practice a realistic spoken scenario, state your position clearly, and handle live follow-ups.".to_string(),
		}
	} else {
		match locale {
			UiLocale::ZhTw => format!("情境演練：{cleaned_prompt}。用自然口說清楚表達重點並推進對話。"),
			UiLocale::ZhCn => format!("情境演练：{cleaned_prompt}。用自然口语清楚表达重点并推进对话。"),
			UiLocale::En => format!("Roleplay scenario: {cleaned_prompt}. State your points clearly and navigate live follow-ups."),
		}
	};

	let interlocutor_role = if cleaned_prompt.is_empty() {
		"You are an attentive, realistic English-speaking counterpart in a live roleplay. Respond naturally in 2-3 spoken sentences, ask grounded follow-up questions, and keep the conversation moving forward.".to_string()
	} else {
		format!(
			"You are the realistic English-speaking counterpart in this scenario: {cleaned_prompt}. Stay in character, reply in concise natural spoken English (2-3 sentences), react to concrete details the user shares, and ask practical follow-up questions."
		)
	};

	let starter_question = if !cleaned_prompt.is_empty() && !contains_cjk(&cleaned_prompt) {
		format!(
			"Thanks for making time to talk about {}. How would you like to kick things off?",
			truncate_chars(&cleaned_prompt, 64)
		)
	} else {
		"Thanks for making time to talk today. Walk me through what you have in mind, and let's see how we can move this forward.".to_string()
	};

	let target_phrases = vec![
		CustomTargetPhrase {
			phrase: "walk you through".to_string(),
			example_sentence: "Let me quickly walk you through the main points and the timeline we're looking at.".to_string(),
			meaning: match locale {
				UiLocale::ZhTw => "帶你快速了解重點、逐步說明",
				UiLocale::ZhCn => "带你快速了解重点、逐步说明",
				UiLocale::En => "guide someone step by step through details",
			}
			.to_string(),
		},
		CustomTargetPhrase {
			phrase: "on the same page".to_string(),
			example_sentence: "Before we finalize anything, I want to make sure we're on the same page about expectations.".to_string(),
			meaning: match locale {
				UiLocale::ZhTw => "達成共識、確認彼此理解一致",
				UiLocale::ZhCn => "达成共识、确认彼此理解一致",
				UiLocale::En => "in agreement with a shared understanding",
			}
			.to_string(),
		},
		CustomTargetPhrase {
			phrase: "meet halfway".to_string(),
			example_sentence: "I hear your concern on the budget, so let's see if we can meet halfway on the initial scope.".to_string(),
			meaning: match locale {
				UiLocale::ZhTw => "各退一步、尋求雙贏折衷方案",
				UiLocale::ZhCn => "各退一步、寻求双赢折中方案",
				UiLocale::En => "compromise so both sides give a little",
			}
			.to_string(),
		},
	];

	GeneratedCustomScenario {
		title,
		scene_summary,
		interlocutor_role,
		starter_question,
		target_phrases,
	}
}

pub fn build_custom_scenario_tag(title: &str) -> String {
	format!("[custom] {}", title.trim())
}

pub fn parse_custom_scenario_tag(scenario: &str) -> Option<&str> {
	let rest = scenario.trim().strip_prefix("[custom]")?.trim();
	if rest.is_empty() { None } else { Some(rest) }
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn leetcode_scorecard_distinguishes_empty_vs_rich_and_blends_pronunciation() {
		let empty = evaluate_technical_interview(TechnicalInterviewKind::LeetCode, &[], "", None);
		assert_eq!(empty.kind, TechnicalInterviewKind::LeetCode);
		assert_eq!(empty.dimensions.len(), 4);
		assert!(!empty.scratchpad_used);
		assert_eq!(empty.overall_pct, 0);
		assert_eq!(empty.verdict.en, "Needs Structure");

		let utterances = [
			"First let me clarify constraints and edge cases like empty input, null values, duplicates, and negative overflow limits.",
			"A brute force scan is slow, so the optimal approach uses a hash map and linked list cache to evict entries in constant time with a clear trade-off.",
			"For time complexity and space complexity, each operation runs in O(1) amortized time with O(n) linear auxiliary memory.",
			"Let me walk through a small example step by step and dry run each pointer iteration until we return the final value.",
		];
		let rich_high = evaluate_technical_interview(
			TechnicalInterviewKind::LeetCode,
			&utterances,
			"key -> node in hashmap, O(1) get/put",
			Some(94.0),
		);
		let rich_low_pron = evaluate_technical_interview(
			TechnicalInterviewKind::LeetCode,
			&utterances,
			"key -> node in hashmap, O(1) get/put",
			Some(40.0),
		);

		assert!(rich_high.scratchpad_used);
		assert_eq!(rich_high.dimensions.len(), 4);
		assert!(rich_high.overall_pct >= 85);
		assert_eq!(rich_high.verdict.en, "Strong");
		for dim in &rich_high.dimensions {
			assert!(!dim.matched_signals.is_empty());
			assert!(dim.matched_signals.len() <= 4);
		}
		assert!(rich_high.dimensions[3].score_pct > rich_low_pron.dimensions[3].score_pct);
		assert_eq!(rich_high.dimensions[0].score_pct, rich_low_pron.dimensions[0].score_pct);
	}

	#[test]
	fn system_design_scorecard_handles_scratchpad_bonus_and_full_coverage() {
		let empty = evaluate_technical_interview(
			TechnicalInterviewKind::SystemDesign,
			&[],
			"",
			Some(85.0),
		);
		assert_eq!(empty.overall_pct, 0);
		assert!(!empty.scratchpad_used);

		let scratchpad_only = evaluate_technical_interview(
			TechnicalInterviewKind::SystemDesign,
			&[],
			"100k QPS, low latency, Redis cache, Kafka queue, sharding, failover",
			None,
		);
		assert!(scratchpad_only.scratchpad_used);
		assert!(scratchpad_only.overall_pct > empty.overall_pct);

		let utterances = [
			"Let's clarify scope and functional versus non-functional requirements: 50 million DAU, read-heavy traffic at 200k QPS, low latency, and high availability.",
			"For the API and schema, clients hit an API gateway and load balancer over REST, backed by Postgres, a Redis cache, CDN, and a Kafka queue with async workers.",
			"To scale horizontally and avoid bottlenecks, we shard by user ID with consistent hashing, add read replicas, apply rate limiting, and handle hot keys with eventual consistency trade-offs.",
			"For reliability we eliminate any single point of failure using multi-region failover, idempotent retries, circuit breakers, dead letter queues, and monitoring alerts.",
		];
		let strong = evaluate_technical_interview(
			TechnicalInterviewKind::SystemDesign,
			&utterances,
			"API -> LB -> Service -> Redis / Postgres",
			Some(90.0),
		);
		let lower_pron = evaluate_technical_interview(
			TechnicalInterviewKind::SystemDesign,
			&utterances,
			"API -> LB -> Service -> Redis / Postgres",
			Some(45.0),
		);

		assert_eq!(strong.dimensions.len(), 4);
		assert!(strong.overall_pct >= 85);
		assert_eq!(strong.verdict.en, "Strong");
		assert!(strong.dimensions[3].score_pct > lower_pron.dimensions[3].score_pct);
	}

	#[test]
	fn interview_debrief_parser_validates_normalizes_and_rejects_cjk_model_answer() {
		let schema = interview_debrief_json_schema();
		assert_eq!(schema["type"], "object");

		let fenced = r#"<think>internal reasoning</think>
```json
{
  "hire_signal": "strong_hire",
  "summary_zh": "思路完整且能主動分析取捨。",
  "strengths_zh": ["釐清邊界條件", "Big-O 準確", "推演清楚", "多餘第四點應截斷"],
  "gaps_zh": ["可再縮短開場鋪陳", ""],
  "model_answer_en": "I would pair a hash map with a doubly linked list so both get and put stay O(1) time. We evict from the tail whenever capacity is exceeded and promote accessed nodes to the head.",
}
```"#;
		let parsed = parse_interview_debrief_output(fenced).expect("valid debrief JSON");
		assert_eq!(parsed.hire_signal, "Strong Hire");
		assert_eq!(parsed.strengths_zh.len(), 3);
		assert_eq!(parsed.gaps_zh, vec!["可再縮短開場鋪陳"]);
		assert!(!contains_cjk(&parsed.model_answer_en));

		let hire = r#"{"hire_signal":"hire","summary_zh":"達標","strengths_zh":["清楚"],"gaps_zh":[],"model_answer_en":"I would start by validating input bounds and then use a sliding window in O(n) time."}"#;
		assert_eq!(
			parse_interview_debrief_output(hire).expect("hire debrief").hire_signal,
			"Hire"
		);

		let lean = r#"{"hire_signal":"borderline","summary_zh":"ok","strengths_zh":[],"gaps_zh":[],"model_answer_en":"Start with constraints, then iterate from brute force to optimal."}"#;
		assert_eq!(
			parse_interview_debrief_output(lean).expect("lean debrief").hire_signal,
			"Lean Hire"
		);

		let no_hire = r#"{"hire_signal":"strong_no_hire","summary_zh":"missing core","strengths_zh":[],"gaps_zh":[],"model_answer_en":"Clarify edge cases before coding."}"#;
		assert_eq!(
			parse_interview_debrief_output(no_hire).expect("no hire debrief").hire_signal,
			"No Hire"
		);

		let cjk_model = r#"{"hire_signal":"Hire","summary_zh":"不錯","strengths_zh":[],"gaps_zh":[],"model_answer_en":"這不是英文範例回答"}"#;
		assert!(parse_interview_debrief_output(cjk_model).is_err());
	}

	#[test]
	fn custom_scenario_parser_fallback_presets_and_tags_work_end_to_end() {
		assert_eq!(CUSTOM_ROLEPLAY_PRESETS.len(), 4);
		for preset in CUSTOM_ROLEPLAY_PRESETS {
			assert!(!preset.zh_tw.is_empty());
			assert!(!preset.zh_cn.is_empty());
			assert!(!preset.en.is_empty());
		}

		let schema = custom_scenario_json_schema(UiLocale::ZhTw);
		assert_eq!(schema["type"], "object");

		let valid = r#"```json
{
  "title": "海外客戶專案報價談判",
  "scene_summary": "與倫敦客戶討論第一階段交付範圍與報價彈性。",
  "interlocutor_role": "You are Claire, a pragmatic product director in London reviewing a contractor proposal.",
  "starter_question": "Thanks for sending over the proposal. Before we talk numbers, how did you scope phase one?",
  "target_phrases": [
    {
      "phrase": "break down the scope",
      "example_sentence": "Let me break down the scope into two clear milestones so you only pay for validated work.",
      "meaning": "將專案範圍拆解說明"
    }
  ]
}
```"#;
		let parsed = parse_custom_scenario_output(valid).expect("valid custom scenario");
		assert_eq!(parsed.title, "海外客戶專案報價談判");
		assert_eq!(parsed.target_phrases.len(), 1);
		assert!(!contains_cjk(&parsed.starter_question));

		let bad_starter = r#"{"title":"Test","scene_summary":"s","interlocutor_role":"role","starter_question":"你好，我們開始吧","target_phrases":[{"phrase":"touch base","example_sentence":"Let's touch base tomorrow.","meaning":"聯繫"}]}"#;
		assert!(parse_custom_scenario_output(bad_starter).is_err());

		let bad_phrase = r#"{"title":"Test","scene_summary":"s","interlocutor_role":"role","starter_question":"Ready to begin?","target_phrases":[{"phrase":"雙贏方案","example_sentence":"Let's find a win-win.","meaning":"雙贏"}]}"#;
		assert!(parse_custom_scenario_output(bad_phrase).is_err());

		let bad_example = r#"{"title":"Test","scene_summary":"s","interlocutor_role":"role","starter_question":"Ready to begin?","target_phrases":[{"phrase":"meet halfway","example_sentence":"我們各退一步吧。","meaning":"折衷"}]}"#;
		assert!(parse_custom_scenario_output(bad_example).is_err());

		for locale in UiLocale::ALL {
			let fb_zh = fallback_custom_scenario("向海外客戶談專案報價與排程", locale);
			assert!(!fb_zh.title.is_empty());
			assert!(!fb_zh.starter_question.is_empty());
			assert!(!contains_cjk(&fb_zh.starter_question));
			assert_eq!(fb_zh.target_phrases.len(), 3);
			for p in &fb_zh.target_phrases {
				assert!(!contains_cjk(&p.phrase));
				assert!(!contains_cjk(&p.example_sentence));
			}

			let fb_en = fallback_custom_scenario("Negotiating project scope with a client", locale);
			assert!(fb_en.starter_question.contains("Negotiating project scope"));
			assert!(!contains_cjk(&fb_en.starter_question));
		}

		let tag = build_custom_scenario_tag("  Airport Rebooking  ");
		assert_eq!(tag, "[custom] Airport Rebooking");
		assert_eq!(parse_custom_scenario_tag(&tag), Some("Airport Rebooking"));
		assert_eq!(parse_custom_scenario_tag("[custom]   "), None);
		assert_eq!(parse_custom_scenario_tag("Small Talk"), None);
	}
}
