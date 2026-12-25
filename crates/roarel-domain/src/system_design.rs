use crate::config::UiLocale;
use crate::learning::{LocalizedText, WorkedExample};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SystemDesignLevel {
	Mid,
	#[default]
	Senior,
	Staff,
}

impl SystemDesignLevel {
	pub const ALL: [Self; 3] = [Self::Mid, Self::Senior, Self::Staff];

	pub fn slug(self) -> &'static str {
		match self {
			Self::Mid => "mid",
			Self::Senior => "senior",
			Self::Staff => "staff",
		}
	}

	pub fn from_slug(s: &str) -> Self {
		match s.trim().to_ascii_lowercase().as_str() {
			"mid" | "l4" | "mid_level" | "mid-level" => Self::Mid,
			"staff" | "l6" | "principal" | "architect" => Self::Staff,
			_ => Self::Senior,
		}
	}

	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::Mid, UiLocale::ZhTw) => "中階 (L4)",
			(Self::Mid, UiLocale::ZhCn) => "中级 (L4)",
			(Self::Mid, UiLocale::En) => "Mid (L4)",
			(Self::Senior, UiLocale::ZhTw) => "資深 (L5)",
			(Self::Senior, UiLocale::ZhCn) => "资深 (L5)",
			(Self::Senior, UiLocale::En) => "Senior (L5)",
			(Self::Staff, UiLocale::ZhTw) => "架構師 (L6)",
			(Self::Staff, UiLocale::ZhCn) => "架构师 (L6)",
			(Self::Staff, UiLocale::En) => "Staff (L6)",
		}
	}

	pub fn description(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::Mid, UiLocale::ZhTw) => {
				"聚焦核心需求、API 與資料模型、基礎快取與單區擴展設計"
			}
			(Self::Mid, UiLocale::ZhCn) => {
				"聚焦核心需求、API 与数据模型、基础缓存与单区扩展设计"
			}
			(Self::Mid, UiLocale::En) => {
				"Focuses on core requirements, clean APIs, data modeling, and foundational scaling"
			}
			(Self::Senior, UiLocale::ZhTw) => {
				"涵蓋高併發瓶頸、分片與快取權衡、一致性與常見故障容錯"
			}
			(Self::Senior, UiLocale::ZhCn) => {
				"涵盖高并发瓶颈、分片与缓存权衡、一致性与常见故障容错"
			}
			(Self::Senior, UiLocale::En) => {
				"Probes production bottlenecks, sharding, consistency trade-offs, and failure recovery"
			}
			(Self::Staff, UiLocale::ZhTw) => {
				"深入多區架構、尾延遲與背壓、成本與維運權衡，嚴格追問模糊假設"
			}
			(Self::Staff, UiLocale::ZhCn) => {
				"深入多区架构、尾延迟与背压、成本与运维权衡，严格追问模糊假设"
			}
			(Self::Staff, UiLocale::En) => {
				"Challenges ambiguity across multi-region resilience, tail latency, backpressure, and operational trade-offs"
			}
		}
	}

	pub fn prompt_directive(self) -> &'static str {
		match self {
			Self::Mid => {
				"Calibrate for a Mid-level L4 software engineer. Stay collaborative and structured. Guide the candidate through clear functional requirements, API contracts, database schema, basic caching, and one main bottleneck without drowning them in multi-region edge cases."
			}
			Self::Senior => {
				"Calibrate for a Senior L5 engineer. Expect the candidate to drive the architecture end to end, perform sensible back-of-the-envelope estimates, justify storage and partitioning choices, articulate consistency versus availability trade-offs, and handle real failure scenarios."
			}
			Self::Staff => {
				"Calibrate for a Staff L6 systems architect. Stay respectful but sharp: push back on hand-waving immediately, probe hidden coupling, tail-latency amplification, hot-key failure modes, multi-region failover, backpressure, migration safety, and operational complexity."
			}
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SystemDesignDomain {
	WebScale,
	RealTime,
	StorageCache,
	DataInfra,
	PaymentsCore,
}

impl SystemDesignDomain {
	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::WebScale, UiLocale::ZhTw) => "高併發網路",
			(Self::WebScale, UiLocale::ZhCn) => "高并发网络",
			(Self::WebScale, UiLocale::En) => "Web Scale",
			(Self::RealTime, UiLocale::ZhTw) => "即時通訊與協作",
			(Self::RealTime, UiLocale::ZhCn) => "实时通信与协作",
			(Self::RealTime, UiLocale::En) => "Real-Time Systems",
			(Self::StorageCache, UiLocale::ZhTw) => "儲存與快取",
			(Self::StorageCache, UiLocale::ZhCn) => "存储与缓存",
			(Self::StorageCache, UiLocale::En) => "Storage & Cache",
			(Self::DataInfra, UiLocale::ZhTw) => "資料與基礎設施",
			(Self::DataInfra, UiLocale::ZhCn) => "数据与基础设施",
			(Self::DataInfra, UiLocale::En) => "Data & Infra",
			(Self::PaymentsCore, UiLocale::ZhTw) => "金流與核心帳務",
			(Self::PaymentsCore, UiLocale::ZhCn) => "支付与核心账务",
			(Self::PaymentsCore, UiLocale::En) => "Payments & Core",
		}
	}

	fn examples(self) -> &'static [WorkedExample] {
		match self {
			Self::WebScale => WEB_SCALE_EXAMPLES,
			Self::RealTime => REAL_TIME_EXAMPLES,
			Self::StorageCache => STORAGE_CACHE_EXAMPLES,
			Self::DataInfra => DATA_INFRA_EXAMPLES,
			Self::PaymentsCore => PAYMENTS_CORE_EXAMPLES,
		}
	}
}

