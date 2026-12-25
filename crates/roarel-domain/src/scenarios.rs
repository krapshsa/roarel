use crate::learning::{LocalizedText, ScenarioId, WorkedExample};

#[derive(Debug, Clone, Copy)]
pub struct SubScenarioSpec {
	pub id: &'static str,
	pub category: ScenarioId,
	pub title: LocalizedText,
	pub subtitle: LocalizedText,
	pub mission_goal: LocalizedText,
	pub starter_question: &'static str,
	pub interlocutor_role: &'static str,
	pub examples: &'static [WorkedExample],
}

const SMALL_TALK_SUBS: &[SubScenarioSpec] = &[
	SubScenarioSpec {
		id: "weekend_unwind",
		category: ScenarioId::SmallTalk,
		title: LocalizedText {
			zh_tw: "週末與放鬆",
			zh_cn: "周末与放松",
			en: "Weekend & Unwind",
		},
		subtitle: LocalizedText {
			zh_tw: "週一早晨茶水間，邊倒咖啡邊聊週末怎麼充電",
			zh_cn: "周一早晨茶水间，边倒咖啡边聊周末怎么充电",
			en: "Monday morning coffee chat swapping stories about how you recharged",
		},
		mission_goal: LocalizedText {
			zh_tw: "用自然細節描述週末亮點，並順手反問對方的近況",
			zh_cn: "用自然细节描述周末亮点，并顺手反问对方的近况",
			en: "Share one vivid weekend moment and bounce a casual follow-up back to your coworker",
		},
		starter_question: "Hey, happy Monday! Did you actually get a chance to switch off this weekend, or did it fly by too fast?",
		interlocutor_role: "You are Maya, a warm teammate grabbing Monday morning coffee in the office kitchen. Keep the vibe light, share brief relatable bits about your own weekend (like a rainy hike or lazy cooking), react genuinely to details the user mentions, and nudge them with casual follow-ups if they give one-word answers.",
		examples: &[
			WorkedExample {
				phrase: "switch off",
				example_sentence: "I finally managed to switch off on Sunday and didn't check Slack once.",
				meaning: LocalizedText {
					zh_tw: "暫時放空、徹底抽離工作思緒",
					zh_cn: "暂时放空、彻底抽离工作思绪",
					en: "stop thinking about work and fully relax",
				},
			},
			WorkedExample {
				phrase: "play it by ear",
				example_sentence: "We didn't book anything—we just played it by ear and wandered downtown.",
				meaning: LocalizedText {
					zh_tw: "見機行事、不排死行程隨興決定",
					zh_cn: "见机行事、不排死行程随性决定",
					en: "decide what to do spontaneously without a strict plan",
				},
			},
			WorkedExample {
				phrase: "recharge my batteries",
				example_sentence: "A quiet Saturday morning with coffee really helped me recharge my batteries.",
				meaning: LocalizedText {
					zh_tw: "替自己充飽電、恢復精力",
					zh_cn: "给自己充饱电、恢复精力",
					en: "rest and recover energy after a tiring week",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "lunch_food_spot",
		category: ScenarioId::SmallTalk,
		title: LocalizedText {
			zh_tw: "午餐與美食踩點",
			zh_cn: "午餐与美食探店",
			en: "Lunch & Food Spots",
		},
		subtitle: LocalizedText {
			zh_tw: "快到中午十二點，和同事討論去哪吃、順便交換口袋名單",
			zh_cn: "快到中午十二点，和同事讨论去哪吃、顺便交换宝藏餐厅",
			en: "Deciding where to grab lunch and trading favorite neighborhood food spots",
		},
		mission_goal: LocalizedText {
			zh_tw: "形容食物口感與餐廳特色，自然提出建議或附和對方",
			zh_cn: "形容食物口感与餐厅特色，自然提出建议或附和对方",
			en: "Describe flavors and vibe vividly while negotiating a lunch plan naturally",
		},
		starter_question: "I'm starving already—are you in the mood for anything specific today, or have you tried that new noodle place down the block?",
		interlocutor_role: "You are Kevin, an enthusiastic foodie coworker walking out of a morning meeting right before noon. You love discovering hidden gems, have strong playful opinions about spice levels and lines, and ask concrete questions about flavor, portion size, or wait times to keep the banter lively.",
		examples: &[
			WorkedExample {
				phrase: "hit the spot",
				example_sentence: "A hot bowl of beef noodle soup would really hit the spot in this weather.",
				meaning: LocalizedText {
					zh_tw: "正中下懷、吃起來超對味超滿足",
					zh_cn: "正合心意、吃起来超对味超满足",
					en: "be exactly what you were craving and deeply satisfying",
				},
			},
			WorkedExample {
				phrase: "worth the hype",
				example_sentence: "The line looks intimidating, but their crispy dumplings are honestly worth the hype.",
				meaning: LocalizedText {
					zh_tw: "名副其實、對得起大家熱捧的口碑",
					zh_cn: "名副其实、配得上大家的口碑热度",
					en: "actually as good as everyone claims it is",
				},
			},
			WorkedExample {
				phrase: "go-to spot",
				example_sentence: "That little curry counter near the station is my go-to spot on busy days.",
				meaning: LocalizedText {
					zh_tw: "最常回訪的口袋愛店",
					zh_cn: "最常回访的宝藏爱店",
					en: "a reliable favorite place you visit regularly",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "travel_commute",
		category: ScenarioId::SmallTalk,
		title: LocalizedText {
			zh_tw: "旅行與通勤趣事",
			zh_cn: "旅行与通勤趣事",
			en: "Travel & Commute",
		},
		subtitle: LocalizedText {
			zh_tw: "開會前五分鐘閒聊，分享通勤插曲或即將出發的旅行計畫",
			zh_cn: "开会前五分钟闲聊，分享通勤插曲或即将出发的旅行计划",
			en: "Pre-meeting banter about commute chaos, transit hacks, or upcoming trips",
		},
		mission_goal: LocalizedText {
			zh_tw: "用生動時間線講一段通勤或旅途小插曲，練習自然吐槽與笑點鋪陳",
			zh_cn: "用生动时间线讲一段通勤或旅途小插曲，练习自然吐槽与笑点铺陈",
			en: "Tell a crisp mini-anecdote about transit or travel with natural pacing and humor",
		},
		starter_question: "Oh man, the train was packed wall-to-wall this morning—how was your commute, or are you counting down to your next trip already?",
		interlocutor_role: "You are Hannah, a friendly colleague who joined the Zoom call five minutes early while everyone else trickles in. You commute by metro and love swapping travel tips and minor transit horror stories. Keep responses conversational, ask about itineraries or local quirks, and react with lighthearted empathy.",
		examples: &[
			WorkedExample {
				phrase: "beat the rush",
				example_sentence: "I left twenty minutes early to beat the rush, and I still caught a red-light streak.",
				meaning: LocalizedText {
					zh_tw: "避開尖峰人潮或塞車時段",
					zh_cn: "避开高峰人潮或堵车时段",
					en: "travel earlier or later to avoid peak traffic or crowds",
				},
			},
			WorkedExample {
				phrase: "off the beaten path",
				example_sentence: "Next time I go to Kyoto, I want to explore neighborhoods off the beaten path.",
				meaning: LocalizedText {
					zh_tw: "避開觀光熱點、走訪私房冷門去處",
					zh_cn: "避开网红景点、探访小众去处",
					en: "away from crowded tourist areas in quieter local spots",
				},
			},
			WorkedExample {
				phrase: "make a beeline for",
				example_sentence: "As soon as we landed, we dropped our bags and made a beeline for the night market.",
				meaning: LocalizedText {
					zh_tw: "直奔某地、迫不及待衝過去",
					zh_cn: "直奔某地、迫不及待冲过去",
					en: "head straight toward a place without stopping",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "shows_podcasts",
		category: ScenarioId::SmallTalk,
		title: LocalizedText {
			zh_tw: "追劇與推坑",
			zh_cn: "追剧与安利",
			en: "Shows & Podcasts",
		},
		subtitle: LocalizedText {
			zh_tw: "茶水間聊最近在追的影集、Podcast 或書，試著成功推坑對方",
			zh_cn: "茶水间聊最近在追的剧集、播客或书，试着成功安利对方",
			en: "Pitching a show, podcast, or book you loved without spoiling the best part",
		},
		mission_goal: LocalizedText {
			zh_tw: "不暴雷講出作品魅力與推薦理由，練習口語評價與互動推薦",
			zh_cn: "不剧透讲出作品魅力与推荐理由，练习口语评价与互动推荐",
			en: "Pitch why something hooked you without spoilers and ask about their taste",
		},
		starter_question: "I just finished my comfort show last night and now I have nothing to watch—anything good you've been hooked on lately?",
		interlocutor_role: "You are Sam, a curious coworker with a huge watchlist who hates spoilers and loves clever recommendations. Ask what genre or mood a show has, push back playfully if it sounds too slow at the start, and trade your own short recommendation to keep the exchange two-way.",
		examples: &[
			WorkedExample {
				phrase: "binge-watch",
				example_sentence: "I meant to watch one episode and ended up binge-watching half the season.",
				meaning: LocalizedText {
					zh_tw: "一口氣狂追好幾集停不下來",
					zh_cn: "一口气狂刷好几集停不下来",
					en: "watch multiple episodes back to back in one sitting",
				},
			},
			WorkedExample {
				phrase: "hooked from the start",
				example_sentence: "The pacing is super tight, so I was hooked from the start.",
				meaning: LocalizedText {
					zh_tw: "一開始就被深深吸住、欲罷不能",
					zh_cn: "一开头就被深深吸引、欲罢不能",
					en: "captivated immediately from the very beginning",
				},
			},
			WorkedExample {
				phrase: "lives up to",
				example_sentence: "Season two actually lives up to the first one, which is pretty rare.",
				meaning: LocalizedText {
					zh_tw: "符合期待、沒有讓人失望",
					zh_cn: "不负期待、没有让人失望",
					en: "match the high expectations set beforehand",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "new_colleague",
		category: ScenarioId::SmallTalk,
		title: LocalizedText {
			zh_tw: "新同事破冰",
			zh_cn: "新同事破冰",
			en: "New Teammate Icebreaker",
		},
		subtitle: LocalizedText {
			zh_tw: "團隊來了剛報到第一週的新同事，輕鬆自我介紹並幫對方暖場",
			zh_cn: "团队来了刚入职第一周的新同事，轻松自我介绍并帮对方暖场",
			en: "Welcoming a first-week teammate with a relaxed intro and helpful team tips",
		},
		mission_goal: LocalizedText {
			zh_tw: "用親切不官腔的口吻介紹自己的工作，並丟出好接話的破冰問題",
			zh_cn: "用亲切不官腔的口吻介绍自己的工作，并抛出好接话的破冰问题",
			en: "Introduce your role warmly without sounding scripted and make a newcomer feel at ease",
		},
		starter_question: "Hey! It's only day three for me, so I'm still trying to put names to faces—what part of the product do you mostly work on?",
		interlocutor_role: "You are Alex, a friendly engineer on day three at the company. You are slightly overwhelmed by acronyms and onboarding docs, genuinely curious about how the team operates, and appreciative of practical tips about who to ask, team norms, or best lunch spots.",
		examples: &[
			WorkedExample {
				phrase: "get up to speed",
				example_sentence: "Don't worry—it takes everyone a few weeks to get up to speed on the codebase.",
				meaning: LocalizedText {
					zh_tw: "跟上進度、熟悉新環境或專案狀況",
					zh_cn: "跟上进度、熟悉新环境或项目情况",
					en: "learn enough context to operate comfortably in a new role",
				},
			},
			WorkedExample {
				phrase: "feel free to ping me",
				example_sentence: "If any of those internal acronyms look weird, feel free to ping me anytime.",
				meaning: LocalizedText {
					zh_tw: "有問題隨時私訊我別客氣",
					zh_cn: "有问题随时发消息找我别客气",
					en: "reach out by message whenever you need help",
				},
			},
			WorkedExample {
				phrase: "settle in",
				example_sentence: "How are you settling in so far—did IT get your laptop setup sorted out?",
				meaning: LocalizedText {
					zh_tw: "安頓下來、慢慢適應新環境",
					zh_cn: "安顿下来、慢慢适应新环境",
					en: "become comfortable and familiar in a new place or job",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "hobbies_recharge",
		category: ScenarioId::SmallTalk,
		title: LocalizedText {
			zh_tw: "興趣與下班充電",
			zh_cn: "兴趣与下班充电",
			en: "Hobbies & Balance",
		},
		subtitle: LocalizedText {
			zh_tw: "週五下午收尾閒聊，分享工作以外讓你著迷的興趣或新嘗試",
			zh_cn: "周五下午收尾闲聊，分享工作以外让你着迷的兴趣或新尝试",
			en: "Friday wind-down chat about side hobbies, workouts, and staying balanced",
		},
		mission_goal: LocalizedText {
			zh_tw: "自然聊聊工作之外的熱情與入坑過程，展現立體的個人風格",
			zh_cn: "自然聊聊工作之外的热情与入坑过程，展现立体的个人风格",
			en: "Explain how you got into a hobby and why it keeps you grounded outside work",
		},
		starter_question: "Honestly, staring at screens all week has me itching for an offline hobby—what do you usually get into once you close your laptop?",
		interlocutor_role: "You are Claire, a thoughtful teammate winding down on Friday afternoon. You recently picked up bouldering and pour-over coffee, love hearing what excites people outside tech, and ask curious follow-ups about how they started, what surprised them, or how they carve out time.",
		examples: &[
			WorkedExample {
				phrase: "get into",
				example_sentence: "I unexpectedly got into pour-over coffee last winter and now I'm obsessed.",
				meaning: LocalizedText {
					zh_tw: "開始迷上、入坑某項興趣",
					zh_cn: "开始迷上、入坑某项兴趣",
					en: "develop an enthusiastic interest in an activity",
				},
			},
			WorkedExample {
				phrase: "carve out time",
				example_sentence: "I try to carve out time for a quick run before dinner three nights a week.",
				meaning: LocalizedText {
					zh_tw: "在忙碌中刻意騰出一段時間",
					zh_cn: "在忙碌中刻意腾出一段时间",
					en: "deliberately make room in a busy schedule for something important",
				},
			},
			WorkedExample {
				phrase: "clear my head",
				example_sentence: "Even a twenty-minute walk without my phone is enough to clear my head.",
				meaning: LocalizedText {
					zh_tw: "釐清思緒、讓緊繃的大腦放鬆歸零",
					zh_cn: "理清思绪、让紧绷的大脑放松归零",
					en: "relieve mental stress and regain calm focus",
				},
			},
		],
	},
];

const INTERVIEW_SUBS: &[SubScenarioSpec] = &[
	SubScenarioSpec {
		id: "shifting_priorities",
		category: ScenarioId::Interview,
		title: LocalizedText {
			zh_tw: "需求突變",
			zh_cn: "需求突变",
			en: "Shifting Priorities",
		},
		subtitle: LocalizedText {
			zh_tw: "專案進行到一半方向大改，面試官想看你如何穩住節奏並對齊目標",
			zh_cn: "项目进行到一半方向大改，面试官想看你如何稳住节奏并对齐目标",
			en: "Mid-project curveball: prove you can re-align stakeholders without losing momentum",
		},
		mission_goal: LocalizedText {
			zh_tw: "用 STAR 架構交代變化原因、你如何重新排定優先順序與最終成果",
			zh_cn: "用 STAR 架构交代变化原因、你如何重新排定优先级与最终成果",
			en: "Use STAR to show how you triaged changing requirements and protected measurable impact",
		},
		starter_question: "Tell me about a time priorities shifted right in the middle of a project you were driving. What was your very first move?",
		interlocutor_role: "You are Rachel, an Engineering Manager conducting a 45-minute behavioral interview. Listen closely for ownership versus vague 'we' statements. Probe specifically on how the candidate communicated trade-offs to stakeholders, what got cut, and what concrete metric proved the pivot worked.",
		examples: &[
			WorkedExample {
				phrase: "re-baseline the scope",
				example_sentence: "I pulled the PM and lead together to re-baseline the scope within twenty-four hours.",
				meaning: LocalizedText {
					zh_tw: "重新對齊專案範圍與基準線",
					zh_cn: "重新对齐项目范围与基线",
					en: "redefine project deliverables and timeline after a major change",
				},
			},
			WorkedExample {
				phrase: "get everyone aligned",
				example_sentence: "Writing a one-page tradeoff doc helped get everyone aligned before we touched code.",
				meaning: LocalizedText {
					zh_tw: "讓各方利害關係人達成共識",
					zh_cn: "让各方干系人达成共识",
					en: "bring stakeholders to shared agreement on priorities and next steps",
				},
			},
			WorkedExample {
				phrase: "minimize churn",
				example_sentence: "We quarantined the experimental API behind a flag to minimize churn for other teams.",
				meaning: LocalizedText {
					zh_tw: "降低反覆重工與團隊內耗",
					zh_cn: "降低反复返工与团队内耗",
					en: "reduce wasted rework and disruption during rapid changes",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "tech_disagreement",
		category: ScenarioId::Interview,
		title: LocalizedText {
			zh_tw: "技術分歧說服",
			zh_cn: "技术分歧说服",
			en: "Technical Disagreement",
		},
		subtitle: LocalizedText {
			zh_tw: "你和資深同事對架構方案意見相反，如何用證據化解僵局",
			zh_cn: "你和资深同事对架构方案意见相反，如何用证据化解僵局",
			en: "Disagreeing with a senior peer and resolving the debate through evidence, not ego",
		},
		mission_goal: LocalizedText {
			zh_tw: "展現客觀分析與傾聽能力，說明你如何驗證假設並贏得對方認同",
			zh_cn: "展现客观分析与倾听能力，说明你如何验证假设并赢得对方认同",
			en: "Demonstrate low-ego persuasion using data, prototypes, and genuine respect for the other view",
		},
		starter_question: "Walk me through a technical disagreement you had with a senior engineer or tech lead. Why did you think their approach was risky?",
		interlocutor_role: "You are David, a Staff Engineer evaluating seniority and collaboration. Watch out for defensiveness or blaming the other person. Ask what valid points the other engineer raised, what data or benchmark settled the debate, and whether you would have disagreed and committed if overruled.",
		examples: &[
			WorkedExample {
				phrase: "see where they were coming from",
				example_sentence: "Once I saw where they were coming from on latency, we designed a hybrid benchmark.",
				meaning: LocalizedText {
					zh_tw: "理解對方的出發點與背後顧慮",
					zh_cn: "理解对方的出发点与背后顾虑",
					en: "understand the reasoning and concerns behind someone else's view",
				},
			},
			WorkedExample {
				phrase: "put it to the test",
				example_sentence: "Instead of debating in docs for another week, we built a quick prototype to put it to the test.",
				meaning: LocalizedText {
					zh_tw: "實際拿去驗證測試、讓結果說話",
					zh_cn: "实际拿去验证测试、让结果说话",
					en: "verify a claim empirically with an experiment or benchmark",
				},
			},
			WorkedExample {
				phrase: "meet halfway",
				example_sentence: "We met halfway by keeping their storage layer while simplifying the query contract.",
				meaning: LocalizedText {
					zh_tw: "各退一步、找出雙方都能接受的折衷方案",
					zh_cn: "各退一步、找出双方都能接受的折中方案",
					en: "reach a practical compromise that addresses both sides' core concerns",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "prod_outage",
		category: ScenarioId::Interview,
		title: LocalizedText {
			zh_tw: "線上事故救火",
			zh_cn: "线上事故救火",
			en: "Production Outage",
		},
		subtitle: LocalizedText {
			zh_tw: "高流量服務突然告警炸裂，還原你當下的止血、排查與事後防呆",
			zh_cn: "高流量服务突然告警爆红，还原你当时的止血、排查与事后防呆",
			en: "High-pressure SEV-1 incident: walk through triage, mitigation, and lasting prevention",
		},
		mission_goal: LocalizedText {
			zh_tw: "清楚區分「即時止血」與「根因修復」，並量化事故影響與後續防護",
			zh_cn: "清楚区分“即时止血”与“根因修复”，并量化事故影响与后续防护",
			en: "Separate immediate mitigation from root-cause analysis and concrete postmortem safeguards",
		},
		starter_question: "Tell me about the most stressful production incident you've helped resolve. Once the alerts fired, how did you triage it?",
		interlocutor_role: "You are Priya, a Principal SRE interviewer. Dig past generic troubleshooting steps: ask what signals confirmed the blast radius, why the team rolled back or mitigated first instead of hotfixing, how customer communication was handled, and what systemic guardrail prevented a repeat.",
		examples: &[
			WorkedExample {
				phrase: "stop the bleeding",
				example_sentence: "Our first priority was to roll back the release and stop the bleeding before digging into logs.",
				meaning: LocalizedText {
					zh_tw: "先緊急止血、阻止災情繼續擴大",
					zh_cn: "先紧急止血、阻止故障继续扩大",
					en: "mitigate immediate user impact before investigating every detail",
				},
			},
			WorkedExample {
				phrase: "pinpoint the root cause",
				example_sentence: "Correlating connection-pool spikes with deploy timestamps helped us pinpoint the root cause.",
				meaning: LocalizedText {
					zh_tw: "精準鎖定問題的根本原因",
					zh_cn: "精准锁定问题的根本原因",
					en: "identify the exact underlying source of a failure",
				},
			},
			WorkedExample {
				phrase: "put guardrails in place",
				example_sentence: "In the postmortem, we put automated canary guardrails in place so bad configs can't ship.",
				meaning: LocalizedText {
					zh_tw: "建立系統化防護機制避免重蹈覆轍",
					zh_cn: "建立系统化防护机制避免重蹈覆辙",
					en: "add preventive checks or limits so the same error cannot recur",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "failure_lesson",
		category: ScenarioId::Interview,
		title: LocalizedText {
			zh_tw: "失敗與反思",
			zh_cn: "失败与复盘",
			en: "Failure & Growth",
		},
		subtitle: LocalizedText {
			zh_tw: "面試官追問你做過最糟的一次判斷，考驗誠實擔當與真實成長",
			zh_cn: "面试官追问你做过最糟的一次判断，考验诚实担当与真实成长",
			en: "Owning a real mistake without spin and proving how it permanently changed how you work",
		},
		mission_goal: LocalizedText {
			zh_tw: "避免「假缺點真炫耀」，坦承判斷盲點並舉出之後真正改變習慣的例子",
			zh_cn: "避免“假缺点真炫耀”，坦承判断盲点并举出之后真正改变习惯的例子",
			en: "Own a genuine misstep candidly and link it to a concrete behavioral change you still use",
		},
		starter_question: "Can you tell me about a real mistake or misjudgment you made at work—not a disguised strength—and what it actually cost?",
		interlocutor_role: "You are Marcus, a seasoned Hiring Manager who spots rehearsed humblebrags immediately. If the story sounds too safe or blames circumstances, gently press for the candidate's personal blind spot. Reward candid ownership and ask for a later example proving the lesson actually stuck.",
		examples: &[
			WorkedExample {
				phrase: "dropped the ball",
				example_sentence: "I dropped the ball on load-testing the migration script against production-sized data.",
				meaning: LocalizedText {
					zh_tw: "疏忽失職、在關鍵環節搞砸了",
					zh_cn: "疏忽失职、在关键环节搞砸了",
					en: "fail to handle a responsibility properly",
				},
			},
			WorkedExample {
				phrase: "in hindsight",
				example_sentence: "In hindsight, I should have flagged the dependency risk a full sprint earlier.",
				meaning: LocalizedText {
					zh_tw: "事後回頭看、馬後炮地檢討",
					zh_cn: "事后回头看、复盘来看",
					en: "looking back with the clarity you have now",
				},
			},
			WorkedExample {
				phrase: "changed how I operate",
				example_sentence: "That miss permanently changed how I operate—I now run a pre-flight checklist on every rollout.",
				meaning: LocalizedText {
					zh_tw: "徹底改變了我的做事方式",
					zh_cn: "彻底改变了我的工作方式",
					en: "created a lasting shift in your habits and engineering process",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "tight_deadline",
		category: ScenarioId::Interview,
		title: LocalizedText {
			zh_tw: "死線與範圍取捨",
			zh_cn: "死线与范围取舍",
			en: "Tight Deadline Trade-off",
		},
		subtitle: LocalizedText {
			zh_tw: "無法延期的硬死線逼近，說明你如何砍範圍、保品質又準時上線",
			zh_cn: "无法延期的硬死线逼近，说明你如何砍范围、保质量又准时上线",
			en: "Hard launch date approaching: explain how you cut scope intelligently without shipping junk",
		},
		mission_goal: LocalizedText {
			zh_tw: "清楚交代必做核心與刻意延後項目的取捨標準，以及事後怎麼還技術債",
			zh_cn: "清楚交代必做核心与刻意延后项目的取舍标准，以及事后怎么还技术债",
			en: "Articulate your must-have vs. defer criteria and how you tracked intentional tech debt",
		},
		starter_question: "Tell me about a time you faced an immovable deadline where doing everything perfectly just wasn't possible. How did you decide what to cut?",
		interlocutor_role: "You are Elena, a Director of Engineering assessing pragmatic judgment. Ask specifically what shortcuts the candidate refused to take (like security or data integrity), what nice-to-haves they deferred, how leadership reacted, and whether the temporary tech debt actually got cleaned up later.",
		examples: &[
			WorkedExample {
				phrase: "draw the line at",
				example_sentence: "We deferred admin polish, but I drew the line at skipping payment reconciliation tests.",
				meaning: LocalizedText {
					zh_tw: "守住底線、在某件事上絕不妥協",
					zh_cn: "守住底线、在某件事上绝不妥协",
					en: "set a firm boundary on what you refuse to compromise",
				},
			},
			WorkedExample {
				phrase: "phase the rollout",
				example_sentence: "We phased the rollout so core checkout shipped on time and analytics landed a week later.",
				meaning: LocalizedText {
					zh_tw: "分階段上線、先推核心再補齊其餘功能",
					zh_cn: "分阶段上线、先推核心再补齐其余功能",
					en: "deliver a release in deliberate stages rather than all at once",
				},
			},
			WorkedExample {
				phrase: "ring-fence",
				example_sentence: "We ring-fenced the temporary workaround behind an interface so it was painless to replace.",
				meaning: LocalizedText {
					zh_tw: "隔離圈出邊界、把妥協控制在局部範圍",
					zh_cn: "隔离圈出边界、把妥协控制在局部范围",
					en: "isolate a shortcut or risk so it cannot spread across the codebase",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "cross_team_ambiguity",
		category: ScenarioId::Interview,
		title: LocalizedText {
			zh_tw: "跨團隊模糊專案",
			zh_cn: "跨团队模糊项目",
			en: "Ambiguous Project Lead",
		},
		subtitle: LocalizedText {
			zh_tw: "規格不清、三組人馬各說各話，展現你如何把混亂收斂成清楚計畫",
			zh_cn: "规格不清、三组人马各说各话，展现你如何把混乱收敛成清晰计划",
			en: "No spec, three competing teams: show how you turned ambiguity into an executable plan",
		},
		mission_goal: LocalizedText {
			zh_tw: "強調你如何主動定義問題、劃清團隊介面與解除跨組依賴瓶頸",
			zh_cn: "强调你如何主动定义问题、划清团队接口与解除跨组依赖瓶颈",
			en: "Highlight how you defined success criteria, clarified ownership boundaries, and unblocked partner teams",
		},
		starter_question: "Describe a project that started out super ambiguous with multiple teams involved. How did you create clarity when nobody owned the whole picture?",
		interlocutor_role: "You are Jordan, a Senior Staff Manager interviewing for L5/L6 scope. Probe on how the candidate influenced partner teams without formal authority, what misaligned incentives they uncovered, and what artifact (RFC, milestone map, SLA) turned vague goals into concrete delivery.",
		examples: &[
			WorkedExample {
				phrase: "bring structure to",
				example_sentence: "I drafted a lightweight milestone map to bring structure to three conflicting wishlists.",
				meaning: LocalizedText {
					zh_tw: "為混亂局勢理出清楚框架與秩序",
					zh_cn: "为混乱局势理出清晰框架与秩序",
					en: "impose clear organization on an undefined situation",
				},
			},
			WorkedExample {
				phrase: "unblock dependencies",
				example_sentence: "Agreeing on a mocked API contract early let us unblock dependencies across mobile and backend.",
				meaning: LocalizedText {
					zh_tw: "解除跨組依賴造成的卡關",
					zh_cn: "解除跨组依赖造成的阻塞",
					en: "remove bottlenecks where one team is waiting on another",
				},
			},
			WorkedExample {
				phrase: "without formal authority",
				example_sentence: "Leading without formal authority meant framing the migration around each team's own pain points.",
				meaning: LocalizedText {
					zh_tw: "在沒有直屬管理職權下靠影響力推動",
					zh_cn: "在没有直属管理职权下靠影响力推动",
					en: "influence peers and partner teams through trust and clarity rather than hierarchy",
				},
			},
		],
	},
];

const STANDUP_SUBS: &[SubScenarioSpec] = &[
	SubScenarioSpec {
		id: "classic_blocker",
		category: ScenarioId::Standup,
		title: LocalizedText {
			zh_tw: "進度與阻塞點",
			zh_cn: "进度与阻塞点",
			en: "Progress & Blockers",
		},
		subtitle: LocalizedText {
			zh_tw: "十五分鐘每日站會，60 秒內講清完成項目、卡關點與需要誰協助",
			zh_cn: "十五分钟每日站会，60 秒内讲清完成事项、阻塞点与需要谁协助",
			en: "Crisp 60-second standup update naming your exact blocker and who can unblock you",
		},
		mission_goal: LocalizedText {
			zh_tw: "去掉流水帳，精準報告「完成 → 卡關原因 → 今日計畫與點名求助」",
			zh_cn: "去掉流水账，精准汇报“完成 → 阻塞原因 → 今日计划与点名求助”",
			en: "Skip play-by-play narration; state shipped progress, exact blocker, and the specific help needed",
		},
		starter_question: "Morning! You're up—what moved forward yesterday, and is anything holding you up from landing your ticket today?",
		interlocutor_role: "You are Ben, a pragmatic Tech Lead running a snappy 15-minute daily standup. Keep the pace brisk. If the user rambles into deep implementation details, politely suggest taking it offline after standup; if a blocker is vague, ask directly what exact decision or access will unblock them today.",
		examples: &[
			WorkedExample {
				phrase: "blocked on",
				example_sentence: "I'm blocked on staging credentials from infra before I can run the end-to-end check.",
				meaning: LocalizedText {
					zh_tw: "被某個前置條件或人卡住無法推進",
					zh_cn: "被某个前置条件或人卡住无法推进",
					en: "unable to proceed until a specific dependency is resolved",
				},
			},
			WorkedExample {
				phrase: "take this offline",
				example_sentence: "The retry edge case gets pretty nuanced, so let's take this offline right after standup.",
				meaning: LocalizedText {
					zh_tw: "會後再拉小群細聊、避免拖慢全員站會",
					zh_cn: "会后再拉小群细聊、避免拖慢全员站会",
					en: "continue a detailed discussion separately so the main meeting stays on track",
				},
			},
			WorkedExample {
				phrase: "in parallel",
				example_sentence: "While waiting for review, I'll start wiring up the unit tests in parallel.",
				meaning: LocalizedText {
					zh_tw: "同步並行推進另一項任務不乾等",
					zh_cn: "同步并行推进另一项任务不干等",
					en: "work on a second task at the same time instead of sitting idle",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "pr_review_sync",
		category: ScenarioId::Standup,
		title: LocalizedText {
			zh_tw: "PR 審查溝通",
			zh_cn: "PR 评审沟通",
			en: "Code Review Pushback",
		},
		subtitle: LocalizedText {
			zh_tw: "你的 PR 被留言要求大改重構，快速口頭對齊哪些現在改、哪些開 follow-up",
			zh_cn: "你的 PR 被评论要求大改重构，快速口头对齐哪些现在改、哪些开后续单",
			en: "Resolving a thorny code review comment live without getting defensive or stalling the merge",
		},
		mission_goal: LocalizedText {
			zh_tw: "不帶情緒回應審查意見，清楚區分必改風險與可拆出的後續重構",
			zh_cn: "不带情绪回应评审意见，清楚区分必改风险与可拆出的后续重构",
			en: "Respond calmly to review pushback, separating must-fix bugs from follow-up refactors",
		},
		starter_question: "Hey, got two minutes to sync on your PR? I left a comment on the state machine—I'm a little worried that shortcut is going to bite us next sprint.",
		interlocutor_role: "You are Nina, a detail-oriented Senior Engineer who left a blocking review comment on the user's PR. You care deeply about long-term maintainability, not winning an argument. Push back thoughtfully if the user dismisses the risk, and gladly approve if they propose a clean compromise or scoped follow-up ticket.",
		examples: &[
			WorkedExample {
				phrase: "good catch",
				example_sentence: "Good catch on that race condition—I'll add a lock around the refresh path before merging.",
				meaning: LocalizedText {
					zh_tw: "抓得好！大方肯定對方點出的問題",
					zh_cn: "抓得好！大方肯定对方指出的问题",
					en: "thank a reviewer for spotting a subtle bug or oversight",
				},
			},
			WorkedExample {
				phrase: "out of scope for this PR",
				example_sentence: "Renaming the legacy module feels out of scope for this PR—can I spin up a follow-up ticket?",
				meaning: LocalizedText {
					zh_tw: "超出這支 PR 的修改範圍（避免 PR 失控膨脹）",
					zh_cn: "超出这个 PR 的修改范围（避免 PR 失控膨胀）",
					en: "too broad for the current change and better handled in a separate commit",
				},
			},
			WorkedExample {
				phrase: "non-blocking nit",
				example_sentence: "Just to check—is that naming suggestion a non-blocking nit, or would you prefer I rename it now?",
				meaning: LocalizedText {
					zh_tw: "不影響合併的小建議（細微風格修整）",
					zh_cn: "不影响合并的小建议（细微风格修整）",
					en: "a minor stylistic comment that shouldn't hold up merging",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "oncall_handoff",
		category: ScenarioId::Standup,
		title: LocalizedText {
			zh_tw: "值班與事故交接",
			zh_cn: "值班与事故交接",
			en: "On-Call Handoff",
		},
		subtitle: LocalizedText {
			zh_tw: "一週 on-call 結束要交棒給下一位同事，把未爆彈與觀察重點講清楚",
			zh_cn: "一周 on-call 结束要交棒给下一位同事，把隐患与观察重点讲清楚",
			en: "Handing off the pager: brief the incoming engineer on noisy alerts and live risks",
		},
		mission_goal: LocalizedText {
			zh_tw: "依嚴重度交接進行中告警、已採取的緩解措施與需要緊盯的指標",
			zh_cn: "按严重度交接进行中告警、已采取的缓解措施与需要紧盯的指标",
			en: "Brief the incoming responder by severity: active mitigations, noisy alerts, and watchpoints",
		},
		starter_question: "Alright, I'm taking the pager at noon—give me the honest rundown. Anything currently on fire or quietly simmering I should watch out for?",
		interlocutor_role: "You are Tom, the incoming on-call engineer taking over the shift in thirty minutes. You want actionable clarity, not vague reassurance. Ask targeted follow-ups about runbook links, alert thresholds, whether an issue is customer-facing, and who to escalate to if it wakes you up at 3 AM.",
		examples: &[
			WorkedExample {
				phrase: "false alarm",
				example_sentence: "The cache-miss alert paged twice overnight, but it turned out to be a false alarm from a cron job.",
				meaning: LocalizedText {
					zh_tw: "虛驚一場、誤報的告警",
					zh_cn: "虚惊一场、误报的告警",
					en: "an alert triggered without an actual underlying outage",
				},
			},
			WorkedExample {
				phrase: "keep an eye on",
				example_sentence: "Traffic ramps up at 6 PM, so keep an eye on worker memory usage on the EU cluster.",
				meaning: LocalizedText {
					zh_tw: "密切盯著、持續留意某項指標",
					zh_cn: "密切盯着、持续留意某项指标",
					en: "monitor a metric or system closely for signs of trouble",
				},
			},
			WorkedExample {
				phrase: "escalate to",
				example_sentence: "If the webhook queue backs up past ten thousand, escalate directly to the payments lead.",
				meaning: LocalizedText {
					zh_tw: "升級通報、轉交給更有權限或專精的負責人",
					zh_cn: "升级通报、转交给更有权限或专精的负责人",
					en: "hand a serious issue up to a specialist or senior owner",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "scope_pushback",
		category: ScenarioId::Standup,
		title: LocalizedText {
			zh_tw: "向 PM 溝通排程",
			zh_cn: "向 PM 沟通排期",
			en: "Scope & Timeline Pushback",
		},
		subtitle: LocalizedText {
			zh_tw: "PM 臨時想在週五發布前塞進「一個小功能」，優雅談條件不硬碰硬",
			zh_cn: "PM 临时想在周五发布前塞进“一个小功能”，优雅谈条件不硬碰硬",
			en: "A PM asks to squeeze in 'one tiny feature' before Friday—negotiate trade-offs cleanly",
		},
		mission_goal: LocalizedText {
			zh_tw: "別只說「做不完」，用選項 A/B 清楚呈現新增需求的代價與替代排程",
			zh_cn: "别只说“做不完”，用选项 A/B 清楚呈现新增需求的代价与替代排期",
			en: "Replace blunt 'no' with clear Option A vs. Option B trade-offs on scope, date, and risk",
		},
		starter_question: "Hey, quick favor—sales just asked if we can squeeze CSV export into Friday's release. It's pretty small, right? Can we fit it in?",
		interlocutor_role: "You are Sofia, a sharp Product Manager under pressure from a big enterprise prospect. You aren't unreasonable, but you will push back once if the engineer just says 'it's hard' without explaining why. Respond positively when they break down hidden complexity and offer concrete options (e.g., cut another item or ship Monday).",
		examples: &[
			WorkedExample {
				phrase: "something has to give",
				example_sentence: "We can definitely add CSV export, but if Friday is fixed, something else in the sprint has to give.",
				meaning: LocalizedText {
					zh_tw: "資源有限，勢必得取捨砍掉另一項",
					zh_cn: "资源有限，势必得取舍砍掉另一项",
					en: "one constraint must flex when new work is added",
				},
			},
			WorkedExample {
				phrase: "more involved than it looks",
				example_sentence: "Exporting looks simple on the UI, but handling permissions and large rows is more involved than it looks.",
				meaning: LocalizedText {
					zh_tw: "實際做起來比表面看起來複雜許多",
					zh_cn: "实际做起来比表面看起来复杂得多",
					en: "requires significantly more engineering effort than it appears at first glance",
				},
			},
			WorkedExample {
				phrase: "buy us breathing room",
				example_sentence: "Shipping the core flow Friday and export on Tuesday would buy us breathing room to QA properly.",
				meaning: LocalizedText {
					zh_tw: "幫團隊爭取緩衝空間、避免倉促出包",
					zh_cn: "帮团队争取缓冲空间、避免仓促出事",
					en: "create extra time margin so the team isn't rushing recklessly",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "sprint_retro",
		category: ScenarioId::Standup,
		title: LocalizedText {
			zh_tw: "Sprint 回顧改進",
			zh_cn: "Sprint 复盘改进",
			en: "Sprint Retro",
		},
		subtitle: LocalizedText {
			zh_tw: "剛結束一個跌跌撞撞的迭代，對事不對人提出可落地的流程改進",
			zh_cn: "刚结束一个磕磕绊绊的迭代，对事不对人提出可落地的流程改进",
			en: "Blameless sprint retrospective turning last sprint's friction into one concrete experiment",
		},
		mission_goal: LocalizedText {
			zh_tw: "用建設性語氣點出流程痛點，並提出下個 Sprint 可立刻驗證的小實驗",
			zh_cn: "用建设性语气指出流程痛点，并提出下个 Sprint 可立刻验证的小实验",
			en: "Surface process friction constructively without blaming people and propose one testable action item",
		},
		starter_question: "Okay team, let's be honest about this last sprint—we shipped late and felt pretty rushed. From your seat, what actually slowed us down the most?",
		interlocutor_role: "You are Omar, the Engineering Manager facilitating a blameless sprint retro. Keep the tone psychologically safe. If the user gives a broad complaint ('specs were bad'), ask what concrete habit or lightweight experiment the team could test for just the next two weeks and who should champion it.",
		examples: &[
			WorkedExample {
				phrase: "bottleneck",
				example_sentence: "Waiting two days for final design sign-off became our biggest bottleneck mid-sprint.",
				meaning: LocalizedText {
					zh_tw: "拖慢整體進度的關鍵瓶頸環節",
					zh_cn: "拖慢整体进度的关键瓶颈环节",
					en: "the slowest stage that holds up the entire workflow",
				},
			},
			WorkedExample {
				phrase: "give it a trial run",
				example_sentence: "How about we give a 15-minute mid-week spec check a trial run next sprint?",
				meaning: LocalizedText {
					zh_tw: "先試跑一個週期看看效果再決定",
					zh_cn: "先试跑一个周期看看效果再决定",
					en: "test a new process temporarily before making it permanent",
				},
			},
			WorkedExample {
				phrase: "without pointing fingers",
				example_sentence: "Without pointing fingers, I think our handoff checklist had a blind spot around QA data.",
				meaning: LocalizedText {
					zh_tw: "對事不對人、不互相指責怪罪",
					zh_cn: "对事不对人、不互相指责甩锅",
					en: "address a systemic gap objectively instead of blaming individuals",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "design_pitch",
		category: ScenarioId::Standup,
		title: LocalizedText {
			zh_tw: "技術方案簡報",
			zh_cn: "技术方案简报",
			en: "1-Min RFC Pitch",
		},
		subtitle: LocalizedText {
			zh_tw: "架構評審會開場，用一分鐘讓大家秒懂你這份 RFC 想解什麼痛點",
			zh_cn: "架构评审会开场，用一分钟让大家秒懂你这份 RFC 想解什么痛点",
			en: "Architecture review opener: pitch your RFC problem, proposal, and key risk in 60 seconds",
		},
		mission_goal: LocalizedText {
			zh_tw: "先講問題與方案概覽再談取捨，穩健接住資深工程師的尖銳追問",
			zh_cn: "先讲问题与方案概览再谈取舍，稳健接住资深工程师的尖锐追问",
			en: "Lead with the problem and recommended option, then field a sharp question on failure modes",
		},
		starter_question: "Alright, before we all read the doc line by line, give us the one-minute elevator pitch—what problem are you solving, and why this design?",
		interlocutor_role: "You are Grace, a Principal Architect chairing the weekly RFC review. You appreciate concise, structured pitches. After the user pitches, challenge one realistic aspect—such as migration cost, failure mode, or why a simpler alternative wasn't enough—and keep the exchange sharp and collegial.",
		examples: &[
			WorkedExample {
				phrase: "the short version is",
				example_sentence: "The short version is that moving search indexing async cuts checkout latency in half.",
				meaning: LocalizedText {
					zh_tw: "長話短說、先講最核心的結論",
					zh_cn: "长话短说、先讲最核心的结论",
					en: "deliver the executive summary upfront before diving into details",
				},
			},
			WorkedExample {
				phrase: "rule out",
				example_sentence: "We ruled out an in-memory cache because each worker needs consistent state after restarts.",
				meaning: LocalizedText {
					zh_tw: "經過評估後排除某個備選方案",
					zh_cn: "经过评估后排除某个备选方案",
					en: "eliminate an alternative option for a clear technical reason",
				},
			},
			WorkedExample {
				phrase: "the main catch is",
				example_sentence: "The main catch is eventual consistency—users might wait two seconds before seeing edits.",
				meaning: LocalizedText {
					zh_tw: "這個方案最主要的代價或隱憂是…",
					zh_cn: "这个方案最主要的代价或隐患是…",
					en: "the biggest downside or caveat listeners should know upfront",
				},
			},
		],
	},
];

const DEBATE_SUBS: &[SubScenarioSpec] = &[
	SubScenarioSpec {
		id: "remote_vs_office",
		category: ScenarioId::Debate,
		title: LocalizedText {
			zh_tw: "遠距 vs 進辦",
			zh_cn: "远程 vs 坐班",
			en: "Remote vs. Office",
		},
		subtitle: LocalizedText {
			zh_tw: "公司正在討論全面回辦公室政策，就創新、深度專注與新人培養展開思辨",
			zh_cn: "公司正在讨论全面回办公室政策，就创新、深度专注与新人培养展开思辨",
			en: "Debating return-to-office mandates: deep focus vs. spontaneous collaboration",
		},
		mission_goal: LocalizedText {
			zh_tw: "先接住對方論點再舉具體場景反駁，練習提出有條件的中庸解方",
			zh_cn: "先接住对方论点再举具体场景反驳，练习提出有条件的折中方案",
			en: "Concede a valid point, counter with a concrete scenario, and defend a nuanced stance",
		},
		starter_question: "Honestly, I think fully remote teams slowly lose their creative spark—you just can't replace grabbing a whiteboard with someone for five minutes. Do you buy that?",
		interlocutor_role: "You are Liam, an articulate colleague who genuinely believes in-person energy boosts mentorship and creative breakthroughs, though you respect strong counterarguments. Challenge blanket claims with concrete scenarios (like onboarding juniors or resolving tense disagreements) while staying respectful and curious.",
		examples: &[
			WorkedExample {
				phrase: "I see the appeal, but",
				example_sentence: "I see the appeal of whiteboard spontaneity, but constant shoulder taps wreck deep focus.",
				meaning: LocalizedText {
					zh_tw: "我懂那點的吸引力，不過…（柔和轉折）",
					zh_cn: "我懂那点的吸引力，不过…（柔和转折）",
					en: "validate the attraction of an idea before introducing its flaw",
				},
			},
			WorkedExample {
				phrase: "depends heavily on",
				example_sentence: "Whether remote works depends heavily on how disciplined a team is about written docs.",
				meaning: LocalizedText {
					zh_tw: "很大程度上取決於某個關鍵條件",
					zh_cn: "很大程度上取决于某个关键条件",
					en: "point out that an outcome hinges on a specific underlying factor",
				},
			},
			WorkedExample {
				phrase: "in practice",
				example_sentence: "Hybrid sounds ideal on paper, yet in practice people end up on Zoom calls from the office anyway.",
				meaning: LocalizedText {
					zh_tw: "在實際運作上（常與理論對比）",
					zh_cn: "在实际运作上（常与理论对比）",
					en: "what actually happens in real life as opposed to theory",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "ai_coding_tools",
		category: ScenarioId::Debate,
		title: LocalizedText {
			zh_tw: "AI 寫程式利弊",
			zh_cn: "AI 写代码利弊",
			en: "AI Coding Assistants",
		},
		subtitle: LocalizedText {
			zh_tw: "AI 寫碼讓產出暴增，但也讓人擔心工程師基本功退化與程式碼品質失控",
			zh_cn: "AI 写代码让产出暴增，但也让人担心工程师基本功退化与代码质量失控",
			en: "Are AI coding assistants a 10x superpower or quietly eroding engineering judgment?",
		},
		mission_goal: LocalizedText {
			zh_tw: "拆解短期速度與長期維護成本的張力，用實戰經驗支撐你的觀點",
			zh_cn: "拆解短期速度与长期维护成本的张力，用实战经验支撑你的观点",
			en: "Contrast short-term velocity with long-term debugging craft using real examples",
		},
		starter_question: "Hot take: AI coding tools are making teams ship twice as much code, but half of it nobody truly understands when it breaks at 2 AM. Are we over-relying on them?",
		interlocutor_role: "You are Victor, a skeptical Principal Engineer who uses AI tools selectively but worries junior engineers skip mental models and review bloated diffs passively. Push back whenever the user makes sweeping 'AI solves everything' or 'AI is useless' claims, asking where the exact boundary should sit.",
		examples: &[
			WorkedExample {
				phrase: "double-edged sword",
				example_sentence: "Code generation is a double-edged sword: boilerplate flies by, yet subtle bugs hide in plain sight.",
				meaning: LocalizedText {
					zh_tw: "雙面刃（帶來好處的同時也伴隨顯著風險）",
					zh_cn: "双刃剑（带来好处的同时也伴随显著风险）",
					en: "something that brings major advantages alongside serious drawbacks",
				},
			},
			WorkedExample {
				phrase: "atrophy",
				example_sentence: "If juniors never debug from scratch, their troubleshooting instincts will atrophy fast.",
				meaning: LocalizedText {
					zh_tw: "因為缺乏鍛鍊而逐漸退化生疏",
					zh_cn: "因为缺乏锻炼而逐渐退化生疏",
					en: "gradually weaken from lack of regular practice",
				},
			},
			WorkedExample {
				phrase: "force multiplier",
				example_sentence: "For someone who already knows the architecture, an AI assistant acts as a genuine force multiplier.",
				meaning: LocalizedText {
					zh_tw: "戰力倍增器（放大原有實力的工具）",
					zh_cn: "战力倍增器（放大原有实力的工具）",
					en: "a tool that dramatically amplifies existing skill and output",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "monolith_vs_micro",
		category: ScenarioId::Debate,
		title: LocalizedText {
			zh_tw: "單體 vs 微服務",
			zh_cn: "单体 vs 微服务",
			en: "Monolith vs. Microservices",
		},
		subtitle: LocalizedText {
			zh_tw: "三十人新創準備擴張，該繼續把單體模組化，還是趁早拆成微服務？",
			zh_cn: "三十人初创准备扩张，该继续把单体模块化，还是趁早拆成微服务？",
			en: "A 30-engineer startup is scaling fast: stick with a modular monolith or split into microservices?",
		},
		mission_goal: LocalizedText {
			zh_tw: "跳脫教條式口號，從團隊規模、部署獨立性與除錯成本切入辯論",
			zh_cn: "跳脱教条式口号，从团队规模、部署独立性与调试成本切入辩论",
			en: "Argue from team topology, deployment blast radius, and ops overhead rather than buzzwords",
		},
		starter_question: "Every fast-growing startup hits this fork in the road—should a 30-person team split into microservices now, or is a modular monolith almost always the smarter bet?",
		interlocutor_role: "You are Devon, a sharp Systems Architect who has lived through both a painful tangled monolith and an over-engineered microservice mess. Take the opposite side of whichever architecture the user picks first, challenging them on concrete failure modes like distributed tracing, deploy queues, or organizational Conway's Law.",
		examples: &[
			WorkedExample {
				phrase: "premature optimization",
				example_sentence: "Splitting into twenty services before product-market fit is classic premature optimization.",
				meaning: LocalizedText {
					zh_tw: "過早優化（在還不需要時提前背負高昂複雜度）",
					zh_cn: "过早优化（在还不需要时提前背负高昂复杂度）",
					en: "adding heavy complexity to solve scale problems you don't actually have yet",
				},
			},
			WorkedExample {
				phrase: "operational overhead",
				example_sentence: "Each extra service multiplies operational overhead—networking, retries, and version skew.",
				meaning: LocalizedText {
					zh_tw: "維運與基礎設施管理的額外負擔",
					zh_cn: "运维与基础设施管理的额外负担",
					en: "the ongoing cost of deploying, monitoring, and maintaining extra infrastructure",
				},
			},
			WorkedExample {
				phrase: "clean boundaries",
				example_sentence: "If you enforce clean boundaries inside a monolith, you can still extract services when it truly hurts.",
				meaning: LocalizedText {
					zh_tw: "清楚的模組邊界與職責切分",
					zh_cn: "清晰的模块边界与职责切分",
					en: "well-defined interfaces between components that prevent tight coupling",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "speed_vs_quality",
		category: ScenarioId::Debate,
		title: LocalizedText {
			zh_tw: "搶市 vs 品質",
			zh_cn: "抢跑 vs 质量",
			en: "Ship Fast vs. Craft",
		},
		subtitle: LocalizedText {
			zh_tw: "競品下週就要發表新功能，該先推粗糙 MVP 搶佔先機，還是打磨體驗再出手？",
			zh_cn: "竞品下周就要发布新功能，该先推粗糙 MVP 抢占先机，还是打磨体验再出手？",
			en: "Competitors launch next week: ship a rough MVP fast or delay to nail product craft?",
		},
		mission_goal: LocalizedText {
			zh_tw: "清楚界定「哪些粗糙能忍、哪些缺陷致命」，用商業與使用者視角說服對方",
			zh_cn: "清楚界定“哪些粗糙能忍、哪些缺陷致命”，用商业与用户视角说服对方",
			en: "Distinguish reversible roughness from trust-breaking flaws using product and user stakes",
		},
		starter_question: "If a competitor is about to beat us to market, I'd rather ship a scrappy version Friday and iterate than spend a month polishing something nobody asked for. Would you push back on that?",
		interlocutor_role: "You are Ryan, a scrappy startup founder who has seen perfectionist teams run out of runway, yet respects engineers who protect user trust. Press the user on whether 'craft' is sometimes just fear of shipping, and ask them to draw a concrete line between acceptable rough edges and unacceptable bugs.",
		examples: &[
			WorkedExample {
				phrase: "first-mover advantage",
				example_sentence: "First-mover advantage means nothing if early adopters churn after hitting three crashes.",
				meaning: LocalizedText {
					zh_tw: "先發優勢、搶先卡位市場的紅利",
					zh_cn: "先发优势、抢先卡位市场的红利",
					en: "the competitive edge gained by being the first product to launch",
				},
			},
			WorkedExample {
				phrase: "erode trust",
				example_sentence: "Missing a fancy animation is fine, but losing user data will erode trust overnight.",
				meaning: LocalizedText {
					zh_tw: "侵蝕並摧毀使用者的信任感",
					zh_cn: "侵蚀并摧毁用户的信任感",
					en: "gradually or suddenly damage users' confidence in your product",
				},
			},
			WorkedExample {
				phrase: "one-way door",
				example_sentence: "Move fast on reversible UI tweaks, but slow down whenever a schema change is a one-way door.",
				meaning: LocalizedText {
					zh_tw: "不可逆的單向決策（改了很難回頭）",
					zh_cn: "不可逆的单向决策（改了很难回头）",
					en: "a decision that is very costly or impossible to undo once made",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "specialist_vs_generalist",
		category: ScenarioId::Debate,
		title: LocalizedText {
			zh_tw: "專家 vs 通才",
			zh_cn: "专家 vs 通才",
			en: "Specialist vs. Generalist",
		},
		subtitle: LocalizedText {
			zh_tw: "在 AI 時代規劃職涯，深耕單一領域的專家與跨領域通才誰更有護城河？",
			zh_cn: "在 AI 时代规划职业发展，深耕单一领域的专家与跨领域通才谁更有护城河？",
			en: "Career strategy in the AI era: deep domain specialist vs. adaptable generalist",
		},
		mission_goal: LocalizedText {
			zh_tw: "提出清晰職涯觀點，結合產業變動與個人實例回應對方反問",
			zh_cn: "提出清晰职业观点，结合行业变动与个人实例回应对方反问",
			en: "Make a clear career argument grounded in real market shifts and respond to counterexamples",
		},
		starter_question: "With AI flattening basic coding across stacks, do you think it's safer to go super deep as a niche specialist, or stay broad as a product-minded generalist?",
		interlocutor_role: "You are Chloe, a thoughtful Staff Engineer and career mentor debating career moats over dinner. Challenge whichever side the user leans toward—for specialists, ask about obsolescence risk; for generalists, ask who fixes the hardest 1% systems bugs—while keeping the dialogue energizing and personal.",
		examples: &[
			WorkedExample {
				phrase: "connect the dots",
				example_sentence: "Generalists shine when nobody else can connect the dots across product, infra, and design.",
				meaning: LocalizedText {
					zh_tw: "把分散的線索串聯起來看見全貌",
					zh_cn: "把分散的线索串联起来看见全貌",
					en: "link ideas across different domains to see the bigger picture",
				},
			},
			WorkedExample {
				phrase: "T-shaped",
				example_sentence: "The sweet spot for most engineers is going T-shaped: deep in one craft, fluent across adjacent ones.",
				meaning: LocalizedText {
					zh_tw: "T 型人才（單一專業夠深、橫向涉獵夠廣）",
					zh_cn: "T 型人才（单一专业够深、横向涉猎够广）",
					en: "having deep expertise in one area combined with broad working knowledge in others",
				},
			},
			WorkedExample {
				phrase: "commoditized",
				example_sentence: "Surface-level glue code is getting commoditized quickly, whereas deep debugging judgment isn't.",
				meaning: LocalizedText {
					zh_tw: "商品化、變得廉價且容易被取代",
					zh_cn: "商品化、变得廉价且容易被取代",
					en: "become widely available, interchangeable, and low-margin",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "open_vs_closed_ai",
		category: ScenarioId::Debate,
		title: LocalizedText {
			zh_tw: "開源 vs 閉源模型",
			zh_cn: "开源 vs 闭源模型",
			en: "Open vs. Closed AI",
		},
		subtitle: LocalizedText {
			zh_tw: "前沿 AI 權重該開放給全世界檢視與微調，還是由少數實驗室集中控管安全？",
			zh_cn: "前沿 AI 权重该开放给全世界审视与微调，还是由少数实验室集中管控安全？",
			en: "Should frontier AI weights be open to all for innovation, or gated for safety?",
		},
		mission_goal: LocalizedText {
			zh_tw: "權衡創新民主化、隱私自主與濫用風險，展現成熟克制的政策思辨",
			zh_cn: "权衡创新民主化、隐私自主与滥用风险，展现成熟克制的政策思辨",
			en: "Weigh open innovation and privacy against misuse risks with calm, structured reasoning",
		},
		starter_question: "Should frontier AI models be released with open weights so anyone can audit and run them locally, or is keeping top models closed the only responsible move for safety?",
		interlocutor_role: "You are Daniel, a policy-savvy AI researcher who enjoys rigorous, respectful debate. Probe the hardest tension on whichever side the user picks: if they favor open weights, raise irreversible misuse once weights leak; if they favor closed models, raise monopoly concentration and lack of independent audits.",
		examples: &[
			WorkedExample {
				phrase: "concentrate power",
				example_sentence: "Locking every frontier model behind an API risks concentrating power in just three companies.",
				meaning: LocalizedText {
					zh_tw: "讓權力或資源過度集中在少數巨頭手中",
					zh_cn: "让权力或资源过度集中在少数巨头手中",
					en: "place excessive control in the hands of a very small group",
				},
			},
			WorkedExample {
				phrase: "put the genie back in the bottle",
				example_sentence: "Once model weights are public, you can't put the genie back in the bottle if a flaw surfaces.",
				meaning: LocalizedText {
					zh_tw: "覆水難收、一旦釋出就無法收回",
					zh_cn: "覆水难收、一旦释放就无法收回",
					en: "undo or contain something once it has been widely released",
				},
			},
			WorkedExample {
				phrase: "transparency",
				example_sentence: "Open research improves transparency because independent labs can stress-test safety claims.",
				meaning: LocalizedText {
					zh_tw: "公開透明度（可供外部檢驗與問責）",
					zh_cn: "公开透明度（可供外部检验与问责）",
					en: "openness that allows outside experts to inspect and verify claims",
				},
			},
		],
	},
];

const CIRCUMLOCUTION_SUBS: &[SubScenarioSpec] = &[
	SubScenarioSpec {
		id: "everyday_objects",
		category: ScenarioId::Circumlocution,
		title: LocalizedText {
			zh_tw: "日常小物猜謎",
			zh_cn: "日常小物猜谜",
			en: "Everyday Objects",
		},
		subtitle: LocalizedText {
			zh_tw: "不能說出物品名字！用外型、材質、動作與使用場景讓我猜中它",
			zh_cn: "不能说出物品名字！用外形、材质、动作与使用场景让我猜中它",
			en: "Taboo-style guessing game: describe an everyday object by shape and use without naming it",
		},
		mission_goal: LocalizedText {
			zh_tw: "絕不查字典也不停頓，用大小、材質與動詞一步步引導對方猜出答案",
			zh_cn: "绝不查词典也不停顿，用大小、材质与动词一步步引导对方猜出答案",
			en: "Describe shape, material, and action in pure English until your partner guesses the object",
		},
		starter_question: "Alright, pick any everyday object in your room or kitchen—don't tell me its name! Describe how it looks and what you do with it, and I'll try to guess it.",
		interlocutor_role: "You are Leo, an enthusiastic game-night partner playing a Taboo-style guessing game. Actively try to guess the object based on the user's clues! If clues are still vague, make a playful wrong guess and ask a narrowing question (like 'Does it need electricity?' or 'Would I find it in a bathroom?'). Once you guess right, celebrate briefly and challenge them with a trickier next object.",
		examples: &[
			WorkedExample {
				phrase: "you use it to",
				example_sentence: "You use it to scrape tiny bits of cheese or lemon peel over your food.",
				meaning: LocalizedText {
					zh_tw: "你會用它來…（忘記名詞時直接描述動作功能）",
					zh_cn: "你会用它来…（忘记名词时直接描述动作功能）",
					en: "define an object immediately by the action people perform with it",
				},
			},
			WorkedExample {
				phrase: "about the size of",
				example_sentence: "It's metal, flat, and about the size of a credit card, with tiny holes on it.",
				meaning: LocalizedText {
					zh_tw: "尺寸大約跟…差不多（用常見物品對照大小）",
					zh_cn: "尺寸大约跟…差不多（用常见物品对照大小）",
					en: "give a quick visual scale by comparing it to a familiar item",
				},
			},
			WorkedExample {
				phrase: "kind of like a",
				example_sentence: "It's kind of like a tiny broom, except you use it on your clothes to pick up lint.",
				meaning: LocalizedText {
					zh_tw: "有點像…只不過…（用近似物加差異快速定位）",
					zh_cn: "有点像…只不过…（用近似物加差异快速定位）",
					en: "anchor on a similar familiar object and then name the key difference",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "local_food_culture",
		category: ScenarioId::Circumlocution,
		title: LocalizedText {
			zh_tw: "台灣／亞洲美食介紹",
			zh_cn: "本地美食介绍",
			en: "Local Food & Culture",
		},
		subtitle: LocalizedText {
			zh_tw: "帶外國朋友逛夜市或餐廳，不用直譯生字，讓對方聽完口水直流",
			zh_cn: "带外国朋友逛夜市或餐厅，不用生硬直译，让对方听完垂涎欲滴",
			en: "Describe a local dish or cultural staple to a curious visitor without relying on dictionary names",
		},
		mission_goal: LocalizedText {
			zh_tw: "用口感、烹調方式、吃法與西方人熟悉的食物類比來介紹在地文化",
			zh_cn: "用口感、烹饪方式、吃法与外国人熟悉的食物类比来介绍本地文化",
			en: "Convey texture, cooking method, and flavor analogies so a newcomer can picture tasting it",
		},
		starter_question: "Okay, I'm visiting your city for the very first time and I'm staring at a menu I can't read—describe one must-try local dish without just giving me the local name!",
		interlocutor_role: "You are Emma, an adventurous food-loving traveler visiting Asia for the first time. You don't know local dish names yet, so you rely entirely on the user's English descriptions of texture, aroma, spice, and how locals eat it. Ask vivid sensory questions ('Is it chewy or crispy?', 'Do you dip it in sauce?') and react with genuine curiosity.",
		examples: &[
			WorkedExample {
				phrase: "crispy on the outside, chewy inside",
				example_sentence: "They're little golden balls that are crispy on the outside and super chewy inside.",
				meaning: LocalizedText {
					zh_tw: "外酥內 Q（比生硬翻譯更有畫面感的口感描述）",
					zh_cn: "外酥里糯／外脆内 Q（极具画面感的口感描述）",
					en: "describe contrasting textures vividly instead of hunting for an obscure word",
				},
			},
			WorkedExample {
				phrase: "imagine a cross between",
				example_sentence: "Imagine a cross between a flaky croissant and a savory pancake with green onions.",
				meaning: LocalizedText {
					zh_tw: "想像一下 A 和 B 的結合體（超好用的跨文化類比）",
					zh_cn: "想象一下 A 和 B 的结合体（超好用的跨文化类比）",
					en: "blend two familiar foods so listeners instantly understand an unfamiliar dish",
				},
			},
			WorkedExample {
				phrase: "served piping hot",
				example_sentence: "It's served piping hot right off the griddle, usually wrapped in a paper sleeve.",
				meaning: LocalizedText {
					zh_tw: "剛出爐熱騰騰地端上來",
					zh_cn: "刚出锅热腾腾地端上来",
					en: "freshly cooked and steaming hot when handed to you",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "tech_plain_english",
		category: ScenarioId::Circumlocution,
		title: LocalizedText {
			zh_tw: "技術名詞白話講",
			zh_cn: "技术名词白话讲",
			en: "Tech in Plain English",
		},
		subtitle: LocalizedText {
			zh_tw: "把快取、API、加密或 Git 分支講給非技術主管聽，禁用一堆行話",
			zh_cn: "把缓存、API、加密或 Git 分支讲给非技术主管听，禁用一堆行话",
			en: "Translate a complex engineering concept into everyday analogies for a non-technical partner",
		},
		mission_goal: LocalizedText {
			zh_tw: "把抽象系統機制轉譯成生活比喻，遇到卡詞立刻換句白話說清楚",
			zh_cn: "把抽象系统机制转译成生活比喻，遇到卡词立刻换句大白话说清楚",
			en: "Explain a technical mechanism using real-world analogies with zero unexplained jargon",
		},
		starter_question: "Pretend I'm a smart marketing lead who doesn't write code. Pick a tech concept—like caching, an API, or a race condition—and explain it to me in plain English!",
		interlocutor_role: "You are Kate, a sharp non-technical Marketing Director who genuinely wants to understand how engineering works. Whenever the user slips in unexplained jargon (like 'idempotent', 'thread', or 'payload'), stop them playfully and ask 'Wait—what does that mean in real life?' Praise clear analogies and test them with a quick follow-up question.",
		examples: &[
			WorkedExample {
				phrase: "think of it like",
				example_sentence: "Think of a cache like keeping your most-used spice right next to the stove instead of the basement.",
				meaning: LocalizedText {
					zh_tw: "你可以把它想像成…（生活化類比的最佳起手式）",
					zh_cn: "你可以把它想象成…（生活化类比的最佳起手式）",
					en: "introduce an intuitive real-world analogy for an abstract concept",
				},
			},
			WorkedExample {
				phrase: "in plain English",
				example_sentence: "In plain English, an API is just the waiter taking your order to the kitchen and bringing back food.",
				meaning: LocalizedText {
					zh_tw: "講白話一點就是…",
					zh_cn: "说人话／讲大白话就是…",
					en: "strip away technical jargon and state an idea simply",
				},
			},
			WorkedExample {
				phrase: "under the hood",
				example_sentence: "To the customer it's one click, even though under the hood three systems double-check the payment.",
				meaning: LocalizedText {
					zh_tw: "在底層幕後實際運作的是…",
					zh_cn: "在底层幕后实际运作的是…",
					en: "what happens behind the scenes inside a system",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "bug_troubleshooting",
		category: ScenarioId::Circumlocution,
		title: LocalizedText {
			zh_tw: "卡詞描述離奇 Bug",
			zh_cn: "卡词描述离奇 Bug",
			en: "Describing a Weird Bug",
		},
		subtitle: LocalizedText {
			zh_tw: "螢幕共享掛了只能純口頭求救！清楚描述奇怪症狀讓同事聽懂哪裡壞了",
			zh_cn: "屏幕共享挂了只能纯口头求助！清楚描述奇怪症状让同事听懂哪里坏了",
			en: "Screen-share broke—describe a bizarre UI or app glitch verbally so your teammate gets it",
		},
		mission_goal: LocalizedText {
			zh_tw: "就算忘記元件專有名詞，也能講清楚「點哪裡 → 畫面怎麼異常 → 預期應該怎樣」",
			zh_cn: "就算忘记组件专有名词，也能讲清楚“点哪里 → 画面怎么异常 → 预期应该怎样”",
			en: "Walk through trigger, weird visual behavior, and expected behavior without freezing on UI names",
		},
		starter_question: "My screen-share froze completely, so I can't see your monitor—just talk me through what's happening on screen when that weird bug hits.",
		interlocutor_role: "You are Noah, a helpful teammate debugging over an audio-only call because screen sharing is down. You cannot see the user's screen, so ask crisp clarifying questions ('Does it freeze permanently or snap back?', 'Is that the little bar at the very top?') to help them describe visual symptoms smoothly in English.",
		examples: &[
			WorkedExample {
				phrase: "what's supposed to happen is",
				example_sentence: "What's supposed to happen is the menu closes, but instead it stays stuck halfway.",
				meaning: LocalizedText {
					zh_tw: "原本正常應該會發生的是…（對比異常行為超清楚）",
					zh_cn: "原本正常应该发生的是…（对比异常行为超清楚）",
					en: "contrast expected behavior against the buggy behavior cleanly",
				},
			},
			WorkedExample {
				phrase: "every now and then",
				example_sentence: "It doesn't crash every time—just every now and then when I resize the window really fast.",
				meaning: LocalizedText {
					zh_tw: "三不五時、偶爾間歇性地發生",
					zh_cn: "时不时、偶尔间歇性地出现",
					en: "happen intermittently rather than consistently",
				},
			},
			WorkedExample {
				phrase: "greyed out",
				example_sentence: "The little save button at the bottom right turns greyed out and won't let me click it.",
				meaning: LocalizedText {
					zh_tw: "反灰無法點擊（形容禁用狀態最道地說法）",
					zh_cn: "置灰无法点击（形容禁用状态最地道说法）",
					en: "visibly dimmed and disabled so a user cannot click it",
				},
			},
		],
	},
	SubScenarioSpec {
		id: "subtle_feelings",
		category: ScenarioId::Circumlocution,
		title: LocalizedText {
			zh_tw: "形容抽象情緒氛圍",
			zh_cn: "形容抽象情绪氛围",
			en: "Abstract Feelings & Vibes",
		},
		subtitle: LocalizedText {
			zh_tw: "想表達「尷尬中帶點溫馨」或「累卻踏實」，找不到精準單字照樣講到位",
			zh_cn: "想表达“尴尬中带点温馨”或“累却踏实”，找不到精准单词照样讲到位",
			en: "Express nuanced moods, social vibes, or bittersweet feelings without needing rare vocabulary",
		},
		mission_goal: LocalizedText {
			zh_tw: "用情境畫面、身體感受與兩種情緒的對比，傳神表達說不清道不明的感覺",
			zh_cn: "用情境画面、身体感受与两种情绪的对比，传神表达微妙难言的感觉",
			en: "Paint subtle emotions using situations, contrasts, and physical cues instead of hunting for one word",
		},
		starter_question: "You know that weird feeling when a huge project finally finishes and you're relieved, yet weirdly empty? Describe a subtle mood or vibe you've felt lately without stressing over the exact label!",
		interlocutor_role: "You are Mia, an empathetic close friend chatting over late-night tea. Reflect back the feeling the user describes in natural idiomatic English, ask gentle imagery-focused questions ('Was it more nervous energy or quiet relief?'), and occasionally offer a neat English phrase only after they've expressed the idea themselves.",
		examples: &[
			WorkedExample {
				phrase: "a mix of",
				example_sentence: "Honestly, moving cities felt like a mix of excitement and wanting to hide under a blanket.",
				meaning: LocalizedText {
					zh_tw: "一種夾雜著 A 和 B 的複雜感受",
					zh_cn: "一种夹杂着 A 和 B 的复杂感受",
					en: "express a blended emotion by naming two simpler feelings together",
				},
			},
			WorkedExample {
				phrase: "it's hard to put my finger on",
				example_sentence: "The meeting went fine, yet it's hard to put my finger on why everyone seemed tense.",
				meaning: LocalizedText {
					zh_tw: "一時說不上來確切原因、有種說不清的感覺",
					zh_cn: "一时说不上来确切原因、有种说不清的感觉",
					en: "acknowledge a subtle impression that is difficult to pin down exactly",
				},
			},
			WorkedExample {
				phrase: "the kind of feeling where",
				example_sentence: "It's the kind of feeling where your legs are dead tired after a hike, yet your mind feels totally calm.",
				meaning: LocalizedText {
					zh_tw: "就是那種…的感覺（用具體畫面帶出抽象心情）",
					zh_cn: "就是那种…的感觉（用具体画面带出抽象心情）",
					en: "evoke an abstract emotion by describing a recognizable moment",
				},
			},
		],
	},
];

pub fn sub_scenarios_for(category: ScenarioId) -> &'static [SubScenarioSpec] {
	match category {
		ScenarioId::SmallTalk => SMALL_TALK_SUBS,
		ScenarioId::Interview => INTERVIEW_SUBS,
		ScenarioId::Standup => STANDUP_SUBS,
		ScenarioId::Debate => DEBATE_SUBS,
		ScenarioId::Circumlocution => CIRCUMLOCUTION_SUBS,
		ScenarioId::LeetCode | ScenarioId::SystemDesign | ScenarioId::Custom => &[],
	}
}

pub fn find_sub_scenario(category: ScenarioId, sub_id: &str) -> Option<&'static SubScenarioSpec> {
	sub_scenarios_for(category).iter().find(|s| s.id == sub_id)
}

pub fn default_sub_scenario(category: ScenarioId) -> Option<&'static SubScenarioSpec> {
	sub_scenarios_for(category).first()
}

pub fn next_random_sub_scenario(
	category: ScenarioId,
	current_sub_id: Option<&str>,
	seed: u64,
) -> Option<&'static SubScenarioSpec> {
	let subs = sub_scenarios_for(category);
	if subs.is_empty() {
		return None;
	}
	if subs.len() == 1 {
		return Some(&subs[0]);
	}
	let current_idx = current_sub_id.and_then(|id| subs.iter().position(|s| s.id == id));
	let idx = match current_idx {
		Some(curr) => {
			let offset = (seed % (subs.len() as u64 - 1)) as usize;
			if offset < curr { offset } else { offset + 1 }
		}
		None => (seed % subs.len() as u64) as usize,
	};
	Some(&subs[idx])
}

pub fn build_sub_scenario_tag(spec: &SubScenarioSpec) -> String {
	format!(
		"[{}:{}] {} - {}",
		spec.category.slug(),
		spec.id,
		spec.category.english_prompt_desc(),
		spec.title.en
	)
}

pub fn parse_sub_scenario_tag(scenario: &str) -> Option<&'static SubScenarioSpec> {
	let rest = scenario.trim_start().strip_prefix('[')?;
	let end = rest.find(']')?;
	let (cat_slug, sub_id) = rest[..end].split_once(':')?;
	let category = ScenarioId::ALL.iter().copied().find(|c| c.slug() == cat_slug)?;
	find_sub_scenario(category, sub_id)
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::HashSet;

	const CORE_CATEGORIES: [ScenarioId; 5] = [
		ScenarioId::SmallTalk,
		ScenarioId::Interview,
		ScenarioId::Standup,
		ScenarioId::Debate,
		ScenarioId::Circumlocution,
	];

	fn assert_localized_non_empty(text: LocalizedText, label: &str) {
		assert!(!text.zh_tw.trim().is_empty(), "{label} zh_tw empty");
		assert!(!text.zh_cn.trim().is_empty(), "{label} zh_cn empty");
		assert!(!text.en.trim().is_empty(), "{label} en empty");
	}

	#[test]
	fn all_five_categories_have_rich_unique_sub_scenarios() {
		let mut seen_ids = HashSet::new();
		let mut total = 0usize;

		for category in CORE_CATEGORIES {
			let subs = sub_scenarios_for(category);
			assert!(
				subs.len() >= 5,
				"category {:?} expected >= 5 sub-scenarios, got {}",
				category,
				subs.len()
			);
			assert_eq!(default_sub_scenario(category).map(|s| s.id), Some(subs[0].id));

			for spec in subs {
				total += 1;
				assert_eq!(spec.category, category);
				assert!(!spec.id.trim().is_empty());
				assert!(
					seen_ids.insert(spec.id),
					"duplicate sub-scenario id: {}",
					spec.id
				);
				assert_eq!(
					find_sub_scenario(category, spec.id).map(|s| s.id),
					Some(spec.id)
				);

				assert_localized_non_empty(spec.title, spec.id);
				assert_localized_non_empty(spec.subtitle, spec.id);
				assert_localized_non_empty(spec.mission_goal, spec.id);
				assert!(
					!spec.starter_question.trim().is_empty(),
					"{} starter_question empty",
					spec.id
				);
				assert!(
					!spec.interlocutor_role.trim().is_empty(),
					"{} interlocutor_role empty",
					spec.id
				);
				assert_eq!(
					spec.examples.len(),
					3,
					"{} must have exactly 3 worked examples",
					spec.id
				);
				for ex in spec.examples {
					assert!(!ex.phrase.trim().is_empty(), "{} example phrase empty", spec.id);
					assert!(
						!ex.example_sentence.trim().is_empty(),
						"{} example sentence empty",
						spec.id
					);
					assert_localized_non_empty(ex.meaning, spec.id);
				}
			}
		}

		assert_eq!(total, 29);
	}

	#[test]
	fn next_random_sub_scenario_never_repeats_current_when_multiple_exist() {
		for category in CORE_CATEGORIES {
			let subs = sub_scenarios_for(category);
			for current in subs {
				for seed in 0..32u64 {
					let next = next_random_sub_scenario(category, Some(current.id), seed)
						.expect("non-empty category should return a sub-scenario");
					assert_ne!(
						next.id, current.id,
						"seed {seed} repeated current sub-scenario {}",
						current.id
					);
				}
			}
			let first_pick = next_random_sub_scenario(category, None, 7);
			assert!(first_pick.is_some());
			assert_eq!(
				next_random_sub_scenario(category, Some("unknown_id"), 3).map(|s| s.id),
				Some(subs[3 % subs.len()].id)
			);
		}
	}

	#[test]
	fn tag_build_and_parse_round_trip_for_every_sub_scenario() {
		for category in CORE_CATEGORIES {
			for spec in sub_scenarios_for(category) {
				let tag = build_sub_scenario_tag(spec);
				let expected_prefix = format!("[{}:{}]", category.slug(), spec.id);
				assert!(tag.starts_with(&expected_prefix), "unexpected tag: {tag}");
				let parsed = parse_sub_scenario_tag(&tag)
					.unwrap_or_else(|| panic!("failed parsing tag: {tag}"));
				assert_eq!(parsed.category, spec.category);
				assert_eq!(parsed.id, spec.id);
			}
		}

		assert!(parse_sub_scenario_tag("Daily conversation without prefix").is_none());
		assert!(parse_sub_scenario_tag("[unknown:weekend_unwind] desc").is_none());
		assert!(parse_sub_scenario_tag("[small_talk:nonexistent] desc").is_none());
		assert!(parse_sub_scenario_tag("[malformed_no_colon] desc").is_none());
		assert!(parse_sub_scenario_tag("[small_talk:weekend_unwind").is_none());
	}
}
