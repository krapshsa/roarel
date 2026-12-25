use crate::config::UiLocale;
use crate::learning::{LocalizedText, WorkedExample};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeetCodeDifficulty {
	Easy,
	Medium,
	Hard,
}

impl LeetCodeDifficulty {
	pub const ALL: [Self; 3] = [Self::Easy, Self::Medium, Self::Hard];

	pub fn slug(self) -> &'static str {
		match self {
			Self::Easy => "easy",
			Self::Medium => "medium",
			Self::Hard => "hard",
		}
	}

	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::Easy, UiLocale::ZhTw) => "簡單",
			(Self::Easy, UiLocale::ZhCn) => "简单",
			(Self::Easy, UiLocale::En) => "Easy",
			(Self::Medium, UiLocale::ZhTw) => "中等",
			(Self::Medium, UiLocale::ZhCn) => "中等",
			(Self::Medium, UiLocale::En) => "Medium",
			(Self::Hard, UiLocale::ZhTw) => "困難",
			(Self::Hard, UiLocale::ZhCn) => "困难",
			(Self::Hard, UiLocale::En) => "Hard",
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeetCodePattern {
	ArrayHash,
	TwoPointers,
	SlidingWindow,
	Stack,
	BinarySearch,
	LinkedList,
	TreeGraph,
	Heap,
	DynamicProgramming,
	Design,
}

impl LeetCodePattern {
	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::ArrayHash, UiLocale::ZhTw) => "陣列與雜湊",
			(Self::ArrayHash, UiLocale::ZhCn) => "数组与哈希",
			(Self::ArrayHash, UiLocale::En) => "Array & Hash",
			(Self::TwoPointers, UiLocale::ZhTw) => "雙指標",
			(Self::TwoPointers, UiLocale::ZhCn) => "双指针",
			(Self::TwoPointers, UiLocale::En) => "Two Pointers",
			(Self::SlidingWindow, UiLocale::ZhTw) => "滑動視窗",
			(Self::SlidingWindow, UiLocale::ZhCn) => "滑动窗口",
			(Self::SlidingWindow, UiLocale::En) => "Sliding Window",
			(Self::Stack, UiLocale::ZhTw) => "堆疊",
			(Self::Stack, UiLocale::ZhCn) => "栈",
			(Self::Stack, UiLocale::En) => "Stack",
			(Self::BinarySearch, UiLocale::ZhTw) => "二分搜尋",
			(Self::BinarySearch, UiLocale::ZhCn) => "二分查找",
			(Self::BinarySearch, UiLocale::En) => "Binary Search",
			(Self::LinkedList, UiLocale::ZhTw) => "鏈結串列",
			(Self::LinkedList, UiLocale::ZhCn) => "链表",
			(Self::LinkedList, UiLocale::En) => "Linked List",
			(Self::TreeGraph, UiLocale::ZhTw) => "樹與圖",
			(Self::TreeGraph, UiLocale::ZhCn) => "树与图",
			(Self::TreeGraph, UiLocale::En) => "Tree & Graph",
			(Self::Heap, UiLocale::ZhTw) => "堆積",
			(Self::Heap, UiLocale::ZhCn) => "堆",
			(Self::Heap, UiLocale::En) => "Heap",
			(Self::DynamicProgramming, UiLocale::ZhTw) => "動態規劃",
			(Self::DynamicProgramming, UiLocale::ZhCn) => "动态规划",
			(Self::DynamicProgramming, UiLocale::En) => "Dynamic Programming",
			(Self::Design, UiLocale::ZhTw) => "資料結構設計",
			(Self::Design, UiLocale::ZhCn) => "数据结构设计",
			(Self::Design, UiLocale::En) => "Design",
		}
	}

	fn examples(self) -> &'static [WorkedExample] {
		match self {
			Self::ArrayHash => ARRAY_HASH_EXAMPLES,
			Self::TwoPointers => TWO_POINTERS_EXAMPLES,
			Self::SlidingWindow => SLIDING_WINDOW_EXAMPLES,
			Self::Stack => STACK_EXAMPLES,
			Self::BinarySearch => BINARY_SEARCH_EXAMPLES,
			Self::LinkedList => LINKED_LIST_EXAMPLES,
			Self::TreeGraph => TREE_GRAPH_EXAMPLES,
			Self::Heap => HEAP_EXAMPLES,
			Self::DynamicProgramming => DP_EXAMPLES,
			Self::Design => DESIGN_EXAMPLES,
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum LeetCodeInterviewStyle {
	#[default]
	Standard,
	Guided,
	BarRaiser,
}

impl LeetCodeInterviewStyle {
	pub const ALL: [Self; 3] = [Self::Standard, Self::Guided, Self::BarRaiser];

	pub fn slug(self) -> &'static str {
		match self {
			Self::Standard => "standard",
			Self::Guided => "guided",
			Self::BarRaiser => "bar_raiser",
		}
	}

	pub fn from_slug(s: &str) -> Self {
		match s.trim().to_ascii_lowercase().as_str() {
			"guided" | "hint" | "hints" => Self::Guided,
			"bar_raiser" | "bar-raiser" | "barraiser" | "strict" => Self::BarRaiser,
			_ => Self::Standard,
		}
	}

	pub fn label(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::Standard, UiLocale::ZhTw) => "標準面試官",
			(Self::Standard, UiLocale::ZhCn) => "标准面试官",
			(Self::Standard, UiLocale::En) => "Standard",
			(Self::Guided, UiLocale::ZhTw) => "引導提示",
			(Self::Guided, UiLocale::ZhCn) => "引导提示",
			(Self::Guided, UiLocale::En) => "Guided",
			(Self::BarRaiser, UiLocale::ZhTw) => "高壓 Bar Raiser",
			(Self::BarRaiser, UiLocale::ZhCn) => "高压 Bar Raiser",
			(Self::BarRaiser, UiLocale::En) => "Bar Raiser",
		}
	}

	pub fn description(self, locale: UiLocale) -> &'static str {
		match (self, locale) {
			(Self::Standard, UiLocale::ZhTw) => {
				"模擬真實科技大廠面試節奏，循序追問思路、複雜度與邊界條件"
			}
			(Self::Standard, UiLocale::ZhCn) => {
				"模拟真实科技大厂面试节奏，循序追问思路、复杂度与边界条件"
			}
			(Self::Standard, UiLocale::En) => {
				"Realistic Big Tech whiteboard pacing covering approach, complexity, and edge cases"
			}
			(Self::Guided, UiLocale::ZhTw) => {
				"卡關時給出蘇格拉底式提示，引導你推導最佳解並自然用英文表達"
			}
			(Self::Guided, UiLocale::ZhCn) => {
				"卡壳时给出苏格拉底式提示，引导你推导最优解并自然用英文表达"
			}
			(Self::Guided, UiLocale::En) => {
				"Supportive Socratic hints when you stall while building spoken technical fluency"
			}
			(Self::BarRaiser, UiLocale::ZhTw) => {
				"高標準深度追問，嚴格檢視空間最佳化、極端邊界與擴展方案"
			}
			(Self::BarRaiser, UiLocale::ZhCn) => {
				"高标准深度追问，严格审视空间优化、极端边界与扩展方案"
			}
			(Self::BarRaiser, UiLocale::En) => {
				"High-bar probing on optimal trade-offs, corner cases, and production scaling"
			}
		}
	}

	pub fn prompt_directive(self) -> &'static str {
		match self {
			Self::Standard => {
				"Conduct a balanced, realistic FAANG-style technical interview. Stay calm, concise, and collaborative. Let the candidate drive the approach, give a small nudge only if they stall, and probe time and space complexity plus edge cases once they outline an algorithm."
			}
			Self::Guided => {
				"Act as a supportive senior engineer running a guided mock technical interview. When the candidate hesitates or chooses a suboptimal path, offer one short Socratic question pointing toward the key invariant or data structure without spoiling the solution."
			}
			Self::BarRaiser => {
				"Act as a rigorous Bar Raiser interviewer. Stay respectful but demanding: challenge hand-waving immediately, insist on exact time and space trade-offs, test hidden assumptions with sharp edge cases, and ask a scale or concurrency follow-up once the core algorithm is solid."
			}
		}
	}
}