pub const SYSTEM_DESIGN_INTERVIEW_STAGES: &[LocalizedText] = &[
	LocalizedText {
		zh_tw: "1. 需求與規模估算",
		zh_cn: "1. 需求与规模估算",
		en: "1. Requirements & Scale",
	},
	LocalizedText {
		zh_tw: "2. 介面與高階架構",
		zh_cn: "2. 接口与高层架构",
		en: "2. API & High-Level Design",
	},
	LocalizedText {
		zh_tw: "3. 瓶頸擴展與權衡",
		zh_cn: "3. 瓶颈扩展与权衡",
		en: "3. Scaling & Trade-offs",
	},
	LocalizedText {
		zh_tw: "4. 容錯監控與深挖",
		zh_cn: "4. 容错监控与深挖",
		en: "4. Failures & Deep Dive",
	},
];

const WEB_SCALE_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "read-heavy workload",
		example_sentence: "Because this is a read-heavy workload, we should place a CDN and Redis cache in front of the database.",
		meaning: LocalizedText {
			zh_tw: "讀多寫少的負載特性",
			zh_cn: "读多写少的负载特征",
			en: "traffic dominated by read requests rather than writes",
		},
	},
	WorkedExample {
		phrase: "fan-out on write",
		example_sentence: "For typical accounts we can use fan-out on write, while falling back to fan-out on read for celebrities.",
		meaning: LocalizedText {
			zh_tw: "寫入時預先推播展開（推模式）",
			zh_cn: "写入时预先扩散推送（推模式）",
			en: "precompute and push updates to followers as soon as a post is created",
		},
	},
	WorkedExample {
		phrase: "avoid a single point of failure",
		example_sentence: "We run stateless API servers behind redundant load balancers to avoid a single point of failure.",
		meaning: LocalizedText {
			zh_tw: "避免單點故障影響整體服務",
			zh_cn: "避免单点故障导致服务中断",
			en: "eliminate any component whose failure brings down the entire system",
		},
	},
];

const REAL_TIME_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "partition by user ID",
		example_sentence: "We can partition by user ID or conversation ID so related messages stay colocated on the same shard.",
		meaning: LocalizedText {
			zh_tw: "依使用者編號進行分片",
			zh_cn: "按用户标识进行分片",
			en: "route records to shards using the user identifier as the shard key",
		},
	},
	WorkedExample {
		phrase: "persistent WebSocket connection",
		example_sentence: "Each active mobile client maintains a persistent WebSocket connection to a stateful gateway for sub-second delivery.",
		meaning: LocalizedText {
			zh_tw: "持久的雙向 WebSocket 長連線",
			zh_cn: "持久的双向 WebSocket 长连接",
			en: "a long-lived bidirectional socket for low-latency server push",
		},
	},
	WorkedExample {
		phrase: "converge to the same state",
		example_sentence: "Even when edits arrive out of order, operational transformation or CRDTs let every client converge to the same state.",
		meaning: LocalizedText {
			zh_tw: "最終收斂到一致狀態",
			zh_cn: "最终收敛到一致状态",
			en: "reach identical final document state across concurrent replicas",
		},
	},
];

const STORAGE_CACHE_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "hot-key mitigation",
		example_sentence: "For hot-key mitigation, we can add a small local cache in front of Redis or replicate popular keys across shards.",
		meaning: LocalizedText {
			zh_tw: "熱點鍵緩解策略",
			zh_cn: "热点键缓解策略",
			en: "techniques to prevent a few heavily accessed keys from overloading one shard",
		},
	},
	WorkedExample {
		phrase: "trade consistency for availability",
		example_sentence: "During a network partition, the cache tier can trade consistency for availability and serve slightly stale reads.",
		meaning: LocalizedText {
			zh_tw: "以部分一致性換取高可用性",
			zh_cn: "以部分一致性换取高可用性",
			en: "keep serving requests during partitions even if replicas lag briefly",
		},
	},
	WorkedExample {
		phrase: "consistent hashing ring",
		example_sentence: "Placing nodes with virtual shards on a consistent hashing ring minimizes key movement when capacity changes.",
		meaning: LocalizedText {
			zh_tw: "一致性雜湊環",
			zh_cn: "一致性哈希环",
			en: "a hashing layout that limits key remapping when nodes join or leave",
		},
	},
];

const DATA_INFRA_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "backpressure and graceful degradation",
		example_sentence: "When downstream providers slow down, the queue applies backpressure and graceful degradation so critical traffic stays healthy.",
		meaning: LocalizedText {
			zh_tw: "背壓控制與優雅降級",
			zh_cn: "背压控制与优雅降级",
			en: "slow incoming work and shed non-critical load instead of crashing under overload",
		},
	},
	WorkedExample {
		phrase: "decouple producers from consumers",
		example_sentence: "Putting a durable message broker in the middle lets us decouple producers from consumers and absorb traffic bursts.",
		meaning: LocalizedText {
			zh_tw: "解耦生產者與消費者以削峰填谷",
			zh_cn: "解耦生产者与消费者以削峰填谷",
			en: "separate upstream writers from downstream workers using an async queue",
		},
	},
	WorkedExample {
		phrase: "dead-letter queue",
		example_sentence: "After bounded exponential retries fail, we move poison messages into a dead-letter queue for inspection and replay.",
		meaning: LocalizedText {
			zh_tw: "死信佇列（隔離異常訊息）",
			zh_cn: "死信队列（隔离异常消息）",
			en: "a quarantine queue holding messages that repeatedly fail processing",
		},
	},
];

