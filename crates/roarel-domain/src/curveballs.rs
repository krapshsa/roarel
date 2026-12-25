use crate::learning::{LocalizedText, ScenarioId};

#[derive(Debug, Clone, Copy)]
pub struct CurveballSpec {
	pub id: &'static str,
	pub title: LocalizedText,
	pub hint: LocalizedText,
	pub prompt_injection: &'static str,
}

const SMALL_TALK_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "small_talk_third_coworker",
		title: LocalizedText {
			zh_tw: "新同事突然加入聊天",
			zh_cn: "新同事突然加入聊天",
			en: "New Coworker Walks Up",
		},
		hint: LocalizedText {
			zh_tw: "快速用一兩句話把剛聊的話題串給新加入的人，順手招呼對方",
			zh_cn: "快速用一两句话把刚聊的话题串给新加入的人，顺手招呼对方",
			en: "Briefly loop the newcomer in with a quick recap and welcome them into the chat",
		},
		prompt_injection: "Mid-conversation twist: A friendly new teammate from another team just walked up to grab coffee. Briefly introduce them to the user and ask the user to catch them up on what you were just talking about in one casual sentence.",
	},
	CurveballSpec {
		id: "small_talk_two_minute_warning",
		title: LocalizedText {
			zh_tw: "兩分鐘後會議開始",
			zh_cn: "两分钟后会议开始",
			en: "2-Minute Meeting Warning",
		},
		hint: LocalizedText {
			zh_tw: "自然收尾不尷尬，簡短回應重點並約定下次再聊",
			zh_cn: "自然收尾不尴尬，简短回应重点并约定下次再聊",
			en: "Wrap up gracefully, land your last point concisely, and suggest catching up later",
		},
		prompt_injection: "Mid-conversation twist: Glance at your watch and realize your next meeting starts in two minutes. React naturally, ask one quick closing question so the user has to land their point briefly and wrap up the chat smoothly.",
	},
	CurveballSpec {
		id: "small_talk_playful_disagreement",
		title: LocalizedText {
			zh_tw: "對方唱反調開玩笑",
			zh_cn: "对方唱反调开玩笑",
			en: "Playful Disagreement",
		},
		hint: LocalizedText {
			zh_tw: "輕鬆接招不用嚴肅辯論，幽默捍衛自己的品味或反問對方推薦",
			zh_cn: "轻松接招不用严肃辩论，幽默捍卫自己的品味或反问对方推荐",
			en: "Keep it light—defend your taste with humor or tease them into sharing their pick",
		},
		prompt_injection: "Mid-conversation twist: Playfully and good-naturedly disagree with the user's taste, habit, or recommendation (like teasing that it is overrated or admitting you had the exact opposite experience). Invite them to defend their pick with a laugh.",
	},
	CurveballSpec {
		id: "small_talk_plan_disaster",
		title: LocalizedText {
			zh_tw: "週末計畫突發狀況",
			zh_cn: "周末计划突发状况",
			en: "Weekend Plan Twist",
		},
		hint: LocalizedText {
			zh_tw: "馬上臨場想個備案，練習用條件句或隨性轉折回應意外",
			zh_cn: "马上临场想个备选方案，练习用条件句或随性转折回应意外",
			en: "Pivot on the spot with a backup plan and react naturally to the sudden hiccup",
		},
		prompt_injection: "Mid-conversation twist: Mention a sudden snag that could derail their plan or a similar weekend plan (such as a heavy rainstorm forecast, transit shutdown, or sold-out tickets). Ask how they would improvise a backup plan.",
	},
	CurveballSpec {
		id: "small_talk_unexpected_connection",
		title: LocalizedText {
			zh_tw: "意外發現神奇共同點",
			zh_cn: "意外发现神奇共同点",
			en: "Unexpected Shared Link",
		},
		hint: LocalizedText {
			zh_tw: "順勢接住驚喜情緒，追問一個具體細節把話題延伸下去",
			zh_cn: "顺势接住惊喜情绪，追问一个具体细节把话题延伸下去",
			en: "Match the surprise and ask a specific follow-up to build on the shared connection",
		},
		prompt_injection: "Mid-conversation twist: Express genuine surprise after noticing an unexpected connection with what the user just said (same niche hobby, hometown neighborhood, or mutual favorite spot). Share one quick detail and ask a follow-up.",
	},
];