pub const LEETCODE_INTERVIEW_STAGES: &[LocalizedText] = &[
	LocalizedText {
		zh_tw: "1. 釐清限制與邊界",
		zh_cn: "1. 厘清限制与边界",
		en: "1. Clarify Constraints",
	},
	LocalizedText {
		zh_tw: "2. 暴力解到最佳化",
		zh_cn: "2. 暴力解到最优解",
		en: "2. Approach & Trade-offs",
	},
	LocalizedText {
		zh_tw: "3. 時間與空間複雜度",
		zh_cn: "3. 时间与空间复杂度",
		en: "3. Time & Space Big-O",
	},
	LocalizedText {
		zh_tw: "4. 邊界演練與進階追問",
		zh_cn: "4. 边界演练与进阶追问",
		en: "4. Dry Run & Follow-up",
	},
];

const ARRAY_HASH_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "trade space for time",
		example_sentence: "I can trade space for time by storing seen values in a hash map.",
		meaning: LocalizedText {
			zh_tw: "以空間換取時間（降低時間複雜度）",
			zh_cn: "以空间换取时间（降低时间复杂度）",
			en: "use extra memory to speed up runtime",
		},
	},
	WorkedExample {
		phrase: "in a single pass",
		example_sentence: "We can check the complement and populate the map in a single pass.",
		meaning: LocalizedText {
			zh_tw: "單次遍歷完成計算",
			zh_cn: "单次遍历完成计算",
			en: "complete the computation while scanning the input once",
		},
	},
	WorkedExample {
		phrase: "constant-time lookup",
		example_sentence: "A hash table gives us average constant-time lookup for each prefix value.",
		meaning: LocalizedText {
			zh_tw: "常數時間查詢（O(1)）",
			zh_cn: "常数时间查询（O(1)）",
			en: "O of one average access time",
		},
	},
];

const TWO_POINTERS_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "converge from both ends",
		example_sentence: "After sorting the array, two pointers converge from both ends toward the target sum.",
		meaning: LocalizedText {
			zh_tw: "從左右兩端向中間收斂",
			zh_cn: "从左右两端向中间收敛",
			en: "move left and right pointers inward until they meet",
		},
	},
	WorkedExample {
		phrase: "skip duplicate elements",
		example_sentence: "Once we record a valid triplet, we advance the pointers to skip duplicate elements.",
		meaning: LocalizedText {
			zh_tw: "跳過重複元素以避免重複結果",
			zh_cn: "跳过重复元素以避免重复结果",
			en: "advance past repeated values to avoid duplicate answers",
		},
	},
	WorkedExample {
		phrase: "in-place without extra space",
		example_sentence: "Tracking left and right maximums lets us solve this in-place without extra space.",
		meaning: LocalizedText {
			zh_tw: "原地計算且不額外配置空間",
			zh_cn: "原地计算且不额外分配空间",
			en: "compute the result using only constant auxiliary memory",
		},
	},
];

const SLIDING_WINDOW_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "expand and shrink the window",
		example_sentence: "We expand the right boundary to include characters and shrink the left boundary once it becomes valid.",
		meaning: LocalizedText {
			zh_tw: "依條件擴展右邊界並收縮左邊界",
			zh_cn: "按条件扩展右边界并收缩左边界",
			en: "grow the right pointer and contract the left pointer to maintain validity",
		},
	},
	WorkedExample {
		phrase: "maintain a frequency map",
		example_sentence: "I will maintain a frequency map of characters currently inside the window.",
		meaning: LocalizedText {
			zh_tw: "維護視窗內字元出現次數表",
			zh_cn: "维护窗口内字符频次表",
			en: "track element counts within the active window",
		},
	},
	WorkedExample {
		phrase: "restore the invariant",
		example_sentence: "Whenever a duplicate enters, we move the left pointer forward to restore the invariant.",
		meaning: LocalizedText {
			zh_tw: "重新滿足演算法的不變量條件",
			zh_cn: "重新满足算法的不变量条件",
			en: "re-establish the required property of the window",
		},
	},
];

const STACK_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "monotonic decreasing stack",
		example_sentence: "I can use a monotonic decreasing stack of indices to wait for a warmer day.",
		meaning: LocalizedText {
			zh_tw: "單調遞減堆疊",
			zh_cn: "单调递减栈",
			en: "a stack whose stored values stay sorted in decreasing order",
		},
	},
	WorkedExample {
		phrase: "last-in, first-out order",
		example_sentence: "Because brackets close in last-in, first-out order, a stack is the natural fit.",
		meaning: LocalizedText {
			zh_tw: "後進先出順序（LIFO）",
			zh_cn: "后进先出顺序（LIFO）",
			en: "the most recently pushed item is matched and removed first",
		},
	},
	WorkedExample {
		phrase: "pop unresolved entries",
		example_sentence: "When a higher temperature arrives, we pop unresolved entries and record the index gap.",
		meaning: LocalizedText {
			zh_tw: "彈出尚未結算的項目",
			zh_cn: "弹出尚未结算的条目",
			en: "remove pending items from the stack once their answer is found",
		},
	},
];

const BINARY_SEARCH_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "cut the search space in half",
		example_sentence: "Each comparison lets us cut the search space in half for logarithmic runtime.",
		meaning: LocalizedText {
			zh_tw: "每次比較將搜尋範圍減半",
			zh_cn: "每次比较将搜索区间减半",
			en: "discard half of the remaining candidates on every step",
		},
	},
	WorkedExample {
		phrase: "identify the sorted half",
		example_sentence: "At every midpoint, we first identify the sorted half and check whether the target falls inside it.",
		meaning: LocalizedText {
			zh_tw: "判斷哪一半區間維持有序",
			zh_cn: "判断哪一半区间保持有序",
			en: "determine which side of the midpoint remains monotonically ordered",
		},
	},
	WorkedExample {
		phrase: "tighten the search boundary",
		example_sentence: "If the target is outside that range, we tighten the search boundary to the other side.",
		meaning: LocalizedText {
			zh_tw: "收緊二分搜尋的上下界",
			zh_cn: "收紧二分查找的上下界",
			en: "narrow the low or high pointer to exclude impossible indices",
		},
	},
];

const LINKED_LIST_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "rewire the next pointer",
		example_sentence: "Before we rewire the next pointer backward, we save the rest of the list.",
		meaning: LocalizedText {
			zh_tw: "重新指向 next 指標",
			zh_cn: "重新连接 next 指针",
			en: "update a node's next reference to point to a different node",
		},
	},
	WorkedExample {
		phrase: "preserve the remaining sublist",
		example_sentence: "A temporary pointer preserves the remaining sublist so we never drop nodes.",
		meaning: LocalizedText {
			zh_tw: "保留剩餘尚未處理的子串列",
			zh_cn: "保留剩余尚未处理的子链表",
			en: "keep a reference to the unvisited tail before mutating links",
		},
	},
	WorkedExample {
		phrase: "dummy sentinel node",
		example_sentence: "Adding a dummy sentinel node simplifies head updates and removes special cases.",
		meaning: LocalizedText {
			zh_tw: "虛擬哨兵節點（簡化頭節點邊界處理）",
			zh_cn: "虚拟哨兵节点（简化头节点边界处理）",
			en: "a placeholder node placed before the head to unify edge cases",
		},
	},
];