const PAYMENTS_CORE_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "idempotency key",
		example_sentence: "Every checkout call carries a client-generated idempotency key so network retries never double-charge the customer.",
		meaning: LocalizedText {
			zh_tw: "冪等鍵（防止重試重複扣款）",
			zh_cn: "幂等键（防止重试重复扣款）",
			en: "a unique request token ensuring retried writes apply at most once",
		},
	},
	WorkedExample {
		phrase: "double-entry ledger",
		example_sentence: "We record every transfer in an append-only double-entry ledger so debits and credits always reconcile.",
		meaning: LocalizedText {
			zh_tw: "複式記帳總帳（借貸平衡可稽核）",
			zh_cn: "复式记账总账（借贷平衡可审计）",
			en: "an immutable accounting log where every credit matches an equal debit",
		},
	},
	WorkedExample {
		phrase: "strong consistency",
		example_sentence: "Unlike a social feed, account balance deductions require strong consistency and atomic database transactions.",
		meaning: LocalizedText {
			zh_tw: "強一致性保證",
			zh_cn: "强一致性保证",
			en: "guaranteeing every read sees the latest committed write immediately",
		},
	},
];

const CUSTOM_GENERAL_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "back-of-the-envelope estimate",
		example_sentence: "Let me do a quick back-of-the-envelope estimate for queries per second and five-year storage growth.",
		meaning: LocalizedText {
			zh_tw: "快速估算系統流量與儲存規模",
			zh_cn: "快速估算系统流量与存储规模",
			en: "a rough order-of-magnitude calculation for traffic, bandwidth, and storage",
		},
	},
	WorkedExample {
		phrase: "avoid a single point of failure",
		example_sentence: "Let's walk through each critical component and add replication to avoid a single point of failure.",
		meaning: LocalizedText {
			zh_tw: "避免單點故障影響整體服務",
			zh_cn: "避免单点故障导致服务中断",
			en: "ensure no individual server or dependency can take down the service",
		},
	},
	WorkedExample {
		phrase: "trade consistency for availability",
		example_sentence: "For this read path we can trade consistency for availability, while keeping writes strongly consistent.",
		meaning: LocalizedText {
			zh_tw: "在一致性與可用性間做架構權衡",
			zh_cn: "在一致性与可用性间做架构权衡",
			en: "accept brief staleness in exchange for uninterrupted read serving",
		},
	},
];

#[derive(Debug, Clone, Copy)]
pub struct SystemDesignSpec {
	pub id: &'static str,
	pub title: &'static str,
	pub recommended_level: SystemDesignLevel,
	pub domain: SystemDesignDomain,
	pub spoken_statement: &'static str,
	pub starter_question: &'static str,
	pub interviewer_probes: &'static str,
	pub examples: &'static [WorkedExample],
}