const INTERVIEW_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "interview_personal_vs_team",
		title: LocalizedText {
			zh_tw: "追問你個人 vs 團隊貢獻",
			zh_cn: "追问你个人 vs 团队贡献",
			en: "Your Decision vs. Team",
		},
		hint: LocalizedText {
			zh_tw: "從「我們」切換回「我」，清楚點出你親自拍板或動手的關鍵動作",
			zh_cn: "从「我们」切换回「我」，清楚点出你亲自拍板或动手的关键动作",
			en: "Switch from 'we' to 'I' and pinpoint the exact call or work you personally owned",
		},
		prompt_injection: "Mid-interview curveball: Politely press the candidate to separate their individual ownership from the team's work. Ask specifically what they personally decided, built, or drove versus what teammates handled.",
	},
	CurveballSpec {
		id: "interview_quantify_impact",
		title: LocalizedText {
			zh_tw: "要求量化商業影響力",
			zh_cn: "要求量化商业影响力",
			en: "Quantify Business Impact",
		},
		hint: LocalizedText {
			zh_tw: "搬出前後對比指標、時間省幅或估算口徑，別只說「效果很好」",
			zh_cn: "搬出前后对比指标、时间省幅或估算口径，别只说「效果很好」",
			en: "Anchor your result with before/after metrics or a transparent estimate instead of vague praise",
		},
		prompt_injection: "Mid-interview curveball: Challenge the candidate to quantify the real-world or business impact of their story. Ask what concrete metrics moved before and after, or how they would measure success if exact numbers weren't tracked.",
	},
	CurveballSpec {
		id: "interview_half_timeline",
		title: LocalizedText {
			zh_tw: "工期砍半你會怎麼重做",
			zh_cn: "工期砍半你会怎么重做",
			en: "Redo in Half the Time",
		},
		hint: LocalizedText {
			zh_tw: "展現取捨思維：先講哪塊必須保留、哪塊會果斷砍掉或延後",
			zh_cn: "展现取舍思维：先讲哪块必须保留、哪块会果断砍掉或延后",
			en: "Show ruthless prioritization: state what you would keep, what you would cut, and why",
		},
		prompt_injection: "Mid-interview curveball: Ask a hypothetical constraint question: if they had to redo that exact project with half the timeline and half the resources, what would they cut first and what core piece would they refuse to compromise on?",
	},
	CurveballSpec {
		id: "interview_skeptical_stakeholder",
		title: LocalizedText {
			zh_tw: "質疑方曾如何強烈反對",
			zh_cn: "质疑方曾如何强烈反对",
			en: "Skeptical Stakeholder Pushback",
		},
		hint: LocalizedText {
			zh_tw: "先公平轉述對方的顧慮，再說明你用什麼證據或讓步取得共識",
			zh_cn: "先公平转述对方的顾虑，再说明你用什么证据或让步取得共识",
			en: "Frame the skeptic's concern fairly, then explain the data or compromise that won alignment",
		},
		prompt_injection: "Mid-interview curveball: Probe for friction. Ask who was most skeptical of their approach, what exact pushback that stakeholder raised, and how the candidate handled the disagreement without bulldozing them.",
	},
	CurveballSpec {
		id: "interview_painful_tradeoff",
		title: LocalizedText {
			zh_tw: "哪個取捨後來反咬你一口",
			zh_cn: "哪个取舍后来反咬你一口",
			en: "Trade-Off That Hurt Later",
		},
		hint: LocalizedText {
			zh_tw: "坦誠說出一個真實代價與復盤收穫，避免包裝成假缺點",
			zh_cn: "坦诚说出一个真实代价与复盘收获，避免包装成假缺点",
			en: "Own a real downside candidly and highlight what you would watch for next time",
		},
		prompt_injection: "Mid-interview curveball: Ask about a trade-off or shortcut from their story that came back to bite the team later, and what they learned from dealing with that consequence.",
	},
];