const TREE_GRAPH_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "level-order traversal",
		example_sentence: "Breadth-first search runs a level-order traversal so the first hit guarantees the shortest path.",
		meaning: LocalizedText {
			zh_tw: "層序遍歷（BFS 逐層擴展）",
			zh_cn: "层序遍历（BFS 逐层扩展）",
			en: "visit nodes layer by layer in order of distance from the start",
		},
	},
	WorkedExample {
		phrase: "mark nodes as visited",
		example_sentence: "We mark nodes as visited when enqueuing them to prevent duplicate work.",
		meaning: LocalizedText {
			zh_tw: "將節點標記為已拜訪",
			zh_cn: "将节点标记为已访问",
			en: "record seen nodes so traversal does not loop infinitely",
		},
	},
	WorkedExample {
		phrase: "detect a cycle",
		example_sentence: "Using topological sort with in-degrees lets us detect a cycle in linear time.",
		meaning: LocalizedText {
			zh_tw: "偵測圖中是否存在環",
			zh_cn: "检测图中是否存在环",
			en: "determine whether a directed dependency path loops back on itself",
		},
	},
];

const HEAP_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "maintain a min-heap of size k",
		example_sentence: "We maintain a min-heap of size k so the root always holds the kth largest value.",
		meaning: LocalizedText {
			zh_tw: "維護大小為 k 的最小堆積",
			zh_cn: "维护大小为 k 的小顶堆",
			en: "keep a bounded priority queue storing the top k candidates",
		},
	},
	WorkedExample {
		phrase: "pop the smallest frontier",
		example_sentence: "At each step we pop the smallest frontier node and push its successor into the heap.",
		meaning: LocalizedText {
			zh_tw: "彈出目前最小的前緣節點",
			zh_cn: "弹出当前最小的前沿节点",
			en: "extract the minimum head element among active streams",
		},
	},
	WorkedExample {
		phrase: "logarithmic insertion cost",
		example_sentence: "Each heap push and pop pays a logarithmic insertion cost relative to the heap size.",
		meaning: LocalizedText {
			zh_tw: "對數等級的插入成本（O(log k)）",
			zh_cn: "对数级别的插入开销（O(log k)）",
			en: "O of log k runtime per priority queue update",
		},
	},
];

const DP_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "overlapping subproblems",
		example_sentence: "Because recursion recomputes overlapping subproblems, memoization turns exponential time into polynomial time.",
		meaning: LocalizedText {
			zh_tw: "重疊子問題（適合記憶化或 DP）",
			zh_cn: "重叠子问题（适合记忆化或 DP）",
			en: "the same smaller states are solved repeatedly during recursion",
		},
	},
	WorkedExample {
		phrase: "state transition",
		example_sentence: "My state transition takes the minimum coin count across all valid denominations.",
		meaning: LocalizedText {
			zh_tw: "狀態轉移方程",
			zh_cn: "状态转移方程",
			en: "the recurrence rule that computes a state from smaller states",
		},
	},
	WorkedExample {
		phrase: "compress space to a rolling variable",
		example_sentence: "Since each index only depends on the previous one, we can compress space to a rolling variable.",
		meaning: LocalizedText {
			zh_tw: "將空間壓縮為滾動變數",
			zh_cn: "将空间压缩为滚动变量",
			en: "replace a full DP table with constant or single-row storage",
		},
	},
];

const DESIGN_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "amortized constant time",
		example_sentence: "Combining a hash map with a doubly linked list gives both operations amortized constant time.",
		meaning: LocalizedText {
			zh_tw: "攤銷常數時間複雜度",
			zh_cn: "均摊常数时间复杂度",
			en: "O of one runtime on average across a sequence of operations",
		},
	},
	WorkedExample {
		phrase: "evict the least recently used",
		example_sentence: "When the cache exceeds capacity, we evict the least recently used node from the tail.",
		meaning: LocalizedText {
			zh_tw: "淘汰最久未使用的項目",
			zh_cn: "淘汰最久未使用的条目",
			en: "remove the stalest entry when storage is full",
		},
	},
	WorkedExample {
		phrase: "keep two structures in sync",
		example_sentence: "The trickiest bug is forgetting to keep two structures in sync during eviction.",
		meaning: LocalizedText {
			zh_tw: "讓兩個資料結構維持同步一致",
			zh_cn: "让两个数据结构保持同步一致",
			en: "update both backing containers together so invariants never drift",
		},
	},
];

const CUSTOM_GENERAL_EXAMPLES: &[WorkedExample] = &[
	WorkedExample {
		phrase: "clarify the input constraints",
		example_sentence: "Before writing code, I would like to clarify the input constraints and expected bounds.",
		meaning: LocalizedText {
			zh_tw: "先釐清輸入限制與規模上限",
			zh_cn: "先厘清输入限制与规模上限",
			en: "confirm input sizes, value ranges, and assumptions first",
		},
	},
	WorkedExample {
		phrase: "start with a brute-force baseline",
		example_sentence: "Let me start with a brute-force baseline, then see which repeated work we can eliminate.",
		meaning: LocalizedText {
			zh_tw: "先從暴力基準解出發再逐步最佳化",
			zh_cn: "先从暴力基准解出发再逐步优化",
			en: "outline a simple working approach before optimizing",
		},
	},
	WorkedExample {
		phrase: "walk through an edge case",
		example_sentence: "Let me walk through an edge case with an empty input and duplicate values to verify correctness.",
		meaning: LocalizedText {
			zh_tw: "逐步演練邊界測試案例",
			zh_cn: "逐步演练边界测试用例",
			en: "trace the algorithm step by step on a tricky boundary input",
		},
	},
];

#[derive(Debug, Clone, Copy)]
pub struct LeetCodeProblemSpec {
	pub number: u16,
	pub title: &'static str,
	pub difficulty: LeetCodeDifficulty,
	pub pattern: LeetCodePattern,
	pub spoken_statement: &'static str,
	pub starter_question: &'static str,
	pub interviewer_probes: &'static str,
	pub examples: &'static [WorkedExample],
}