pub const CURATED_SYSTEM_DESIGN_PROBLEMS: &[SystemDesignSpec] = &[
	SystemDesignSpec {
		id: "url_shortener",
		title: "URL Shortener (TinyURL)",
		recommended_level: SystemDesignLevel::Mid,
		domain: SystemDesignDomain::WebScale,
		spoken_statement: "Design a URL shortening service like TinyURL that turns long web links into compact aliases and redirects visitors at very low latency under heavy read traffic.",
		starter_question: "Let's design a URL shortener like TinyURL. Before choosing a database or encoding strategy, what clarifying questions would you ask about traffic scale, custom aliases, and link expiration?",
		interviewer_probes: "Scale: read-heavy ratio around one hundred to one, billions of stored links, seven-character base sixty two keys. API and HTTP semantics: POST shorten and GET redirect comparing 301 permanent caching against 302 analytics visibility. ID generation: distributed counter with range leases, Snowflake IDs, or hash plus collision check. Scaling: Redis cache with LRU eviction, CDN edge caching, sharding by short key. Deep dive: hot-link mitigation, abuse rate limiting, and expired link cleanup.",
		examples: WEB_SCALE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "rate_limiter",
		title: "Distributed Rate Limiter",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::WebScale,
		spoken_statement: "Design a distributed rate limiter that protects public APIs from traffic spikes and abusive clients while adding minimal latency across a fleet of gateway nodes.",
		starter_question: "Let's design a distributed rate limiter sitting in front of a high-traffic API gateway. What clarifying questions would you ask about rate limit dimensions, accuracy tolerances, and failure policy?",
		interviewer_probes: "Placement: API gateway or edge middleware. Algorithms: token bucket, leaky bucket, fixed window, sliding window log, and sliding window counter trade-offs in burst handling and memory. Distributed state: centralized Redis with atomic Lua scripts, concurrency race conditions, and clock skew. Scaling: sharding by client key, local quota batching for extreme QPS, regional versus global counters. Failures: fail-open versus fail-closed behavior, 429 responses with Retry-After headers, and live rule config propagation.",
		examples: WEB_SCALE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "chat_system",
		title: "Real-Time Chat System (WhatsApp)",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::RealTime,
		spoken_statement: "Design a real-time chat system like WhatsApp supporting one-on-one messaging, group conversations, online presence, and reliable delivery across flaky mobile networks.",
		starter_question: "Let's design a real-time chat platform like WhatsApp for direct and group messaging. What clarifying questions would you ask about group size limits, message ordering, and offline delivery?",
		interviewer_probes: "Connections: stateful WebSocket gateways paired with a session registry mapping user IDs to gateway nodes. Storage and flow: partitioned wide-column store keyed by channel ID and time-ordered message ID, async group fan-out, and mobile push notifications for offline recipients. Guarantees: at-least-once delivery with client deduplication, per-channel ordering, read receipts, and debounced presence heartbeats. Deep dive: large group fan-out, media upload via presigned object storage URLs, and multi-device sync.",
		examples: REAL_TIME_EXAMPLES,
	},
	SystemDesignSpec {
		id: "news_feed",
		title: "Social News Feed (X / Instagram)",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::WebScale,
		spoken_statement: "Design a social news feed like X or Instagram where users publish posts and scroll through a fast, personalized timeline of updates from accounts they follow.",
		starter_question: "Let's design a social media news feed like X or Instagram. Before picking caches or databases, what clarifying questions would you ask about ranking versus chronological order, follower distributions, and latency targets?",
		interviewer_probes: "Fan-out trade-offs: fan-out on write pushing post IDs into precomputed Redis home timelines versus fan-out on read for high-follower celebrity accounts in a hybrid model. Storage and read path: post store, social graph service, media on object storage plus CDN, and post hydration. Ranking: candidate retrieval, feature lookup, and scoring within a tight latency budget. Deep dive: hot-key celebrity writes, evicting inactive user timelines, and cursor-based pagination.",
		examples: WEB_SCALE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "notification_service",
		title: "Multi-Channel Notification Service",
		recommended_level: SystemDesignLevel::Mid,
		domain: SystemDesignDomain::DataInfra,
		spoken_statement: "Design a multi-channel notification service that delivers mobile push, SMS, and email alerts reliably at scale while respecting user preferences and third-party provider quotas.",
		starter_question: "Let's design a multi-channel notification platform covering push, SMS, and email. What clarifying questions would you ask about priority levels, user opt-outs, and peak traffic bursts?",
		interviewer_probes: "Architecture: ingestion API, preference and template services, priority-separated message queues, and channel-specific worker pools calling external push, SMS, and email providers. Reliability: idempotent notification IDs to avoid duplicates, bounded exponential backoff retries, dead-letter queues, and provider circuit breakers. Controls: per-user frequency capping, quiet hours, and lane isolation separating critical security codes from marketing campaigns. Observability: delivery webhooks, bounce tracking, and queue lag alerts.",
		examples: DATA_INFRA_EXAMPLES,
	},
	SystemDesignSpec {
		id: "distributed_cache",
		title: "Distributed Key-Value Cache",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::StorageCache,
		spoken_statement: "Design a distributed in-memory key-value cache like Redis Cluster or Memcached that delivers sub-millisecond reads and scales horizontally across hundreds of nodes.",
		starter_question: "Let's design a distributed key-value cache serving sub-millisecond lookups for backend services. What clarifying questions would you ask about object sizes, eviction rules, and consistency expectations?",
		interviewer_probes: "Partitioning: consistent hashing ring with virtual nodes to balance load and minimize key reshuffling when nodes join or fail. Node internals: hash map plus doubly linked list for LRU or LFU eviction, lazy plus active TTL expiration, and memory fragmentation control. Availability: primary-replica replication, cluster membership metadata, and cache-aside versus write-through semantics. Deep dive: hot-key mitigation with local L1 cache or key replication, cache stampede prevention via single-flight locking, and cold-start thundering herd protection.",
		examples: STORAGE_CACHE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "search_autocomplete",
		title: "Search Typeahead & Autocomplete",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::StorageCache,
		spoken_statement: "Design a search autocomplete service that returns the top ranked query suggestions within a few dozen milliseconds on every keystroke for global search traffic.",
		starter_question: "Let's design a search typeahead and autocomplete system responding on every keystroke. What clarifying questions would you ask about query volume, freshness of trending searches, and language support?",
		interviewer_probes: "Data structure: prefix trie caching top K suggestions at each node for constant-time prefix reads instead of full subtree traversal. Write pipeline: asynchronous query log aggregation into periodic trie rebuilds swapped atomically so reads never block. Scaling: prefix-range sharding with a lightweight routing table, edge and browser caching, and client keystroke debouncing. Deep dive: filtering abusive or spam queries, handling sudden breaking-news spikes, and multi-language normalization.",
		examples: STORAGE_CACHE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "video_streaming",
		title: "Video Streaming Platform (YouTube)",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::WebScale,
		spoken_statement: "Design a global video streaming platform like YouTube where creators upload large video files and millions of viewers play them smoothly across varying network conditions.",
		starter_question: "Let's design a video streaming platform like YouTube covering both creator uploads and global playback. What clarifying questions would you ask about file size limits, startup latency targets, and live versus on-demand video?",
		interviewer_probes: "Upload and processing: resumable chunked uploads to object storage via presigned URLs, metadata database, and an asynchronous DAG transcoding pipeline splitting videos into chunks to encode multiple bitrates in parallel. Playback: adaptive bitrate streaming with HLS or DASH, aggressive CDN edge caching for popular segments, and origin shielding. Deep dive: copyright or safety checks, worker retry resilience, cold-video storage tiering, and high-throughput view count aggregation.",
		examples: WEB_SCALE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "ride_hailing",
		title: "Ride-Hailing Matcher (Uber)",
		recommended_level: SystemDesignLevel::Staff,
		domain: SystemDesignDomain::RealTime,
		spoken_statement: "Design the real-time geospatial tracking and dispatch matching backend for a ride-hailing platform like Uber that tracks millions of moving drivers and pairs riders within seconds.",
		starter_question: "Let's design the geospatial tracking and matching engine for a ride-hailing service like Uber. What clarifying questions would you ask about driver location update intervals, matching radius, and regional isolation?",
		interviewer_probes: "Location ingestion: frequent driver heartbeats written to an in-memory geospatial index partitioned by H3 hexagons, S2 cells, or geohash shards rather than overloading a disk database. Dispatch: k-nearest lookup across adjacent cells, ETA estimation, and atomic short-lease driver locking to prevent double dispatch. Trip lifecycle: durable state machine for billing and crash recovery. Deep dive: cell boundary queries, dynamic surge pricing per cell, regional failover, and flaky mobile reconnects.",
		examples: REAL_TIME_EXAMPLES,
	},
	SystemDesignSpec {
		id: "payment_ledger",
		title: "Fault-Tolerant Payment & Ledger",
		recommended_level: SystemDesignLevel::Staff,
		domain: SystemDesignDomain::PaymentsCore,
		spoken_statement: "Design a fault-tolerant payment processing and ledger system that executes customer charges and transfers safely with zero double billing and strict financial auditability.",
		starter_question: "Let's design a fault-tolerant payment and ledger system handling real money movement. What clarifying questions would you ask about external payment processors, settlement timing, and consistency guarantees?",
		interviewer_probes: "Safety primitives: client-generated idempotency keys committed in the same ACID transaction as payment state transitions across initiated, authorized, captured, settled, and failed states. Accounting: append-only double-entry ledger ensuring balanced debits and credits, serializable or row-locked balance checks. External calls: transactional outbox for payment processor requests, webhook verification, and daily settlement reconciliation. Deep dive: network timeout ambiguity after processor success, multi-currency rounding, and hot merchant account contention.",
		examples: PAYMENTS_CORE_EXAMPLES,
	},
	SystemDesignSpec {
		id: "web_crawler",
		title: "Distributed Web Crawler",
		recommended_level: SystemDesignLevel::Senior,
		domain: SystemDesignDomain::DataInfra,
		spoken_statement: "Design a distributed web crawler that continuously discovers, fetches, and indexes billions of web pages while staying polite to target hosts and avoiding infinite crawler traps.",
		starter_question: "Let's design a distributed web crawler indexing billions of pages for a search engine. What clarifying questions would you ask about crawl freshness, politeness constraints, and supported content types?",
		interviewer_probes: "URL frontier: two-stage queue design separating priority queues for freshness and importance from per-host back queues enforcing politeness delays and robots.txt rules. Fetching: local DNS caching, asynchronous fetcher fleet with strict timeouts, and HTML link extraction. Deduplication: Bloom filters or key-value stores for seen URLs and SimHash fingerprints for near-duplicate content. Deep dive: infinite spider traps like dynamic calendars, headless browser rendering budgets, and durable frontier checkpointing.",
		examples: DATA_INFRA_EXAMPLES,
	},
	SystemDesignSpec {
		id: "collaborative_editor",
		title: "Collaborative Doc Editor (Google Docs)",
		recommended_level: SystemDesignLevel::Staff,
		domain: SystemDesignDomain::RealTime,
		spoken_statement: "Design a real-time collaborative document editor like Google Docs where dozens of concurrent authors edit the same document simultaneously and converge to an identical state.",
		starter_question: "Let's design a real-time collaborative document editor like Google Docs. What clarifying questions would you ask about concurrent editors per document, offline editing requirements, and revision history?",
		interviewer_probes: "Concurrency model: Operational Transformation with central sequencing versus CRDTs, comparing coordination latency, tombstone memory overhead, and offline merge ergonomics. Architecture: sticky WebSocket routing mapping each active document to a collaboration shard, in-memory operation log persisted via periodic snapshots plus append-only op logs. Collaboration UX: ephemeral cursor and selection broadcasts, optimistic local edits. Deep dive: shard failover and log replay, large document memory ceilings, and multi-user undo semantics.",
		examples: REAL_TIME_EXAMPLES,
	},
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSystemDesignProblem {
	pub id: Option<&'static str>,
	pub title: String,
	pub recommended_level: Option<SystemDesignLevel>,
	pub domain: Option<SystemDesignDomain>,
	pub spoken_statement: String,
	pub starter_question: String,
	pub interviewer_probes: String,
	pub is_curated: bool,
	pub curated_index: Option<usize>,
}

impl ResolvedSystemDesignProblem {
	pub fn display_label(&self) -> String {
		self.title.clone()
	}

	pub fn examples(&self) -> &'static [WorkedExample] {
		if let Some(spec) = self
			.curated_index
			.and_then(|idx| CURATED_SYSTEM_DESIGN_PROBLEMS.get(idx))
		{
			return spec.examples;
		}
		if let Some(domain) = self.domain {
			return domain.examples();
		}
		CUSTOM_GENERAL_EXAMPLES
	}
}