const STANDUP_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "standup_ship_two_days_early",
		title: LocalizedText {
			zh_tw: "PM 臨時要求提前兩天上線",
			zh_cn: "PM 临时要求提前两天上线",
			en: "PM Wants It 2 Days Early",
		},
		hint: LocalizedText {
			zh_tw: "別直接硬扛或直接說不行，提出「縮小範圍提前交」與「保品質原期交」的選項",
			zh_cn: "别直接硬扛或直接说不行，提出「缩小范围提前交」与「保品质原期交」的选项",
			en: "Offer clear options instead of a flat yes or no: trim scope to ship early, or protect quality on the original date",
		},
		prompt_injection: "Mid-standup curveball: Jump in as the PM or lead and say marketing moved the launch up, so you need this shipped two days earlier than planned. Ask the user what scope has to drop or what help they need to hit the earlier date.",
	},
	CurveballSpec {
		id: "standup_upstream_api_broke",
		title: LocalizedText {
			zh_tw: "上游 API 規格無預警變更",
			zh_cn: "上游 API 规格无预警变更",
			en: "Upstream API Contract Broke",
		},
		hint: LocalizedText {
			zh_tw: "先講清受影響範圍，再提出短期解套（mock/回退）與跨組對齊動作",
			zh_cn: "先讲清受影响范围，再提出短期解套（mock/回退）与跨组对齐动作",
			en: "State the blast radius clearly, propose a short-term workaround, and name who you will sync with",
		},
		prompt_injection: "Mid-standup curveball: Break the news that an upstream team just changed their API response schema overnight and staging integration tests are now failing. Ask the user how this changes their plan for today.",
	},
	CurveballSpec {
		id: "standup_reviewer_ooo",
		title: LocalizedText {
			zh_tw: "關鍵審核者請假到週五",
			zh_cn: "关键审核者请假到周五",
			en: "Key Reviewer OOO Until Friday",
		},
		hint: LocalizedText {
			zh_tw: "主動提出替代 reviewer、拆分小 PR 或改做不阻塞的任務",
			zh_cn: "主动提出替代 reviewer、拆分小 PR 或改做不阻塞的任务",
			en: "Proactively propose a backup reviewer, a smaller split PR, or parallel unblocked work",
		},
		prompt_injection: "Mid-standup curveball: Mention that the senior engineer who owns the repo and usually approves their PRs just called out sick until Friday. Ask how the user plans to keep their work moving without sitting blocked.",
	},
	CurveballSpec {
		id: "standup_prod_latency_spike",
		title: LocalizedText {
			zh_tw: "線上延遲警報突然飆升",
			zh_cn: "线上延迟警报突然飙升",
			en: "Prod Latency Alert Just Spiked",
		},
		hint: LocalizedText {
			zh_tw: "立刻切入危機優先序：說明誰先排查、原任務怎麼暫停與何時回報",
			zh_cn: "立刻切入危机优先级：说明谁先排查、原任务怎么暂停与何时回报",
			en: "Reprioritize cleanly: state your immediate triage step, what slips, and when you will post an update",
		},
		prompt_injection: "Mid-standup curveball: Interrupt briefly because PagerDuty just fired a production latency spike alert in the service area the user touched yesterday. Ask whether they need to pause today's ticket to triage and what their first check is.",
	},
	CurveballSpec {
		id: "standup_exec_twenty_seconds",
		title: LocalizedText {
			zh_tw: "高階主管要 20 秒白話總結",
			zh_cn: "高层主管要 20 秒大白话总结",
			en: "20-Second Exec Summary",
		},
		hint: LocalizedText {
			zh_tw: "丟掉底層術語，只說「進度燈號、用戶影響、是否需要支援」三件事",
			zh_cn: "丢掉底层术语，只说「进度灯号、用户影响、是否需要支援」三件事",
			en: "Drop the jargon and deliver status, user impact, and whether you need help in two sentences",
		},
		prompt_injection: "Mid-standup curveball: Tell the user a non-technical VP just joined the call and wants a 20-second plain-English summary of where things stand and whether launch is at risk—no engineering jargon.",
	},
];

const DEBATE_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "debate_real_world_counterexample",
		title: LocalizedText {
			zh_tw: "高知名度真實反例打臉",
			zh_cn: "高知名度真实反例打脸",
			en: "High-Profile Counterexample",
		},
		hint: LocalizedText {
			zh_tw: "別硬拗否認反例，拆解那個案例的特殊前提來界定你的論點邊界",
			zh_cn: "别硬拗否认反例，拆解那个案例的特殊前提来界定你的论点边界",
			en: "Acknowledge the counterexample and distinguish the specific conditions where your view still holds",
		},
		prompt_injection: "Mid-debate curveball: Bring up a sharp, well-known real-world counterexample where the opposite of the user's stance succeeded—or where their preferred approach failed publicly. Ask how their argument accounts for it.",
	},
	CurveballSpec {
		id: "debate_budget_cut_extreme",
		title: LocalizedText {
			zh_tw: "預算腰斬被迫二選一",
			zh_cn: "预算腰斩被迫二选一",
			en: "Budget Cut Forces One Extreme",
		},
		hint: LocalizedText {
			zh_tw: "別停留在「兩者平衡」，被迫站隊時說清你的核心判斷標準",
			zh_cn: "别停留在「两者平衡」，被迫站队时说清你的核心判断标准",
			en: "Step off the fence: commit to one side under scarcity and explain the deciding principle",
		},
		prompt_injection: "Mid-debate curveball: Remove the comfortable middle ground by introducing a 50% budget or headcount cut that forces choosing one extreme over the other. Press the user to commit to one option and justify the sacrifice.",
	},
	CurveballSpec {
		id: "debate_junior_perspective",
		title: LocalizedText {
			zh_tw: "資淺成員的切身反對",
			zh_cn: "资浅成员的切身反对",
			en: "Junior Teammate Pushes Back",
		},
		hint: LocalizedText {
			zh_tw: "先同理新手視角再調整解法，展現有說服力又不傲慢的語氣",
			zh_cn: "先同理新手视角再调整解法，展现有说服力又不傲慢的语气",
			en: "Validate the junior perspective with empathy, then show how your stance protects or adapts for them",
		},
		prompt_injection: "Mid-debate curveball: Reframe the debate from the shoes of a brand-new or junior team member who feels directly hurt or left behind by the user's position. Ask how the user would persuade that person empathetically.",
	},
	CurveballSpec {
		id: "debate_three_year_consequence",
		title: LocalizedText {
			zh_tw: "快轉三年後的副作用",
			zh_cn: "快转三年后的副作用",
			en: "3-Year Second-Order Fallout",
		},
		hint: LocalizedText {
			zh_tw: "從短期好處拉長到長期結構風險，提出護欄或退場機制",
			zh_cn: "从短期好处拉长到长期结构风险，提出护栏或退场机制",
			en: "Zoom out beyond short-term wins and propose a guardrail for the 3-year unintended consequence",
		},
		prompt_injection: "Mid-debate curveball: Fast-forward three years and point out a subtle second-order consequence or cultural side effect of the user's stance becoming the default. Ask what guardrail would prevent that decay.",
	},
	CurveballSpec {
		id: "debate_steelman_opposition",
		title: LocalizedText {
			zh_tw: "幫對手講出最強論點",
			zh_cn: "帮对手讲出最强论点",
			en: "Steelman the Other Side",
		},
		hint: LocalizedText {
			zh_tw: "真誠替反方說出最有道理的一點，再用「即便如此…」穩健反擊",
			zh_cn: "真诚替反方说出最有道理的一点，再用「即便如此……」稳健反击",
			en: "State the strongest fair case against your own view, then explain why your stance still outweighs it",
		},
		prompt_injection: "Mid-debate curveball: Challenge the user to steelman the opposing side—ask them to voice the single strongest, fairest argument against their own position before explaining why they still hold their view.",
	},
];