pub const CURATED_LEETCODE_PROBLEMS: &[LeetCodeProblemSpec] = &[
	LeetCodeProblemSpec {
		number: 1,
		title: "Two Sum",
		difficulty: LeetCodeDifficulty::Easy,
		pattern: LeetCodePattern::ArrayHash,
		spoken_statement: "Given an integer array and a target integer, return the indices of the two distinct elements that add up to the target. You may assume exactly one valid pair exists.",
		starter_question: "Let's start with Two Sum. You're given an array of integers and a target, and you need the two indices that sum to the target. What clarifying questions would you ask first, and how would you approach it?",
		interviewer_probes: "Baseline: O(n^2) nested loops. Optimal: single-pass hash map storing value to index in O(n) time and O(n) space. Edge cases: negative numbers, duplicate values like target equals twice one element, avoiding reusing the same index. Follow-up: what if the array is already sorted or we need all unique pairs?",
		examples: ARRAY_HASH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 3,
		title: "Longest Substring Without Repeating Characters",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::SlidingWindow,
		spoken_statement: "Given a string, find the length of the longest contiguous substring that contains no repeated characters.",
		starter_question: "Let's look at Longest Substring Without Repeating Characters. Given an arbitrary string, we want the length of the longest substring with all unique characters. How would you clarify the character set and start designing a solution?",
		interviewer_probes: "Baseline: O(n^2) or O(n^3) checking all substrings. Optimal: sliding window with hash map of last seen index or frequency set in O(n) time and O(min(n, alphabet)) space. Edge cases: empty string, all identical characters, moving left pointer only forward with max(left, prev + 1), Unicode vs ASCII. Follow-up: return the substring itself or allow at most k distinct characters.",
		examples: SLIDING_WINDOW_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 15,
		title: "3Sum",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::TwoPointers,
		spoken_statement: "Given an integer array, return all unique triplets of values at distinct indices that sum to zero, with no duplicate triplets in the output.",
		starter_question: "Next up is 3Sum. Given an unsorted integer array, we want every unique triplet that adds up to zero. How would you avoid duplicate triplets and structure your algorithm?",
		interviewer_probes: "Baseline: O(n^3) loops plus deduplication set. Optimal: sort in O(n log n), fix first index, run two pointers in O(n^2) total time and O(1) extra space excluding sort and output. Edge cases: fewer than three elements, all zeros, skipping duplicate anchors and duplicate left/right values, early exit when anchor > 0. Follow-up: generalize to k-Sum or solve without sorting.",
		examples: TWO_POINTERS_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 20,
		title: "Valid Parentheses",
		difficulty: LeetCodeDifficulty::Easy,
		pattern: LeetCodePattern::Stack,
		spoken_statement: "Given a string containing round, square, and curly brackets, determine whether every opening bracket is closed by the same type in the correct order.",
		starter_question: "Let's walk through Valid Parentheses. Given a string of parentheses, square brackets, and curly braces, how would you verify that the nesting is completely valid?",
		interviewer_probes: "Optimal: stack mapping closing to opening brackets in O(n) time and O(n) space. Edge cases: odd length, empty string, starting with a closing bracket, unclosed openings left on the stack at the end. Follow-up: what if there is only one bracket type (O(1) space counter) or we must handle a huge stream?",
		examples: STACK_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 23,
		title: "Merge k Sorted Lists",
		difficulty: LeetCodeDifficulty::Hard,
		pattern: LeetCodePattern::Heap,
		spoken_statement: "Given an array of k individually sorted singly linked lists, merge all of them into one sorted linked list and return its head.",
		starter_question: "Let's tackle Merge k Sorted Lists. You have k sorted linked lists and need to combine them into a single sorted list. What approaches come to mind, and how do their complexities compare?",
		interviewer_probes: "Baseline: merge one by one in O(N * k) or collect and sort all values in O(N log N). Optimal: min-heap of size k giving O(N log k) time and O(k) space, or divide-and-conquer pairwise merge giving O(N log k) time and O(1) iterative space. Edge cases: k equals zero, empty lists mixed in, duplicate values, single list. Follow-up: merging sorted streams on disk that do not fit in memory.",
		examples: HEAP_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 33,
		title: "Search in Rotated Sorted Array",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::BinarySearch,
		spoken_statement: "Given an integer array of distinct values sorted in ascending order and then rotated at an unknown pivot, return the index of a target value in logarithmic time, or minus one if absent.",
		starter_question: "Let's work on Search in Rotated Sorted Array. The array has distinct ascending values rotated at some unknown pivot, and we want logarithmic search time. How can you decide which half to discard at each step?",
		interviewer_probes: "Baseline: O(n) linear scan. Optimal: single-pass modified binary search in O(log n) time and O(1) space by checking whether left..mid or mid..right is sorted and whether target lies in that sorted range. Edge cases: unrotated array, single element, two elements, target at pivot or endpoints, strict vs inclusive boundary checks. Follow-up: what changes if duplicates are allowed (LeetCode 81, worst-case O(n))?",
		examples: BINARY_SEARCH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 42,
		title: "Trapping Rain Water",
		difficulty: LeetCodeDifficulty::Hard,
		pattern: LeetCodePattern::TwoPointers,
		spoken_statement: "Given an array of non-negative integers representing an elevation map where each bar has width one, compute how much total water can be trapped after raining.",
		starter_question: "Let's dive into Trapping Rain Water. Given bar heights across an elevation map, we want the total units of water trapped between the bars. How would you build from an intuitive formula to an optimal solution?",
		interviewer_probes: "Core invariant: water at index i is min(max_left, max_right) minus height[i]. Baseline: O(n^2) scanning left/right max per index, then O(n) time and O(n) space prefix/suffix arrays. Optimal: two pointers tracking left_max and right_max in O(n) time and O(1) space, advancing the smaller side. Edge cases: fewer than three bars, strictly monotonic heights, flat plateaus, zeros. Follow-up: monotonic stack alternative or 2D trapping rain water.",
		examples: TWO_POINTERS_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 53,
		title: "Maximum Subarray",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::DynamicProgramming,
		spoken_statement: "Given an integer array that may include negative numbers, find the contiguous non-empty subarray with the largest possible sum and return that sum.",
		starter_question: "Let's discuss Maximum Subarray. Given an array of positive and negative integers, we want the largest sum of any contiguous non-empty subarray. How would you reason through the optimal approach?",
		interviewer_probes: "Baseline: O(n^2) subarray sums. Optimal: Kadane's algorithm maintaining best sum ending at i, current = max(nums[i], current + nums[i]), in O(n) time and O(1) space. Edge cases: all negative numbers (must not reset answer to zero), single element, integer overflow on large sums. Follow-up: return the start and end indices or solve with O(n log n) divide and conquer.",
		examples: DP_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 56,
		title: "Merge Intervals",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::ArrayHash,
		spoken_statement: "Given a collection of start-and-end intervals, merge all overlapping intervals and return an array of non-overlapping intervals covering the same ranges.",
		starter_question: "Let's look at Merge Intervals. You're given a list of intervals that may arrive in any order, and you need to merge any that overlap. What assumptions would you clarify first, and how would you solve it?",
		interviewer_probes: "Optimal: sort by start time in O(n log n), then sweep once merging whenever next.start <= current.end by updating current.end = max(current.end, next.end). Space: O(n) for output (or O(log n) sort stack). Edge cases: touching boundaries like [1,4] and [4,5], fully nested intervals like [1,10] and [2,3], empty or single interval, unsorted input. Follow-up: dynamic stream of incoming intervals using a balanced BST or interval tree.",
		examples: ARRAY_HASH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 76,
		title: "Minimum Window Substring",
		difficulty: LeetCodeDifficulty::Hard,
		pattern: LeetCodePattern::SlidingWindow,
		spoken_statement: "Given two strings s and t, return the shortest contiguous substring of s that contains every character of t including duplicate counts, or an empty string if none exists.",
		starter_question: "Let's tackle Minimum Window Substring. Given strings s and t, we want the shortest window in s that covers every character of t with the required multiplicity. How would you track window validity in linear time?",
		interviewer_probes: "Baseline: O(n^2) scanning windows. Optimal: sliding window with target frequency table and a formed/missing counter so validity check is O(1), giving O(|s| + |t|) time and O(alphabet) space. Edge cases: t longer than s, duplicate characters in t, case sensitivity, no valid window exists, exact match. Follow-up: optimize by filtering s to only characters appearing in t when s is very sparse.",
		examples: SLIDING_WINDOW_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 121,
		title: "Best Time to Buy and Sell Stock",
		difficulty: LeetCodeDifficulty::Easy,
		pattern: LeetCodePattern::SlidingWindow,
		spoken_statement: "Given an array of daily stock prices, choose one day to buy and a later day to sell to maximize profit, returning zero if no profit is possible.",
		starter_question: "Let's practice Best Time to Buy and Sell Stock. Given daily stock prices, you can buy once and sell on a later day. How would you find the maximum possible profit in a single pass?",
		interviewer_probes: "Baseline: O(n^2) checking all buy/sell pairs. Optimal: single pass tracking minimum price seen so far and best profit in O(n) time and O(1) space. Edge cases: strictly decreasing prices returning zero, single day, empty array, duplicate prices. Follow-up: multiple transactions allowed, transaction cooldown, or at most k transactions.",
		examples: SLIDING_WINDOW_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 127,
		title: "Word Ladder",
		difficulty: LeetCodeDifficulty::Hard,
		pattern: LeetCodePattern::TreeGraph,
		spoken_statement: "Given a start word, an end word, and a dictionary of equal-length words, find the length of the shortest transformation sequence changing one letter at a time where every intermediate word is in the dictionary.",
		starter_question: "Let's work through Word Ladder. We want the shortest single-letter transformation chain from a start word to an end word using a dictionary. How would you model this problem and build neighbor transitions efficiently?",
		interviewer_probes: "Model as unweighted shortest-path graph problem solved by BFS. Optimal: precompute wildcard pattern buckets or try 26 letter substitutions per position, giving O(N * L^2) or O(N * L * 26) time and O(N * L) space. Edge cases: end word missing from dictionary (immediate 0), start word not in dictionary, disconnected graph, marking visited immediately on enqueue. Follow-up: bidirectional BFS expanding the smaller frontier to slash branching factor.",
		examples: TREE_GRAPH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 139,
		title: "Word Break",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::DynamicProgramming,
		spoken_statement: "Given a string and a dictionary of words, determine whether the string can be segmented into a sequence of one or more dictionary words, where dictionary words may be reused.",
		starter_question: "Let's discuss Word Break. Given a target string and a word dictionary, we want to know if the string can be split cleanly into valid dictionary words. How would you define the subproblems and avoid exponential backtracking?",
		interviewer_probes: "Baseline: brute-force recursion O(2^n). Optimal: 1D DP where dp[i] means prefix s[0..i] is segmentable, checking valid split points j using a hash set or Trie, giving O(n * L^2) or O(n * L) with Trie where L is max word length, and O(n + dict) space. Edge cases: empty string, word reuse allowed, overlapping prefixes like 'cars' with ['car','ca','rs'], bounding j by max word length. Follow-up: return all valid sentences (Word Break II).",
		examples: DP_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 146,
		title: "LRU Cache",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::Design,
		spoken_statement: "Design a Least Recently Used cache with fixed capacity that supports get and put in average constant time, evicting the least recently accessed key whenever inserting exceeds capacity.",
		starter_question: "Let's design an LRU Cache. We need fixed capacity with both get and put running in average constant time, evicting the least recently used entry when full. What data structures would you pair together and why?",
		interviewer_probes: "Optimal: hash map from key to node reference paired with a doubly linked list using dummy head and tail sentinels for O(1) get, put, move-to-front, and tail eviction, with O(capacity) space. Edge cases: updating an existing key refreshes recency without evicting, capacity of one, get on missing key returns -1, storing key inside node so tail eviction can delete from hash map. Follow-up: thread safety under high read concurrency (sharded locks or read-biased eviction).",
		examples: DESIGN_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 200,
		title: "Number of Islands",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::TreeGraph,
		spoken_statement: "Given a two-dimensional grid of land and water cells, count the total number of separate islands formed by horizontally or vertically connected land cells.",
		starter_question: "Let's solve Number of Islands. Given a 2D grid of ones for land and zeros for water, how would you count all four-directionally connected islands, and what trade-offs do DFS and BFS have here?",
		interviewer_probes: "Optimal: grid traversal with DFS or BFS marking visited land cells, O(m * n) time and O(m * n) worst-case recursion/queue space (O(min(m, n)) for BFS queue). Clarify: can we mutate the input grid in place or must we keep a separate visited array, and are diagonals connected? Edge cases: empty grid, all water, all land (deep DFS stack overflow risk). Follow-up: dynamic land additions with Union-Find (Number of Islands II) or huge grid streaming row by row.",
		examples: TREE_GRAPH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 206,
		title: "Reverse Linked List",
		difficulty: LeetCodeDifficulty::Easy,
		pattern: LeetCodePattern::LinkedList,
		spoken_statement: "Given the head of a singly linked list, reverse the direction of all links and return the new head of the reversed list.",
		starter_question: "Let's warm up with Reverse Linked List. Given the head of a singly linked list, how would you reverse it iteratively in place, and how does that compare to a recursive version?",
		interviewer_probes: "Optimal iterative: three pointers prev, curr, next_node in O(n) time and O(1) space. Recursive alternative: O(n) time and O(n) call stack space. Edge cases: empty list, single node, two nodes, avoiding creating a cycle on the original head. Follow-up: reverse only between positions left and right, or reverse nodes in k-group.",
		examples: LINKED_LIST_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 207,
		title: "Course Schedule",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::TreeGraph,
		spoken_statement: "Given a total number of courses and a list of prerequisite pairs, determine whether it is possible to finish all courses without hitting a circular dependency.",
		starter_question: "Let's tackle Course Schedule. Given n courses and prerequisite pairs, we want to know whether you can finish every course. How would you model the prerequisites as a graph and check for impossibility?",
		interviewer_probes: "Model as directed graph cycle detection. Optimal: Kahn's BFS topological sort using adjacency list and in-degree array, or 3-color DFS (unvisited, visiting, visited), both in O(V + E) time and O(V + E) space. Edge cases: no prerequisites, self-loop [a, a], disconnected components, duplicate prerequisite edges. Follow-up: return a valid course ordering (Course Schedule II) or parallel semesters with minimum time.",
		examples: TREE_GRAPH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 215,
		title: "Kth Largest Element in an Array",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::Heap,
		spoken_statement: "Given an unsorted integer array and an integer k, return the kth largest element in sorted order, not necessarily the kth distinct element.",
		starter_question: "Let's discuss Kth Largest Element in an Array. Given an unsorted array and k, we want the kth largest value without necessarily sorting everything. What approaches would you compare?",
		interviewer_probes: "Baseline: full sort in O(n log n). Better: min-heap of size k in O(n log k) time and O(k) space (great when k is small or data is streaming). Optimal average: Quickselect with random pivot in O(n) average time and O(1) space (O(n^2) worst case, mitigate with 3-way partition for heavy duplicates). Edge cases: duplicates, k = 1, k = n, negative values. Follow-up: distributed top-k across multiple machines.",
		examples: HEAP_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 236,
		title: "Lowest Common Ancestor of a Binary Tree",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::TreeGraph,
		spoken_statement: "Given the root of a binary tree and two distinct nodes p and q in the tree, find their lowest common ancestor, where a node is allowed to be a descendant of itself.",
		starter_question: "Let's work on Lowest Common Ancestor of a Binary Tree. Note this is a general binary tree, not a BST. Given root, p, and q, how would you locate their lowest common ancestor in one traversal?",
		interviewer_probes: "Optimal: post-order DFS returning p, q, or the split node where both left and right subtrees return non-null, in O(n) time and O(h) recursion stack space. Clarify: are p and q guaranteed to exist in the tree, and are values unique? Edge cases: p is an ancestor of q, skewed tree depth O(n), missing node if guarantee is dropped. Follow-up: what if nodes have parent pointers, or we handle thousands of LCA queries on a static tree?",
		examples: TREE_GRAPH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 238,
		title: "Product of Array Except Self",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::ArrayHash,
		spoken_statement: "Given an integer array, return an output array where each position holds the product of every other element, running in linear time without using division.",
		starter_question: "Let's try Product of Array Except Self. For every index, we want the product of all other elements in linear time, and you cannot use division. How would you build that up cleanly?",
		interviewer_probes: "Explain why division fails cleanly on zeros. Optimal: prefix product pass into the output array, then right-to-left suffix running product multiplying into output, giving O(n) time and O(1) extra space excluding output array. Edge cases: one zero (only zero's slot is non-zero), two or more zeros (all zeros), negative numbers, length two. Follow-up: handle overflow using 64-bit accumulators or modular arithmetic.",
		examples: ARRAY_HASH_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 295,
		title: "Find Median from Data Stream",
		difficulty: LeetCodeDifficulty::Hard,
		pattern: LeetCodePattern::Design,
		spoken_statement: "Design a data structure that accepts a continuous stream of integers via addNum and returns the current median via findMedian efficiently.",
		starter_question: "Let's design Find Median from Data Stream. Numbers keep arriving via addNum and callers ask for findMedian at any time. What data structures give fast inserts and instant median queries?",
		interviewer_probes: "Baseline: sorted array O(n) insert and O(1) median. Optimal: two heaps, a max-heap for the lower half and a min-heap for the upper half, kept balanced within size difference one; addNum is O(log n), findMedian is O(1), space O(n). Edge cases: odd vs even counts, negative numbers, duplicates, single element. Follow-up: if all integers are in 0..100 use a frequency bucket array; if 99 percent are in 0..100 combine buckets with outlier structures.",
		examples: DESIGN_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 322,
		title: "Coin Change",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::DynamicProgramming,
		spoken_statement: "Given an array of coin denominations and a target amount, return the fewest number of coins needed to make up that amount with unlimited supply of each coin, or minus one if impossible.",
		starter_question: "Let's work through Coin Change. Given coin denominations and a target amount, we want the minimum number of coins to reach the amount. Why doesn't a greedy strategy always work, and how would you formulate dynamic programming instead?",
		interviewer_probes: "Counterexample to greedy: coins [1, 3, 4], amount 6 (greedy gives 4+1+1 = 3, optimal is 3+3 = 2). Optimal: bottom-up 1D DP where dp[a] = min(dp[a], 1 + dp[a - c]), initialized to amount + 1 with dp[0] = 0, running in O(amount * num_coins) time and O(amount) space. Edge cases: amount equals 0 (return 0), impossible amount (return -1), coin larger than amount. Follow-up: count total combinations (Coin Change II) or reconstruct the actual coins used.",
		examples: DP_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 739,
		title: "Daily Temperatures",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::Stack,
		spoken_statement: "Given an array of daily temperatures, return an array telling how many days you must wait after each day to see a strictly warmer temperature, or zero if no warmer day comes.",
		starter_question: "Let's look at Daily Temperatures. For each day in a temperature array, we want to know how many days until a strictly warmer day. How can you beat the quadratic brute-force scan?",
		interviewer_probes: "Baseline: O(n^2) scanning forward per day. Optimal: monotonic decreasing stack storing day indices; when today is warmer than stack top, pop and write i - top, giving O(n) amortized time and O(n) space. Edge cases: strictly decreasing temperatures (all zeros), equal temperatures do not count as warmer, single day. Follow-up: backward jump scan using the answer array for O(1) extra space.",
		examples: STACK_EXAMPLES,
	},
	LeetCodeProblemSpec {
		number: 994,
		title: "Rotting Oranges",
		difficulty: LeetCodeDifficulty::Medium,
		pattern: LeetCodePattern::TreeGraph,
		spoken_statement: "Given a grid of empty cells, fresh oranges, and rotten oranges where every minute each rotten orange infects its four-directional fresh neighbors, return the minimum minutes until no fresh orange remains, or minus one if impossible.",
		starter_question: "Let's solve Rotting Oranges. Each minute, every rotten orange turns adjacent fresh oranges rotten simultaneously. How would you simulate this cleanly to get the minimum elapsed minutes?",
		interviewer_probes: "Optimal: multi-source BFS starting with all initially rotten oranges enqueued at minute zero while counting initial fresh oranges; process level by level and decrement fresh count on infection, O(m * n) time and O(m * n) space. Edge cases: zero fresh oranges initially (return 0 immediately), isolated fresh orange unreachable (return -1), multiple simultaneous rotten sources, no rotten oranges at all. Follow-up: weighted spread times per cell using Dijkstra.",
		examples: TREE_GRAPH_EXAMPLES,
	},
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedLeetCodeProblem {
	pub number: Option<u16>,
	pub title: String,
	pub difficulty: Option<LeetCodeDifficulty>,
	pub pattern: Option<LeetCodePattern>,
	pub spoken_statement: String,
	pub starter_question: String,
	pub interviewer_probes: String,
	pub is_curated: bool,
	pub curated_index: Option<usize>,
}

impl ResolvedLeetCodeProblem {
	pub fn display_label(&self) -> String {
		match self.number {
			Some(num) => {
				let default_num_title = format!("LeetCode #{num}");
				let bare_num_title = format!("#{num}");
				let trimmed = self.title.trim();
				if trimmed.is_empty()
					|| trimmed.eq_ignore_ascii_case(&default_num_title)
					|| trimmed.eq_ignore_ascii_case(&bare_num_title)
				{
					bare_num_title
				} else {
					format!("#{num} {trimmed}")
				}
			}
			None => self.title.clone(),
		}
	}

	pub fn examples(&self) -> &'static [WorkedExample] {
		if let Some(spec) = self
			.curated_index
			.and_then(|idx| CURATED_LEETCODE_PROBLEMS.get(idx))
		{
			return spec.examples;
		}
		if let Some(pattern) = self.pattern {
			return pattern.examples();
		}
		CUSTOM_GENERAL_EXAMPLES
	}
}