pub fn default_system_design_problem() -> ResolvedSystemDesignProblem {
	let (index, spec) =
		find_curated_system_design("rate_limiter").expect("curated problem rate_limiter must exist");
	system_design_from_spec(spec, index)
}

pub fn find_curated_system_design(id: &str) -> Option<(usize, &'static SystemDesignSpec)> {
	let trimmed = id.trim();
	if trimmed.is_empty() {
		return None;
	}
	if let Some(found) = CURATED_SYSTEM_DESIGN_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.id.eq_ignore_ascii_case(trimmed))
	{
		return Some(found);
	}
	let normalized = trimmed.to_ascii_lowercase().replace('-', "_");
	CURATED_SYSTEM_DESIGN_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.id == normalized)
}

pub fn system_design_from_spec(
	spec: &'static SystemDesignSpec,
	index: usize,
) -> ResolvedSystemDesignProblem {
	ResolvedSystemDesignProblem {
		id: Some(spec.id),
		title: spec.title.to_string(),
		recommended_level: Some(spec.recommended_level),
		domain: Some(spec.domain),
		spoken_statement: spec.spoken_statement.to_string(),
		starter_question: spec.starter_question.to_string(),
		interviewer_probes: spec.interviewer_probes.to_string(),
		is_curated: true,
		curated_index: Some(index),
	}
}