const CIRCUMLOCUTION_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "circumlocution_describe_opposite",
		title: LocalizedText {
			zh_tw: "改用「反義概念」反推提示",
			zh_cn: "改用「反义概念」反推提示",
			en: "Describe Its Exact Opposite",
		},
		hint: LocalizedText {
			zh_tw: "從「如果沒有它會怎樣」或「跟它完全相反的是什麼」切入描述",
			zh_cn: "从「如果没有它会怎样」或「跟它完全相反的是什么」切入描述",
			en: "Flip your angle: describe what its opposite looks like or what happens when it is missing",
		},
		prompt_injection: "Mid-game curveball: Tell the user you're still slightly stuck and challenge them to give you a clue by describing the exact opposite of the target concept—or what everyday chaos happens when it's missing—without naming the word.",
	},
	CurveballSpec {
		id: "circumlocution_ten_year_old",
		title: LocalizedText {
			zh_tw: "改用十歲小孩聽得懂的話",
			zh_cn: "改用十岁小孩听得懂的话",
			en: "Explain to a 10-Year-Old",
		},
		hint: LocalizedText {
			zh_tw: "丟掉抽象大詞，換成校園、遊戲或家庭生活的具體畫面",
			zh_cn: "丢掉抽象大词，换成校园、游戏或家庭生活的具体画面",
			en: "Drop abstract vocabulary and paint a simple school, game, or home scene a kid instantly gets",
		},
		prompt_injection: "Mid-game curveball: Playfully say that clue sounded too textbook and ask the user to re-explain the exact same target concept as if they were talking to a curious 10-year-old using simple, concrete everyday words.",
	},
	CurveballSpec {
		id: "circumlocution_accidental_misuse",
		title: LocalizedText {
			zh_tw: "描述「用錯它」的糗事場景",
			zh_cn: "描述「用错它」的糗事场景",
			en: "Describe an Accidental Misuse",
		},
		hint: LocalizedText {
			zh_tw: "講一個有人不小心誤用或搞砸它的生活畫面，讓對手秒懂",
			zh_cn: "讲一个有人不小心误用或搞砸它的生活画面，让对手秒懂",
			en: "Tell a quick mini-story of someone using it the wrong way so its real purpose clicks",
		},
		prompt_injection: "Mid-game curveball: Ask for a funny or vivid hint—ask the user to describe a scene where someone accidentally misuses this thing or messes up because of it, still without saying the forbidden word.",
	},
	CurveballSpec {
		id: "circumlocution_two_unrelated_items",
		title: LocalizedText {
			zh_tw: "用兩個毫不相干的日常物混搭比喻",
			zh_cn: "用两个毫不相干的日常物混搭比喻",
			en: "Mash Up Two Everyday Items",
		},
		hint: LocalizedText {
			zh_tw: "用「它就像 A 加上 B」的創意類比，點出外型、功能或感覺",
			zh_cn: "用「它就像 A 加上 B」的创意类比，点出外型、功能或感觉",
			en: "Compare it to a mashup of two totally unrelated everyday objects to highlight shape or function",
		},
		prompt_injection: "Mid-game curveball: Raise the fun by asking the user to describe the target concept as a mashup of two completely unrelated everyday objects (e.g., 'it's like a mix between X and Y'), without using the target word.",
	},
];