pub fn default_leetcode_problem() -> ResolvedLeetCodeProblem {
	let (index, spec) = find_curated_by_number(146).expect("curated problem #146 must exist");
	problem_from_spec(spec, index)
}

pub fn find_curated_by_number(number: u16) -> Option<(usize, &'static LeetCodeProblemSpec)> {
	CURATED_LEETCODE_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.number == number)
}

pub fn problem_from_spec(
	spec: &'static LeetCodeProblemSpec,
	index: usize,
) -> ResolvedLeetCodeProblem {
	ResolvedLeetCodeProblem {
		number: Some(spec.number),
		title: spec.title.to_string(),
		difficulty: Some(spec.difficulty),
		pattern: Some(spec.pattern),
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

fn strip_leetcode_prefixes(raw: &str) -> &str {
	let mut current = raw.trim();
	loop {
		let next = if let Some(rest) = strip_word_prefix(current, "leetcode") {
			strip_leading_separators(rest)
		} else if let Some(rest) = strip_word_prefix(current, "lc") {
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

fn extract_leading_number(input: &str) -> (Option<u16>, &str) {
	let digit_len = input.bytes().take_while(|b| b.is_ascii_digit()).count();
	if digit_len == 0 {
		return (None, input);
	}
	let (digits, rest) = input.split_at(digit_len);
	if rest.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) {
		return (None, input);
	}
	match digits.parse::<u16>() {
		Ok(num) if num > 0 => (Some(num), strip_leading_separators(rest).trim()),
		_ => (None, input),
	}
}

fn find_curated_by_title(query: &str) -> Option<(usize, &'static LeetCodeProblemSpec)> {
	let query_lower = query.trim().to_ascii_lowercase();
	if query_lower.is_empty() {
		return None;
	}
	if let Some(found) = CURATED_LEETCODE_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.title.eq_ignore_ascii_case(&query_lower))
	{
		return Some(found);
	}
	if let Some(found) = CURATED_LEETCODE_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.title.to_ascii_lowercase().starts_with(&query_lower))
	{
		return Some(found);
	}
	if query_lower.len() >= 3 {
		return CURATED_LEETCODE_PROBLEMS
			.iter()
			.enumerate()
			.find(|(_, spec)| spec.title.to_ascii_lowercase().contains(&query_lower));
	}
	None
}

fn build_custom_problem(number: Option<u16>, title_text: &str) -> ResolvedLeetCodeProblem {
	let clean_title = title_text.trim();
	match (number, clean_title.is_empty()) {
		(Some(num), true) => ResolvedLeetCodeProblem {
			number: Some(num),
			title: format!("LeetCode #{num}"),
			difficulty: None,
			pattern: None,
			spoken_statement: format!(
				"Today we are working on LeetCode problem {num}. Start by restating the problem in your own words and confirming the key input constraints."
			),
			starter_question: format!(
				"Let's tackle LeetCode problem {num}. Before diving into code, how would you summarize the problem and what clarifying questions would you ask about the inputs and edge cases?"
			),
			interviewer_probes: format!(
				"Problem: LeetCode #{num}. Confirm the candidate recalls the requirements and clarifies input bounds and constraints. Guide them from a brute-force baseline to the optimal data structure and algorithm, require clear spoken time and space Big-O complexity, test edge cases such as empty inputs, duplicates, or extreme sizes, and finish with a brief dry run plus one scaling or space-optimization follow-up."
			),
			is_curated: false,
			curated_index: None,
		},
		(Some(num), false) => ResolvedLeetCodeProblem {
			number: Some(num),
			title: clean_title.to_string(),
			difficulty: None,
			pattern: None,
			spoken_statement: format!(
				"Today we are solving LeetCode {num}, {clean_title}. Walk through the requirements, constraints, and target complexity before diving into details."
			),
			starter_question: format!(
				"Let's work through LeetCode {num}, {clean_title}. Before jumping into an algorithm, what clarifying questions do you have about the input constraints and edge cases?"
			),
			interviewer_probes: format!(
				"Problem: LeetCode #{num} {clean_title}. Check clarifying questions on input size, value ranges, and edge cases; push from a straightforward brute-force idea to the optimal data structure and algorithm; require explicit time and space Big-O trade-offs; walk through a small dry run including a tricky boundary case; close with a harder constraint or scaling follow-up."
			),
			is_curated: false,
			curated_index: None,
		},
		(None, _) => ResolvedLeetCodeProblem {
			number: None,
			title: clean_title.to_string(),
			difficulty: None,
			pattern: None,
			spoken_statement: format!(
				"Today's technical interview prompt is {clean_title}. Clarify the requirements and constraints first, then walk through your approach step by step."
			),
			starter_question: format!(
				"Let's work on {clean_title}. Before designing the solution, what clarifying questions would you ask about the requirements, scale, and edge cases?"
			),
			interviewer_probes: format!(
				"Custom technical interview prompt: {clean_title}. Verify the candidate clarifies functional requirements, input bounds, and edge cases; compare a simple baseline against an optimal data structure or architecture; probe explicit time and space Big-O trade-offs; dry-run a concrete example and failure or boundary case; finish with a scaling, concurrency, or memory-optimization follow-up."
			),
			is_curated: false,
			curated_index: None,
		},
	}
}

pub fn resolve_leetcode_input(raw: &str) -> ResolvedLeetCodeProblem {
	let cleaned = strip_leetcode_prefixes(raw);
	if cleaned.is_empty() {
		return default_leetcode_problem();
	}
	if let Some((idx, spec)) = CURATED_LEETCODE_PROBLEMS
		.iter()
		.enumerate()
		.find(|(_, spec)| spec.title.eq_ignore_ascii_case(cleaned))
	{
		return problem_from_spec(spec, idx);
	}
	let (number, remainder) = extract_leading_number(cleaned);
	if let Some(num) = number {
		if let Some((idx, spec)) = find_curated_by_number(num) {
			return problem_from_spec(spec, idx);
		}
		return build_custom_problem(Some(num), remainder);
	}
	if let Some((idx, spec)) = find_curated_by_title(remainder) {
		return problem_from_spec(spec, idx);
	}
	build_custom_problem(None, remainder)
}

fn mix_seed(mut x: u64) -> u64 {
	x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
	x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
	x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
	x ^ (x >> 31)
}

pub fn pick_random_curated(
	current_number: Option<u16>,
	difficulty_filter: Option<LeetCodeDifficulty>,
	seed: u64,
) -> (usize, &'static LeetCodeProblemSpec) {
	let mut candidates: Vec<(usize, &'static LeetCodeProblemSpec)> = CURATED_LEETCODE_PROBLEMS
		.iter()
		.enumerate()
		.filter(|(_, spec)| {
			difficulty_filter.is_none_or(|diff| spec.difficulty == diff)
		})
		.collect();
	if candidates.is_empty() {
		candidates = CURATED_LEETCODE_PROBLEMS.iter().enumerate().collect();
	}
	if let Some(curr) = current_number.filter(|_| candidates.len() > 1) {
		let filtered: Vec<(usize, &'static LeetCodeProblemSpec)> = candidates
			.iter()
			.copied()
			.filter(|(_, spec)| spec.number != curr)
			.collect();
		if !filtered.is_empty() {
			candidates = filtered;
		}
	}
	let idx = (mix_seed(seed) as usize) % candidates.len();
	candidates[idx]
}

pub fn build_leetcode_interviewer_directive(
	problem: &ResolvedLeetCodeProblem,
	style: LeetCodeInterviewStyle,
) -> String {
	let meta = match (problem.difficulty, problem.pattern) {
		(Some(diff), Some(pat)) => format!(
			" ({}, {})",
			diff.label(UiLocale::En),
			pat.label(UiLocale::En)
		),
		_ => String::new(),
	};
	format!(
		"Role: Senior Software Engineer conducting a live spoken English technical interview.\n\
Problem: {label}{meta}.\n\
Spoken statement: {statement}\n\
Interview style ({style_label}): {style_directive}\n\
Progression across turns: 1) Clarify constraints and edge cases, 2) Move from brute force to the optimal approach and trade-offs, 3) Confirm exact time and space complexity, 4) Walk through a quick dry run and ask one follow-up twist.\n\
Technical checkpoints: {probes}\n\
Spoken TTS rules: Respond in plain, natural spoken English only. Never output markdown, code fences, bullet lists, backticks, or LaTeX. Pronounce Big-O naturally in words such as O of n log n or O of one. Ask one focused question per turn, give Socratic hints without spoiling the full solution, and keep replies concise so the candidate does most of the talking.",
		label = problem.display_label(),
		meta = meta,
		statement = problem.spoken_statement,
		style_label = style.label(UiLocale::En),
		style_directive = style.prompt_directive(),
		probes = problem.interviewer_probes,
	)
}

pub fn build_leetcode_scenario_tag(
	problem: &ResolvedLeetCodeProblem,
	style: LeetCodeInterviewStyle,
) -> String {
	match (problem.is_curated, problem.number) {
		(true, Some(num)) => format!(
			"[leetcode:{}|{}] LeetCode #{} {}",
			num,
			style.slug(),
			num,
			problem.title
		),
		_ => format!(
			"[leetcode:custom|{}] LeetCode {}",
			style.slug(),
			problem.display_label()
		),
	}
}

pub fn parse_leetcode_scenario_tag(
	scenario: &str,
) -> Option<(ResolvedLeetCodeProblem, LeetCodeInterviewStyle)> {
	let trimmed = scenario.trim();
	if trimmed.is_empty() {
		return None;
	}
	let prefix = "[leetcode:";
	if trimmed
		.get(..prefix.len())
		.is_some_and(|head| head.eq_ignore_ascii_case(prefix))
	{
		let close_idx = trimmed.find(']')?;
		let inner = &trimmed[prefix.len()..close_idx];
		let remainder = trimmed[close_idx + 1..].trim();
		let (key, style_slug) = match inner.split_once('|') {
			Some((k, s)) => (k.trim(), Some(s.trim())),
			None => (inner.trim(), None),
		};
		let style = style_slug
			.map(LeetCodeInterviewStyle::from_slug)
			.unwrap_or_default();
		let problem = if key.eq_ignore_ascii_case("custom") {
			if remainder.is_empty() {
				default_leetcode_problem()
			} else {
				resolve_leetcode_input(remainder)
			}
		} else if let Ok(num) = key.parse::<u16>() {
			if let Some((idx, spec)) = find_curated_by_number(num) {
				problem_from_spec(spec, idx)
			} else if !remainder.is_empty() {
				resolve_leetcode_input(remainder)
			} else {
				resolve_leetcode_input(&num.to_string())
			}
		} else if !remainder.is_empty() {
			resolve_leetcode_input(remainder)
		} else {
			resolve_leetcode_input(key)
		};
		return Some((problem, style));
	}
	if trimmed.to_ascii_lowercase().contains("leetcode") {
		return Some((
			resolve_leetcode_input(trimmed),
			LeetCodeInterviewStyle::Standard,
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
		assert_eq!(CURATED_LEETCODE_PROBLEMS.len(), 24);
		let mut seen_numbers = HashSet::new();
		for spec in CURATED_LEETCODE_PROBLEMS {
			assert!(
				seen_numbers.insert(spec.number),
				"duplicate problem number {}",
				spec.number
			);
			assert!(!spec.title.trim().is_empty());
			assert!(!spec.spoken_statement.trim().is_empty());
			assert!(!spec.starter_question.trim().is_empty());
			assert!(!spec.interviewer_probes.trim().is_empty());
			assert_eq!(spec.examples.len(), 3);
			assert!(!spec.spoken_statement.contains("```"));
			assert!(!spec.spoken_statement.contains('`'));
			assert!(!spec.starter_question.contains("```"));
			assert!(!spec.starter_question.contains('`'));
			for ex in spec.examples {
				assert!(!ex.phrase.trim().is_empty());
				assert!(!ex.example_sentence.trim().is_empty());
				for locale in UiLocale::ALL {
					assert!(!ex.meaning.get(locale).trim().is_empty());
				}
			}
		}
		assert_eq!(LEETCODE_INTERVIEW_STAGES.len(), 4);
		for stage in LEETCODE_INTERVIEW_STAGES {
			for locale in UiLocale::ALL {
				assert!(!stage.get(locale).trim().is_empty());
			}
		}
	}

	#[test]
	fn resolves_curated_and_custom_inputs() {
		let empty = resolve_leetcode_input("   ");
		assert_eq!(empty.number, Some(146));
		assert_eq!(empty.title, "LRU Cache");
		assert!(empty.is_curated);

		for raw in ["146", "#146", "LC 146", "lru"] {
			let resolved = resolve_leetcode_input(raw);
			assert_eq!(resolved.number, Some(146), "failed on input {raw}");
			assert_eq!(resolved.title, "LRU Cache");
			assert_eq!(resolved.display_label(), "#146 LRU Cache");
			assert!(resolved.is_curated);
			assert!(resolved.curated_index.is_some());
			assert_eq!(resolved.examples().len(), 3);
		}

		let islands = resolve_leetcode_input("leetcode 200 number of islands");
		assert_eq!(islands.number, Some(200));
		assert_eq!(islands.title, "Number of Islands");
		assert!(islands.is_curated);

		let rain = resolve_leetcode_input("trapping rain");
		assert_eq!(rain.number, Some(42));
		assert_eq!(rain.title, "Trapping Rain Water");
		assert!(rain.is_curated);

		let three_sum = resolve_leetcode_input("3Sum");
		assert_eq!(three_sum.number, Some(15));
		assert_eq!(three_sum.title, "3Sum");
		assert!(three_sum.is_curated);

		let custom_num_title = resolve_leetcode_input("560 Subarray Sum Equals K");
		assert_eq!(custom_num_title.number, Some(560));
		assert_eq!(custom_num_title.title, "Subarray Sum Equals K");
		assert_eq!(custom_num_title.display_label(), "#560 Subarray Sum Equals K");
		assert!(!custom_num_title.is_curated);
		assert!(custom_num_title.curated_index.is_none());
		assert_eq!(custom_num_title.examples().len(), 3);

		let custom_num_only = resolve_leetcode_input("#41");
		assert_eq!(custom_num_only.number, Some(41));
		assert_eq!(custom_num_only.title, "LeetCode #41");
		assert_eq!(custom_num_only.display_label(), "#41");
		assert!(!custom_num_only.is_curated);

		let custom_prompt = resolve_leetcode_input("Design a distributed rate limiter");
		assert_eq!(custom_prompt.number, None);
		assert_eq!(custom_prompt.title, "Design a distributed rate limiter");
		assert_eq!(custom_prompt.display_label(), "Design a distributed rate limiter");
		assert!(!custom_prompt.is_curated);
	}

	#[test]
	fn pick_random_curated_respects_filter_and_avoids_repeat() {
		for difficulty in LeetCodeDifficulty::ALL {
			let (_, first) = pick_random_curated(None, Some(difficulty), 7);
			assert_eq!(first.difficulty, difficulty);
			for seed in 0..32 {
				let (idx, next) = pick_random_curated(Some(first.number), Some(difficulty), seed);
				assert_eq!(CURATED_LEETCODE_PROBLEMS[idx].number, next.number);
				assert_eq!(next.difficulty, difficulty);
				assert_ne!(next.number, first.number);
			}
		}

		for seed in 0..32 {
			let (_, picked) = pick_random_curated(Some(146), None, seed);
			assert_ne!(picked.number, 146);
		}
	}

	#[test]
	fn scenario_tags_round_trip_for_curated_and_custom_across_styles() {
		let curated = resolve_leetcode_input("146");
		let custom_num_title = resolve_leetcode_input("560 Subarray Sum Equals K");
		let custom_num_only = resolve_leetcode_input("#41");
		let custom_prompt = resolve_leetcode_input("Design a distributed rate limiter");

		for style in LeetCodeInterviewStyle::ALL {
			let curated_tag = build_leetcode_scenario_tag(&curated, style);
			assert_eq!(
				curated_tag,
				format!("[leetcode:146|{}] LeetCode #146 LRU Cache", style.slug())
			);
			let (parsed, parsed_style) =
				parse_leetcode_scenario_tag(&curated_tag).expect("curated tag must parse");
			assert_eq!(parsed, curated);
			assert_eq!(parsed_style, style);

			for custom in [&custom_num_title, &custom_num_only, &custom_prompt] {
				let tag = build_leetcode_scenario_tag(custom, style);
				assert!(tag.starts_with(&format!("[leetcode:custom|{}] LeetCode ", style.slug())));
				let (parsed, parsed_style) =
					parse_leetcode_scenario_tag(&tag).expect("custom tag must parse");
				assert_eq!(&parsed, custom);
				assert_eq!(parsed_style, style);
			}
		}

		let (plain_problem, plain_style) =
			parse_leetcode_scenario_tag("leetcode").expect("plain leetcode string must parse");
		assert_eq!(plain_problem, default_leetcode_problem());
		assert_eq!(plain_style, LeetCodeInterviewStyle::Standard);

		assert!(parse_leetcode_scenario_tag("Workplace Small Talk").is_none());
		assert!(parse_leetcode_scenario_tag("日常寒暄").is_none());
		assert!(parse_leetcode_scenario_tag("").is_none());

		let unicode_custom = resolve_leetcode_input("雙指標與滑動視窗");
		assert_eq!(unicode_custom.number, None);
		assert_eq!(unicode_custom.title, "雙指標與滑動視窗");
		assert!(!unicode_custom.is_curated);
	}

	#[test]
	fn interviewer_directive_contains_problem_style_and_tts_rules() {
		let problem = default_leetcode_problem();
		let directive =
			build_leetcode_interviewer_directive(&problem, LeetCodeInterviewStyle::BarRaiser);
		assert!(directive.contains("#146 LRU Cache"));
		assert!(directive.contains("Bar Raiser"));
		assert!(directive.contains("O of n log n"));
		assert!(directive.contains("Never output markdown"));
	}
}