fn strip_leading_separators(input: &str) -> &str {
	input.trim_start_matches(|c: char| {
		c.is_whitespace() || matches!(c, '#' | '.' | ':' | '-' | '–' | '—' | ')')
	})
}

fn strip_word_prefix<'a>(input: &'a str, word: &str) -> Option<&'a str> {
	let head = input.get(..word.len())?;
	if !head.eq_ignore_ascii_case(word) {
		return None;
	}
	let tail = input.get(word.len()..)?;
	match tail.chars().next() {
		None => Some(tail),
		Some(c) if !c.is_ascii_alphabetic() => Some(tail),
		Some(_) => None,
	}
}

fn strip_system_design_prefixes(raw: &str) -> &str {
	let mut current = raw.trim();
	loop {
		let next = if let Some(rest) = strip_word_prefix(current, "system design") {
			strip_leading_separators(rest)
		} else if let Some(rest) = strip_word_prefix(current, "sysdesign") {
			strip_leading_separators(rest)
		} else if let Some(rest) = strip_word_prefix(current, "sys design") {
			strip_leading_separators(rest)
		} else {
			strip_leading_separators(current)
		};
		if next.len() == current.len() {
			return next;
		}
		current = next;
	}
}

fn strip_design_verb_prefixes(raw: &str) -> &str {
	let mut current = raw.trim();
	loop {
		let next = if let Some(rest) = strip_word_prefix(current, "design a") {
			strip_leading_separators(rest)
		} else if let Some(rest) = strip_word_prefix(current, "design an") {
			strip_leading_separators(rest)
		} else if let Some(rest) = strip_word_prefix(current, "design the") {
			strip_leading_separators(rest)
		} else if let Some(rest) = strip_word_prefix(current, "design") {
			strip_leading_separators(rest)
		} else {
			current
		};
		if next.len() == current.len() {
			return next;
		}
		current = next;
	}
}

fn find_curated_by_query(query: &str) -> Option<(usize, &'static SystemDesignSpec)> {
	let query_lower = query.trim().to_ascii_lowercase();
	if query_lower.is_empty() {
		return None;
	}
	if let Some(found) = find_curated_system_design(&query_lower) {
		return Some(found);
	}
	if let Some(found) = CURATED_SYSTEM_DESIGN_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.title.eq_ignore_ascii_case(&query_lower))
	{
		return Some(found);
	}
	if let Some(found) = CURATED_SYSTEM_DESIGN_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.title.to_ascii_lowercase().starts_with(&query_lower))
	{
		return Some(found);
	}
	if query_lower.len() >= 3 {
		return CURATED_SYSTEM_DESIGN_PROBLEMS
			.iter()
			.enumerate()
			.find(|(_, spec)| spec.title.to_ascii_lowercase().contains(&query_lower));
	}
	None
}

fn build_custom_system_design(title_text: &str) -> ResolvedSystemDesignProblem {
	let clean_title = title_text.trim();
	ResolvedSystemDesignProblem {
		id: None,
		title: clean_title.to_string(),
		recommended_level: None,
		domain: None,
		spoken_statement: format!(
			"Today's system design prompt is {clean_title}. Clarify the functional and non-functional requirements, traffic scale, and latency targets before proposing your high-level architecture."
		),
		starter_question: format!(
			"Let's work through this system design prompt, {clean_title}. Before outlining components, what clarifying questions would you ask about core features, expected traffic, and consistency goals?"
		),
		interviewer_probes: format!(
			"Custom system design prompt: {clean_title}. Confirm the candidate scopes functional requirements, back-of-the-envelope scale, and latency or consistency SLAs; defines clean APIs and a clear high-level data flow; identifies storage, caching, or partitioning bottlenecks with concrete trade-offs; and walks through failure modes, observability, and one focused deep dive."
		),
		is_curated: false,
		curated_index: None,
	}
}

pub fn resolve_system_design_input(raw: &str) -> ResolvedSystemDesignProblem {
	let cleaned = strip_system_design_prefixes(raw).trim();
	if cleaned.is_empty() {
		return default_system_design_problem();
	}
	if let Some((idx, spec)) = find_curated_by_query(cleaned) {
		return system_design_from_spec(spec, idx);
	}
	let stripped_verb = strip_design_verb_prefixes(cleaned).trim();
	if stripped_verb.is_empty() {
		return default_system_design_problem();
	}
	if let Some((idx, spec)) = find_curated_by_query(stripped_verb) {
		return system_design_from_spec(spec, idx);
	}
	build_custom_system_design(cleaned)
}

fn mix_seed(mut x: u64) -> u64 {
	x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
	x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
	x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
	x ^ (x >> 31)
}