const LEETCODE_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "leetcode_unbounded_stream",
		title: LocalizedText {
			zh_tw: "資料暴增塞不進記憶體",
			zh_cn: "数据暴增塞不进内存",
			en: "Stream Too Big for RAM",
		},
		hint: LocalizedText {
			zh_tw: "改談串流單次掃描、外部排序、分片或固定大小資料結構（如 heap/sketch）",
			zh_cn: "改谈流式单次扫描、外部排序、分片或固定大小数据结构（如 heap/sketch）",
			en: "Pivot to streaming single-pass logic, chunking/external sort, or bounded-memory structures",
		},
		prompt_injection: "Mid-interview follow-up twist: Tell the candidate the input is no longer a small in-memory array—it is an unbounded stream or terabyte-scale dataset that cannot fit in RAM. Ask how they adapt their algorithm and memory strategy.",
	},
	CurveballSpec {
		id: "leetcode_constant_extra_space",
		title: LocalizedText {
			zh_tw: "強制 O(1) 額外空間挑戰",
			zh_cn: "强制 O(1) 额外空间挑战",
			en: "Strict O(1) Extra Space",
		},
		hint: LocalizedText {
			zh_tw: "思考原地修改、雙指標或位元技巧，並主動說明是否會破壞原輸入",
			zh_cn: "思考原地修改、双指针或位运算技巧，并主动说明是否会破坏原输入",
			en: "Explore in-place pointers or state encoding, and explicitly clarify whether mutating input is allowed",
		},
		prompt_injection: "Mid-interview follow-up twist: Constrain the candidate to O(1) extra space—no auxiliary hash map or extra array allowed. Ask whether they can solve it in-place and what trade-off that introduces to time complexity or input mutation.",
	},
	CurveballSpec {
		id: "leetcode_concurrent_access",
		title: LocalizedText {
			zh_tw: "多執行緒併發讀寫考驗",
			zh_cn: "多线程并发读写考验",
			en: "Multi-Threaded Concurrency",
		},
		hint: LocalizedText {
			zh_tw: "點出共享狀態的競態條件，比較粗鎖、細粒度分片鎖或無鎖設計",
			zh_cn: "点出共享状态的竞态条件，比较粗锁、细粒度分片锁或无锁设计",
			en: "Identify shared-state race conditions and weigh coarse locks, sharded locks, or lock-free reads",
		},
		prompt_injection: "Mid-interview follow-up twist: Ask how their solution behaves if dozens of threads call it concurrently with mixed reads and writes. Press them on race conditions, locking granularity, and contention bottlenecks.",
	},
	CurveballSpec {
		id: "leetcode_adversarial_worst_case",
		title: LocalizedText {
			zh_tw: "惡意極端輸入擊穿平均複雜度",
			zh_cn: "恶意极端输入击穿平均复杂度",
			en: "Adversarial Worst-Case Input",
		},
		hint: LocalizedText {
			zh_tw: "找出讓目前演算法退化的資料型態（如雜湊碰撞、偏斜樹），並給防禦手段",
			zh_cn: "找出让当前算法退化的数据形态（如哈希碰撞、偏斜树），并给防御手段",
			en: "Spot what input degrades your average runtime (skew, collisions, duplicates) and harden against it",
		},
		prompt_injection: "Mid-interview follow-up twist: Point out that an adversarial input (such as all duplicates, already-sorted data, or hash collisions) could push their average-case solution into worst-case complexity. Ask how they would guarantee worst-case performance.",
	},
	CurveballSpec {
		id: "leetcode_avoid_stack_overflow",
		title: LocalizedText {
			zh_tw: "輸入放大百倍避開遞迴爆棧",
			zh_cn: "输入放大百倍避开递归爆栈",
			en: "100x Scale: No Stack Overflow",
		},
		hint: LocalizedText {
			zh_tw: "把遞迴思路轉成顯式疊代堆疊或 Morris/BFS 走訪，說清記憶體上限",
			zh_cn: "把递归思路转成显式迭代栈或 Morris/BFS 遍历，说清内存上限",
			en: "Convert recursion to an explicit iterative stack or queue and explain the memory bound clearly",
		},
		prompt_injection: "Mid-interview follow-up twist: Increase input depth by 100x so deep recursion will trigger a stack overflow in production. Ask the candidate how they would rewrite the traversal iteratively and whether edge cases change.",
	},
	CurveballSpec {
		id: "leetcode_dynamic_updates",
		title: LocalizedText {
			zh_tw: "查詢之間穿插動態增刪改",
			zh_cn: "查询之间穿插动态增删改",
			en: "Dynamic Updates Between Queries",
		},
		hint: LocalizedText {
			zh_tw: "靜態預處理失效了，權衡讀寫比例並切換到增量維護結構（如樹狀陣列/平衡樹）",
			zh_cn: "静态预处理失效了，权衡读写比例并切换到增量维护结构（如树状数组/平衡树）",
			en: "Re-evaluate static precomputation: weigh read/write ratio and discuss incremental structures",
		},
		prompt_injection: "Mid-interview follow-up twist: Tell the candidate that instead of a one-time computation, the dataset now receives frequent inserts, updates, or deletes interleaved with queries. Ask how their data structure choice changes.",
	},
];