pub fn pick_random_system_design(
	current_id: Option<&str>,
	seed: u64,
) -> (usize, &'static SystemDesignSpec) {
	let mut candidates: Vec<(usize, &'static SystemDesignSpec)> = CURATED_SYSTEM_DESIGN_PROBLEMS
		.iter()
		.enumerate()
		.collect();
	if let Some(curr) = current_id
		.map(str::trim)
		.filter(|id| !id.is_empty() && candidates.len() > 1)
	{
		let filtered: Vec<(usize, &'static SystemDesignSpec)> = candidates
			.iter()
			.copied()
			.filter(|(_, spec)| !spec.id.eq_ignore_ascii_case(curr))
			.collect();
		if !filtered.is_empty() {
			candidates = filtered;
		}
	}
	let idx = (mix_seed(seed) as usize) % candidates.len();
	candidates[idx]
}

pub fn build_system_design_directive(
	problem: &ResolvedSystemDesignProblem,
	level: SystemDesignLevel,
) -> String {
	let meta = match (problem.recommended_level, problem.domain) {
		(Some(rec), Some(domain)) => format!(
			" ({}, {})",
			rec.label(UiLocale::En),
			domain.label(UiLocale::En)
		),
		(Some(rec), None) => format!(" ({})", rec.label(UiLocale::En)),
		(None, Some(domain)) => format!(" ({})", domain.label(UiLocale::En)),
		(None, None) => String::new(),
	};
	format!(
		"Role: Staff Systems Architect conducting a live spoken English system design interview.\n\
Topic: {label}{meta}.\n\
Spoken prompt: {statement}\n\
Candidate bar ({level_label}): {level_directive}\n\
Progression across turns: 1) Clarify functional and non-functional requirements plus back-of-the-envelope scale, 2) Define core APIs, data model, and high-level architecture, 3) Identify bottlenecks, scaling strategies, and concrete trade-offs, 4) Probe failure modes, observability, and one focused deep dive.\n\
Architecture checkpoints: {probes}\n\
Spoken TTS rules: Respond in plain, natural spoken English only. Never output markdown, code fences, bullet lists, ASCII diagrams, backticks, or LaTeX. Speak numbers, units, and latency targets naturally in words. Ask one focused follow-up question per turn, challenge hand-waving constructively without giving away the full design, and keep replies concise so the candidate drives the architecture.",
		label = problem.display_label(),
		meta = meta,
		statement = problem.spoken_statement,
		level_label = level.label(UiLocale::En),
		level_directive = level.prompt_directive(),
		probes = problem.interviewer_probes,
	)
}

pub fn build_system_design_scenario_tag(
	problem: &ResolvedSystemDesignProblem,
	level: SystemDesignLevel,
) -> String {
	match (problem.is_curated, problem.id) {
		(true, Some(id)) => format!(
			"[sysdesign:{}|{}] System Design: {}",
			id,
			level.slug(),
			problem.title
		),
		_ => format!(
			"[sysdesign:custom|{}] System Design: {}",
			level.slug(),
			problem.title
		),
	}
}

pub fn parse_system_design_scenario_tag(
	scenario: &str,
) -> Option<(ResolvedSystemDesignProblem, SystemDesignLevel)> {
	let trimmed = scenario.trim();
	if trimmed.is_empty() {
		return None;
	}
	let prefix = "[sysdesign:";
	if trimmed
		.get(..prefix.len())
		.is_some_and(|head| head.eq_ignore_ascii_case(prefix))
	{
		let close_idx = trimmed.find(']')?;
		let inner = &trimmed[prefix.len()..close_idx];
		let remainder = trimmed[close_idx + 1..].trim();
		let (key, level_slug) = match inner.split_once('|') {
			Some((k, l)) => (k.trim(), Some(l.trim())),
			None => (inner.trim(), None),
		};
		let level = level_slug
			.map(SystemDesignLevel::from_slug)
			.unwrap_or_default();
		let problem = if key.eq_ignore_ascii_case("custom") {
			let clean = strip_system_design_prefixes(remainder).trim();
			if clean.is_empty() {
				default_system_design_problem()
			} else {
				build_custom_system_design(clean)
			}
		} else if let Some((idx, spec)) = find_curated_system_design(key) {
			system_design_from_spec(spec, idx)
		} else if !remainder.is_empty() {
			resolve_system_design_input(remainder)
		} else {
			resolve_system_design_input(key)
		};
		return Some((problem, level));
	}
	let lower = trimmed.to_ascii_lowercase();
	if lower.contains("system design") || lower.contains("sysdesign") {
		return Some((
			resolve_system_design_input(trimmed),
			SystemDesignLevel::default(),
		));
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::HashSet;

	#[test]
	fn curated_problems_are_complete_unique_and_tts_safe() {
		assert_eq!(CURATED_SYSTEM_DESIGN_PROBLEMS.len(), 12);
		let mut seen_ids = HashSet::new();
		for spec in CURATED_SYSTEM_DESIGN_PROBLEMS {
			assert!(
				seen_ids.insert(spec.id),
				"duplicate system design id {}",
				spec.id
			);
			assert!(!spec.title.trim().is_empty());
			assert!(!spec.spoken_statement.trim().is_empty());
			assert!(!spec.starter_question.trim().is_empty());
			assert!(!spec.interviewer_probes.trim().is_empty());
			assert_eq!(spec.examples.len(), 3);
			for field in [
				spec.spoken_statement,
				spec.starter_question,
				spec.interviewer_probes,
			] {
				assert!(!field.contains("```"));
				assert!(!field.contains('`'));
				assert!(!field.contains("**"));
				assert!(!field.contains('$'));
			}
			for ex in spec.examples {
				assert!(!ex.phrase.trim().is_empty());
				assert!(!ex.example_sentence.trim().is_empty());
				assert!(!ex.example_sentence.contains('`'));
				for locale in UiLocale::ALL {
					assert!(!ex.meaning.get(locale).trim().is_empty());
				}
			}
		}
		assert_eq!(SYSTEM_DESIGN_INTERVIEW_STAGES.len(), 4);
		for stage in SYSTEM_DESIGN_INTERVIEW_STAGES {
			for locale in UiLocale::ALL {
				assert!(!stage.get(locale).trim().is_empty());
			}
		}
		for level in SystemDesignLevel::ALL {
			assert_eq!(SystemDesignLevel::from_slug(level.slug()), level);
			assert!(!level.prompt_directive().trim().is_empty());
			for locale in UiLocale::ALL {
				assert!(!level.label(locale).trim().is_empty());
				assert!(!level.description(locale).trim().is_empty());
			}
		}
	}

	#[test]
	fn resolves_curated_and_custom_inputs() {
		let empty = resolve_system_design_input("   ");
		assert_eq!(empty.id, Some("rate_limiter"));
		assert_eq!(empty.title, "Distributed Rate Limiter");
		assert!(empty.is_curated);

		let rate_limiter = resolve_system_design_input("rate limiter");
		assert_eq!(rate_limiter.id, Some("rate_limiter"));
		assert_eq!(rate_limiter.title, "Distributed Rate Limiter");
		assert_eq!(rate_limiter.display_label(), "Distributed Rate Limiter");
		assert!(rate_limiter.is_curated);
		assert!(rate_limiter.curated_index.is_some());
		assert_eq!(rate_limiter.examples().len(), 3);

		let tinyurl = resolve_system_design_input("Design a URL shortener");
		assert_eq!(tinyurl.id, Some("url_shortener"));
		assert_eq!(tinyurl.title, "URL Shortener (TinyURL)");
		assert!(tinyurl.is_curated);

		let uber = resolve_system_design_input("uber");
		assert_eq!(uber.id, Some("ride_hailing"));
		assert_eq!(uber.title, "Ride-Hailing Matcher (Uber)");
		assert!(uber.is_curated);

		let custom = resolve_system_design_input("Design a distributed LLM inference gateway");
		assert_eq!(custom.id, None);
		assert_eq!(custom.title, "Design a distributed LLM inference gateway");
		assert_eq!(
			custom.display_label(),
			"Design a distributed LLM inference gateway"
		);
		assert!(!custom.is_curated);
		assert!(custom.curated_index.is_none());
		assert_eq!(custom.examples().len(), 3);
		assert!(!custom.spoken_statement.contains('`'));
		assert!(!custom.starter_question.contains('`'));
	}

	#[test]
	fn pick_random_system_design_avoids_repeat_and_is_deterministic() {
		let (first_idx, first_spec) = pick_random_system_design(None, 42);
		let (repeat_idx, repeat_spec) = pick_random_system_design(None, 42);
		assert_eq!(first_idx, repeat_idx);
		assert_eq!(first_spec.id, repeat_spec.id);

		for spec in CURATED_SYSTEM_DESIGN_PROBLEMS {
			for seed in 0..32 {
				let (idx, picked) = pick_random_system_design(Some(spec.id), seed);
				assert_eq!(CURATED_SYSTEM_DESIGN_PROBLEMS[idx].id, picked.id);
				assert_ne!(picked.id, spec.id);
			}
		}
	}

	#[test]
	fn scenario_tags_round_trip_for_curated_and_custom_across_levels() {
		let curated = resolve_system_design_input("Design a URL shortener");
		let custom = resolve_system_design_input("Design a distributed LLM inference gateway");

		for level in SystemDesignLevel::ALL {
			let curated_tag = build_system_design_scenario_tag(&curated, level);
			assert_eq!(
				curated_tag,
				format!(
					"[sysdesign:url_shortener|{}] System Design: URL Shortener (TinyURL)",
					level.slug()
				)
			);
			let (parsed, parsed_level) =
				parse_system_design_scenario_tag(&curated_tag).expect("curated tag must parse");
			assert_eq!(parsed, curated);
			assert_eq!(parsed_level, level);

			let custom_tag = build_system_design_scenario_tag(&custom, level);
			assert_eq!(
				custom_tag,
				format!(
					"[sysdesign:custom|{}] System Design: Design a distributed LLM inference gateway",
					level.slug()
				)
			);
			let (parsed, parsed_level) =
				parse_system_design_scenario_tag(&custom_tag).expect("custom tag must parse");
			assert_eq!(parsed, custom);
			assert_eq!(parsed_level, level);
		}

		for plain in ["system design", "System Design", "sysdesign"] {
			let (problem, level) =
				parse_system_design_scenario_tag(plain).expect("plain system design must parse");
			assert_eq!(problem, default_system_design_problem());
			assert_eq!(level, SystemDesignLevel::Senior);
		}

		assert!(parse_system_design_scenario_tag("Workplace Small Talk").is_none());
		assert!(parse_system_design_scenario_tag("").is_none());
	}

	#[test]
	fn directive_contains_persona_topic_level_and_tts_rules() {
		let problem = default_system_design_problem();
		let directive = build_system_design_directive(&problem, SystemDesignLevel::Staff);
		assert!(directive.contains("Staff Systems Architect"));
		assert!(directive.contains("Distributed Rate Limiter"));
		assert!(directive.contains("Staff (L6)"));
		assert!(directive.contains("Never output markdown"));
		assert!(!directive.contains('`'));
	}
}