pub const SYSTEM_DESIGN_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "sysdesign_celebrity_hot_key",
		title: LocalizedText {
			zh_tw: "明星熱點 Key 流量暴衝百倍",
			zh_cn: "明星热点 Key 流量暴冲百倍",
			en: "100x Celebrity Hot-Key Spike",
		},
		hint: LocalizedText {
			zh_tw: "點出單分片被打爆的風險，提出本地快取、Key 加鹽分片或請求合併",
			zh_cn: "点出单分片被打爆的风险，提出本地缓存、Key 加盐分片或请求合并",
			en: "Call out single-shard overload and propose local caching, salted/sharded keys, or request coalescing",
		},
		prompt_injection: "Mid-design curveball: A viral celebrity event just caused 100x traffic on a single hot key, hammering one cache node and one database shard. Ask the candidate how their design detects and survives that hot-key skew.",
	},
	CurveballSpec {
		id: "sysdesign_az_outage_mid_write",
		title: LocalizedText {
			zh_tw: "寫入途中整個可用區斷線",
			zh_cn: "写入途中整个可用区断线",
			en: "Full AZ Outage Mid-Write",
		},
		hint: LocalizedText {
			zh_tw: "交代同步/非同步複製的 RPO/RTO、腦裂防護與自動故障轉移步驟",
			zh_cn: "交代同步/异步复制的 RPO/RTO、脑裂防护与自动故障转移步骤",
			en: "Walk through replication durability (RPO/RTO), split-brain prevention, and failover behavior",
		},
		prompt_injection: "Mid-design curveball: An entire availability zone just went dark right in the middle of peak writes. Ask what happens to in-flight writes, how failover avoids split-brain, and whether any acknowledged data could be lost.",
	},
	CurveballSpec {
		id: "sysdesign_gdpr_data_residency",
		title: LocalizedText {
			zh_tw: "歐盟 GDPR 跨區資料落地限制",
			zh_cn: "欧盟 GDPR 跨区数据落地限制",
			en: "Strict GDPR Data Residency",
		},
		hint: LocalizedText {
			zh_tw: "區分跨區路由與資料隔離，說清 PII 留在當地與跨區查詢的取捨",
			zh_cn: "区分跨区路由与数据隔离，说清 PII 留在当地与跨区查询的取舍",
			en: "Separate regional data silos from global routing and explain how PII stays in-region",
		},
		prompt_injection: "Mid-design curveball: Legal just added a hard requirement: EU user data must never leave EU storage or backups for GDPR residency, while global reads still need low latency. Ask how they adapt partitioning, routing, and replication.",
	},
	CurveballSpec {
		id: "sysdesign_fifty_percent_cost_cut",
		title: LocalizedText {
			zh_tw: "基礎設施預算瞬間腰斬 50%",
			zh_cn: "基础设施预算瞬间腰斩 50%",
			en: "Sudden 50% Infra Cost Cut",
		},
		hint: LocalizedText {
			zh_tw: "先找最大成本大戶（儲存/頻寬/算力），談冷熱分層、降級與彈性取捨",
			zh_cn: "先找最大成本大户（存储/带宽/算力），谈冷热分层、降级与弹性取舍",
			en: "Target the biggest bill drivers first—storage tiering, egress, or over-provisioned compute—and state what degrades",
		},
		prompt_injection: "Mid-design curveball: Finance just mandated cutting infrastructure costs by 50% next quarter without breaking core SLOs. Ask where the biggest cost sits in their architecture and what concrete optimizations or compromises they would make.",
	},
	CurveballSpec {
		id: "sysdesign_downstream_p99_spike",
		title: LocalizedText {
			zh_tw: "下游服務靜默變慢 p99 飆到 5 秒",
			zh_cn: "下游服务静默变慢 p99 飙到 5 秒",
			en: "Silent Downstream p99 -> 5s",
		},
		hint: LocalizedText {
			zh_tw: "講清楚如何防止執行緒池耗盡引發雪崩：超時、熔斷、艙壁隔離與降級回應",
			zh_cn: "讲清楚如何防止线程池耗尽引发雪崩：超时、熔断、舱壁隔离与降级响应",
			en: "Stop cascading failure: explain strict timeouts, circuit breakers, bulkheads, and graceful fallback",
		},
		prompt_injection: "Mid-design curveball: A critical downstream dependency isn't returning errors—it silently slowed down to a 5-second p99 latency, and worker threads are piling up. Ask how they prevent cascading failure across the whole system.",
	},
	CurveballSpec {
		id: "sysdesign_retry_storm_ddos",
		title: LocalizedText {
			zh_tw: "惡意重試風暴與 DDoS 夾擊",
			zh_cn: "恶意重试风暴与 DDoS 夹击",
			en: "Retry Storm & DDoS Wave",
		},
		hint: LocalizedText {
			zh_tw: "邊緣限流、指數退避加抖動、重試預算與負載卸載（load shedding）缺一不可",
			zh_cn: "边缘限流、指数退避加抖动、重试预算与负载卸载（load shedding）缺一不可",
			en: "Combine edge rate limiting, exponential backoff with jitter, retry budgets, and load shedding",
		},
		prompt_injection: "Mid-design curveball: A brief hiccup triggered aggressive client retries at the exact same time as a bot DDoS wave, multiplying traffic 20x. Ask how they stop the retry storm and protect healthy users.",
	},
];

pub const GENERAL_CURVEBALLS: &[CurveballSpec] = &[
	CurveballSpec {
		id: "general_sixty_seconds_left",
		title: LocalizedText {
			zh_tw: "只剩 60 秒請直接給結論",
			zh_cn: "只剩 60 秒请直接给结论",
			en: "60 Seconds Left: Bottom Line",
		},
		hint: LocalizedText {
			zh_tw: "結論先行（BLUF），用最多兩句話講完核心主張與下一步",
			zh_cn: "结论先行（BLUF），用最多两句话讲完核心主张与下一步",
			en: "Lead with the bottom line up front in two crisp sentences, plus one clear next step",
		},
		prompt_injection: "Mid-conversation twist: Politely interrupt and say you only have 60 seconds left before you have to run—ask the user for the crisp bottom line and the one action or takeaway they want you to remember.",
	},
	CurveballSpec {
		id: "general_concrete_example",
		title: LocalizedText {
			zh_tw: "對方半信半疑要具體案例",
			zh_cn: "对方半信半疑要具体案例",
			en: "Skeptical Listener Wants Proof",
		},
		hint: LocalizedText {
			zh_tw: "停止抽象論述，立刻用一個具體場景、數字或親身故事落地佐證",
			zh_cn: "停止抽象论述，立刻用一个具体场景、数字或亲身故事落地佐证",
			en: "Drop the abstractions and ground your point with one concrete scene, number, or real example",
		},
		prompt_injection: "Mid-conversation twist: Sound respectfully skeptical—say their point sounds good in theory, and ask them to walk you through one concrete, real-world example to make it convincing.",
	},
	CurveballSpec {
		id: "general_constraint_change",
		title: LocalizedText {
			zh_tw: "預算或條件臨時大改",
			zh_cn: "预算或条件临时大改",
			en: "Sudden Constraint Shift",
		},
		hint: LocalizedText {
			zh_tw: "先確認新限制，再用「既然如此，我們先優先保住…」靈活調整方案",
			zh_cn: "先确认新限制，再用「既然如此，我们先优先保住……」灵活调整方案",
			en: "Acknowledge the new constraint calmly and pivot to what you would prioritize first under it",
		},
		prompt_injection: "Mid-conversation twist: Throw in a sudden change of constraint—cut the available budget, time, or resources in half—and ask how the user would adjust their plan on the fly.",
	},
	CurveballSpec {
		id: "general_polite_clarification",
		title: LocalizedText {
			zh_tw: "對方聽錯重點需禮貌澄清",
			zh_cn: "对方听错重点需礼貌澄清",
			en: "Polite Misunderstanding Repair",
		},
		hint: LocalizedText {
			zh_tw: "先肯定對方的理解意圖，再用「其實我更想強調的是…」溫和拉回原意",
			zh_cn: "先肯定对方的理解意图，再用「其实我更想强调的是……」温和拉回原意",
			en: "Acknowledge them warmly, then gently reframe what you actually meant without sounding defensive",
		},
		prompt_injection: "Mid-conversation twist: Slightly misinterpret one key detail the user just said (paraphrase it back in a subtly wrong way) so the user has to politely catch the misunderstanding and clarify their real point.",
	},
];

pub fn curveballs_for(category: ScenarioId) -> &'static [CurveballSpec] {
	match category {
		ScenarioId::SmallTalk => SMALL_TALK_CURVEBALLS,
		ScenarioId::Interview => INTERVIEW_CURVEBALLS,
		ScenarioId::Standup => STANDUP_CURVEBALLS,
		ScenarioId::Debate => DEBATE_CURVEBALLS,
		ScenarioId::Circumlocution => CIRCUMLOCUTION_CURVEBALLS,
		ScenarioId::LeetCode => LEETCODE_CURVEBALLS,
		ScenarioId::SystemDesign => SYSTEM_DESIGN_CURVEBALLS,
		ScenarioId::Custom => GENERAL_CURVEBALLS,
	}
}

pub fn pick_curveball_from_slice(
	pool: &'static [CurveballSpec],
	exclude_ids: &[&str],
	seed: u64,
) -> &'static CurveballSpec {
	let active_pool = if pool.is_empty() {
		GENERAL_CURVEBALLS
	} else {
		pool
	};
	let available_count = active_pool
		.iter()
		.filter(|spec| !exclude_ids.contains(&spec.id))
		.count();
	if available_count == 0 {
		let idx = (seed % active_pool.len() as u64) as usize;
		return &active_pool[idx];
	}
	let target = (seed % available_count as u64) as usize;
	active_pool
		.iter()
		.filter(|spec| !exclude_ids.contains(&spec.id))
		.nth(target)
		.expect("available_count > 0 guarantees nth exists")
}

pub fn pick_curveball(
	category: ScenarioId,
	exclude_ids: &[&str],
	seed: u64,
) -> &'static CurveballSpec {
	pick_curveball_from_slice(curveballs_for(category), exclude_ids, seed)
}

pub fn should_auto_trigger_curveball(
	completed_user_turns: usize,
	target_turns: u8,
	already_triggered: bool,
) -> bool {
	if already_triggered || target_turns < 3 {
		return false;
	}
	let trigger_turn = (target_turns as usize / 2).max(1);
	completed_user_turns == trigger_turn && completed_user_turns < target_turns as usize
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::HashSet;

	fn assert_localized_non_empty(text: LocalizedText, context: &str) {
		assert!(!text.zh_tw.trim().is_empty(), "{context} zh_tw empty");
		assert!(!text.zh_cn.trim().is_empty(), "{context} zh_cn empty");
		assert!(!text.en.trim().is_empty(), "{context} en empty");
	}

	fn is_snake_case(id: &str) -> bool {
		!id.is_empty()
			&& !id.starts_with('_')
			&& !id.ends_with('_')
			&& !id.contains("__")
			&& id
				.chars()
				.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
	}

	#[test]
	fn all_forty_curveballs_have_unique_ids_and_non_empty_fields() {
		let pools: &[(&str, &[CurveballSpec], usize)] = &[
			("small_talk", SMALL_TALK_CURVEBALLS, 5),
			("interview", INTERVIEW_CURVEBALLS, 5),
			("standup", STANDUP_CURVEBALLS, 5),
			("debate", DEBATE_CURVEBALLS, 5),
			("circumlocution", CIRCUMLOCUTION_CURVEBALLS, 4),
			("leetcode", LEETCODE_CURVEBALLS, 6),
			("system_design", SYSTEM_DESIGN_CURVEBALLS, 6),
			("general", GENERAL_CURVEBALLS, 4),
		];

		let mut seen_ids = HashSet::new();
		let mut total = 0usize;

		for &(pool_name, pool, expected_len) in pools {
			assert_eq!(pool.len(), expected_len, "{pool_name} pool size mismatch");
			for spec in pool {
				total += 1;
				assert!(
					is_snake_case(spec.id),
					"{pool_name} curveball id is not snake_case: {}",
					spec.id
				);
				assert!(
					seen_ids.insert(spec.id),
					"duplicate curveball id detected: {}",
					spec.id
				);
				assert_localized_non_empty(spec.title, spec.id);
				assert_localized_non_empty(spec.hint, spec.id);
				assert!(
					!spec.prompt_injection.trim().is_empty(),
					"{} prompt_injection empty",
					spec.id
				);
			}
		}

		assert_eq!(total, 40);
		assert_eq!(seen_ids.len(), 40);

		for category in ScenarioId::ALL {
			assert!(
				!curveballs_for(category).is_empty(),
				"empty curveball pool for {category:?}"
			);
		}
	}

	#[test]
	fn pick_curveball_avoids_excluded_ids_until_pool_exhausted_then_wraps() {
		for category in ScenarioId::ALL {
			let pool = curveballs_for(category);
			let mut excluded: Vec<&str> = Vec::new();
			for step in 0..pool.len() {
				let picked = pick_curveball(category, &excluded, (step as u64) * 7 + 3);
				assert!(
					!excluded.contains(&picked.id),
					"pick_curveball repeated excluded id {} for {category:?}",
					picked.id
				);
				excluded.push(picked.id);
			}
			assert_eq!(excluded.len(), pool.len());

			for seed in [0u64, 1, 2, 5, 19, u64::MAX] {
				let wrapped = pick_curveball(category, &excluded, seed);
				assert_eq!(wrapped.id, pool[(seed % pool.len() as u64) as usize].id);
			}
		}

		for pool in [SYSTEM_DESIGN_CURVEBALLS, GENERAL_CURVEBALLS] {
			let mut excluded: Vec<&str> = Vec::new();
			for step in 0..pool.len() {
				let picked = pick_curveball_from_slice(pool, &excluded, step as u64 + 11);
				assert!(!excluded.contains(&picked.id));
				excluded.push(picked.id);
			}
			let wrapped = pick_curveball_from_slice(pool, &excluded, 42);
			assert_eq!(wrapped.id, pool[(42u64 % pool.len() as u64) as usize].id);
		}

		let fallback = pick_curveball_from_slice(&[], &[], 0);
		assert_eq!(fallback.id, GENERAL_CURVEBALLS[0].id);
	}

	#[test]
	fn should_auto_trigger_curveball_respects_midpoint_and_guards() {
		for target_turns in [0u8, 1, 2] {
			for completed in 0..=4 {
				assert!(!should_auto_trigger_curveball(completed, target_turns, false));
				assert!(!should_auto_trigger_curveball(completed, target_turns, true));
			}
		}

		for &(target_turns, expected_trigger) in &[(3u8, 1usize), (5, 2), (8, 4)] {
			for completed in 0..=(target_turns as usize + 1) {
				assert_eq!(
					should_auto_trigger_curveball(completed, target_turns, false),
					completed == expected_trigger,
					"target_turns={target_turns}, completed={completed}"
				);
				assert!(
					!should_auto_trigger_curveball(completed, target_turns, true),
					"already_triggered=true must never trigger (target_turns={target_turns}, completed={completed})"
				);
			}
		}
	}
}
