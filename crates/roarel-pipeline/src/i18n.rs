use roarel_domain::config::{TurnModeConfig, UiLocale};
use roarel_domain::models::{EndingContour, FsrsState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strings {
	pub app_title: &'static str,
	pub new_mission_btn: &'static str,
	pub nav_due_reviews: &'static str,
	pub nav_accent_course: &'static str,
	pub nav_fluency_sprint: &'static str,
	pub nav_warmup: &'static str,
	pub nav_settings: &'static str,
	pub sidebar_empty_chat: &'static str,
	pub sidebar_warmup_tag: &'static str,
	pub sidebar_bucket_today: &'static str,
	pub sidebar_bucket_yesterday: &'static str,
	pub sidebar_bucket_last_7_days: &'static str,
	pub sidebar_bucket_earlier: &'static str,
	pub sidebar_confirm_delete: &'static str,
	pub sidebar_no_sessions: &'static str,
	pub sidebar_audio_ready: &'static str,
	pub audio_hw_headless: &'static str,

	pub turn_listening: &'static str,
	pub turn_speaking: &'static str,
	pub turn_thinking: &'static str,
	pub turn_ready: &'static str,
	pub finish_summary_btn: &'static str,
	pub mock_mode_banner: &'static str,
	pub cancel_esc: &'static str,
	pub close_esc: &'static str,
	pub mission_complete_banner: &'static str,
	pub view_summary_btn: &'static str,
	pub continue_3_turns_btn: &'static str,

	pub mission_brief_badge: &'static str,
	pub mission_goal_label: &'static str,
	pub target_phrases_label: &'static str,
	pub worked_example_listen: &'static str,
	pub starter_prompt_label: &'static str,
	pub begin_with_ai_btn: &'static str,
	pub mission_tip_body: &'static str,
	pub hero_warmup_btn: &'static str,
	pub hero_simulate_btn: &'static str,
	pub fsrs_review_tag: &'static str,
	pub active_targets_strip_label: &'static str,
	pub brief_sub_scenario_label: &'static str,
	pub brief_shuffle_btn: &'static str,
	pub brief_context_label: &'static str,
	pub leetcode_input_label: &'static str,
	pub leetcode_input_placeholder: &'static str,
	pub leetcode_apply_btn: &'static str,
	pub leetcode_random_btn: &'static str,
	pub leetcode_curated_label: &'static str,
	pub leetcode_style_label: &'static str,
	pub leetcode_roadmap_label: &'static str,
	pub leetcode_statement_label: &'static str,
	pub leetcode_custom_badge: &'static str,
	pub leetcode_curated_badge: &'static str,
	pub leetcode_filter_all: &'static str,
	pub leetcode_begin_btn: &'static str,
	pub leetcode_tip_body: &'static str,
	pub sysdesign_input_label: &'static str,
	pub sysdesign_input_placeholder: &'static str,
	pub sysdesign_apply_btn: &'static str,
	pub sysdesign_random_btn: &'static str,
	pub sysdesign_level_label: &'static str,
	pub sysdesign_curated_label: &'static str,
	pub sysdesign_roadmap_label: &'static str,
	pub sysdesign_statement_label: &'static str,
	pub sysdesign_custom_badge: &'static str,
	pub sysdesign_curated_badge: &'static str,
	pub sysdesign_begin_btn: &'static str,
	pub sysdesign_tip_body: &'static str,
	pub custom_roleplay_input_label: &'static str,
	pub custom_roleplay_placeholder: &'static str,
	pub custom_roleplay_generate_btn: &'static str,
	pub custom_roleplay_generating_btn: &'static str,
	pub custom_roleplay_presets_label: &'static str,
	pub custom_roleplay_begin_btn: &'static str,
	pub custom_roleplay_tip_body: &'static str,
	pub curveball_auto_on: &'static str,
	pub curveball_auto_off: &'static str,
	pub curveball_throw_btn: &'static str,
	pub curveball_active_badge: &'static str,
	pub scratchpad_toggle_btn: &'static str,
	pub scratchpad_title: &'static str,
	pub scratchpad_placeholder: &'static str,
	pub scratchpad_clear_btn: &'static str,
	pub rubric_section_title: &'static str,
	pub rubric_overall_label: &'static str,
	pub debrief_generate_btn: &'static str,
	pub debrief_generating_btn: &'static str,
	pub debrief_strengths_label: &'static str,
	pub debrief_gaps_label: &'static str,
	pub debrief_model_answer_label: &'static str,

	pub ai_tutor_label: &'static str,
	pub ai_tutor_speaking: &'static str,
	pub ai_tutor_replay_btn: &'static str,
	pub you_text_meta: &'static str,
	pub composer_placeholder: &'static str,
	pub composer_placeholder_focused: &'static str,
	pub ptt_loading: &'static str,
	pub ptt_listening: &'static str,
	pub ptt_hold_to_speak: &'static str,
	pub toggle_click_to_speak: &'static str,
	pub toggle_listening_tap_send: &'static str,
	pub hf_auto_listening_btn: &'static str,
	pub hf_recording_btn: &'static str,
	pub stop_ai_btn: &'static str,
	pub stop_demo_btn: &'static str,
	pub stop_short_btn: &'static str,
	pub enter_hint: &'static str,
	pub send_btn: &'static str,

	pub header_coach_drawer_btn: &'static str,
	pub coach_pane_collapse_btn: &'static str,
	pub inline_upgrade_label: &'static str,
	pub inline_natural_label: &'static str,
	pub inline_practice_btn: &'static str,
	pub inline_practice_again_btn: &'static str,
	pub inline_details_btn: &'static str,
	pub inline_done_badge: &'static str,
	pub practice_dock_badge: &'static str,
	pub practice_dock_back_btn: &'static str,
	pub practice_dock_listen_btn: &'static str,
	pub practice_dock_slow_btn: &'static str,
	pub practice_dock_scoring: &'static str,
	pub practice_dock_mastered_btn: &'static str,
	pub practice_dock_tap_speak: &'static str,
	pub practice_dock_tap_stop: &'static str,
	pub practice_dock_hold_speak: &'static str,

	pub coach_pane_title: &'static str,
	pub coach_how_it_works: &'static str,
	pub guide_step1_title: &'static str,
	pub guide_step1_body: &'static str,
	pub guide_step2_title: &'static str,
	pub guide_step2_body: &'static str,
	pub guide_step3_title: &'static str,
	pub guide_step3_body: &'static str,
	pub status_pending: &'static str,
	pub status_analyzing: &'static str,
	pub status_failed: &'static str,
	pub replay_audio_btn: &'static str,
	pub retry_analysis_btn: &'static str,
	pub stage_analyzing: &'static str,
	pub stage_needs_uptake: &'static str,
	pub stage_drilled: &'static str,
	pub stage_mastered: &'static str,
	pub section_focus_fix: &'static str,
	pub section_uptake_loop: &'static str,
	pub step1_listen_native: &'static str,
	pub step2_repeat_score: &'static str,
	pub step3_rate_mastery: &'static str,
	pub mark_understood_btn: &'static str,
	pub compare_pitch_btn: &'static str,
	pub tab_grammar: &'static str,
	pub tab_casual: &'static str,
	pub tab_workplace: &'static str,
	pub toggle_more_details: &'static str,
	pub toggle_hide_details: &'static str,
	pub section_native_rewrites: &'static str,
	pub section_grammar_diff: &'static str,
	pub section_prosody_accent: &'static str,
	pub section_shadowing_pitch: &'static str,
	pub section_word_scores: &'static str,
	pub label_casual: &'static str,
	pub label_workplace: &'static str,
	pub pitch_native: &'static str,
	pub pitch_learner: &'static str,
	pub fsrs_again: &'static str,
	pub fsrs_good: &'static str,
	pub fsrs_easy: &'static str,
	pub no_grammar_issues: &'static str,

	pub settings_title: &'static str,
	pub settings_subtitle: &'static str,
	pub settings_back_to_chat: &'static str,
	pub settings_nav_general: &'static str,
	pub settings_nav_voice: &'static str,
	pub settings_nav_recording: &'static str,
	pub settings_nav_learning: &'static str,
	pub settings_nav_updates: &'static str,
	pub settings_target_accent: &'static str,
	pub settings_target_accent_desc: &'static str,
	pub accent_us_label: &'static str,
	pub accent_uk_label: &'static str,
	pub accent_us_short: &'static str,
	pub accent_uk_short: &'static str,
	pub settings_scenario_label: &'static str,
	pub settings_scenario_desc: &'static str,
	pub settings_sec_language: &'static str,
	pub settings_language_desc: &'static str,
	pub settings_sec_storage: &'static str,
	pub settings_storage_desc: &'static str,
	pub settings_storage_none: &'static str,
	pub settings_sec_runtime: &'static str,
	pub settings_runtime_desc: &'static str,
	pub settings_runtime_accel_label: &'static str,
	pub settings_runtime_models_label: &'static str,
	pub settings_runtime_status_ok: &'static str,
	pub settings_runtime_status_missing: &'static str,
	pub settings_mission_length: &'static str,
	pub settings_mission_length_desc: &'static str,
	pub settings_proficiency: &'static str,
	pub settings_guided_uptake: &'static str,
	pub settings_guided_uptake_desc: &'static str,
	pub settings_guided_on: &'static str,
	pub settings_guided_off: &'static str,
	pub settings_tutor_voice: &'static str,
	pub settings_test_voice: &'static str,
	pub settings_speech_rate: &'static str,
	pub settings_turn_mode: &'static str,
	pub settings_mode_toggle: &'static str,
	pub settings_mode_ptt: &'static str,
	pub settings_mode_hands_free: &'static str,
	pub settings_silence_grace: &'static str,
	pub settings_mic_test_title: &'static str,
	pub settings_mic_test_desc: &'static str,
	pub settings_mic_input_device: &'static str,
	pub settings_mic_output_device: &'static str,
	pub settings_mic_device_none: &'static str,
	pub settings_mic_live_level: &'static str,
	pub settings_mic_status_silent: &'static str,
	pub settings_mic_status_quiet: &'static str,
	pub settings_mic_status_good: &'static str,
	pub settings_mic_status_loud: &'static str,
	pub settings_mic_record_btn: &'static str,
	pub settings_mic_stop_btn: &'static str,
	pub settings_mic_replay_raw_btn: &'static str,
	pub settings_mic_replay_norm_btn: &'static str,
	pub settings_mic_stop_playback_btn: &'static str,
	pub settings_mic_too_short: &'static str,
	pub settings_mic_hint_quiet: &'static str,
	pub settings_mic_hint_good: &'static str,
	pub settings_mic_hint_loud: &'static str,
	pub settings_mic_hint_silent: &'static str,
	pub settings_saved_status: &'static str,
	pub settings_test_voice_sample: &'static str,
	pub settings_test_voice_sample_uk: &'static str,
	pub settings_sec_updates: &'static str,
	pub settings_updates_desc: &'static str,
	pub settings_auto_check_updates: &'static str,
	pub settings_check_updates_btn: &'static str,
	pub settings_checking_updates: &'static str,
	pub settings_up_to_date: &'static str,
	pub settings_download_update_btn: &'static str,
	pub settings_extracting_update: &'static str,
	pub settings_restart_update_btn: &'static str,
	pub settings_open_releases_btn: &'static str,
	pub settings_view_release_notes_btn: &'static str,
	pub settings_retry_update_btn: &'static str,
	pub settings_local_build_badge: &'static str,
	pub settings_local_build_note: &'static str,
	pub update_err_network: &'static str,
	pub update_err_rate_limited: &'static str,
	pub update_err_not_writable: &'static str,
	pub update_err_integrity: &'static str,
	pub update_err_apply_failed: &'static str,
	pub update_err_generic: &'static str,

	pub summary_title: &'static str,
	pub summary_subtitle_complete: &'static str,
	pub summary_subtitle_in_progress: &'static str,
	pub summary_stat_turns: &'static str,
	pub summary_stat_phrases: &'static str,
	pub summary_stat_uptake: &'static str,
	pub summary_stat_pronunciation: &'static str,
	pub summary_stat_retry_gain: &'static str,
	pub summary_sec_upgrades: &'static str,
	pub summary_no_upgrades: &'static str,
	pub summary_original_label: &'static str,
	pub summary_upgraded_label: &'static str,
	pub summary_sec_collocations: &'static str,
	pub summary_sec_weak_words: &'static str,
	pub summary_listen_btn: &'static str,
	pub summary_next_mission_btn: &'static str,
	pub summary_continue_btn: &'static str,
	pub summary_review_queue_btn: &'static str,

	pub warmup_title: &'static str,
	pub warmup_subtitle: &'static str,
	pub warmup_empty: &'static str,
	pub warmup_sample_btn: &'static str,
	pub warmup_import_btn: &'static str,
	pub warmup_practice_btn: &'static str,
	pub warmup_play_clip_btn: &'static str,
	pub warmup_playing_clip: &'static str,
	pub warmup_copy_path_hint: &'static str,
	pub sessions_clear_old_btn: &'static str,
	pub sessions_cancel_clear_btn: &'static str,
	pub reviews_subtitle: &'static str,
	pub reviews_howto_banner: &'static str,
	pub reviews_empty: &'static str,
	pub reviews_empty_session: &'static str,
	pub reviews_clear_btn: &'static str,
	pub reviews_delete_item_btn: &'static str,
	pub reviews_step1_listen_btn: &'static str,
	pub reviews_step1_slow_btn: &'static str,
	pub reviews_step2_hold_speak_btn: &'static str,
	pub reviews_step2_recording_btn: &'static str,
	pub reviews_step2_toggle_speak_btn: &'static str,
	pub reviews_step2_toggle_recording_btn: &'static str,
	pub reviews_step2_scoring_label: &'static str,
	pub reviews_step3_rate_label: &'static str,
	pub reviews_focus_words_label: &'static str,
	pub reviews_queue_label: &'static str,
	pub reviews_word_tap_hint: &'static str,
	pub pron_guide_title: &'static str,
	pub pron_guide_subtitle: &'static str,
	pub pron_guide_normal_btn: &'static str,
	pub pron_guide_slow_btn: &'static str,
	pub pron_guide_replay_mine_btn: &'static str,
	pub pron_guide_play_anim_btn: &'static str,
	pub pron_guide_pause_anim_btn: &'static str,
	pub pron_guide_slow_anim_btn: &'static str,
	pub pron_guide_sec_phonemes: &'static str,
	pub pron_guide_sec_tongue: &'static str,
	pub pron_guide_sec_lips_jaw: &'static str,
	pub pron_guide_sec_airflow: &'static str,
	pub pron_guide_sec_tip: &'static str,
	pub pron_guide_voiced_pill: &'static str,
	pub pron_guide_voiceless_pill: &'static str,
	pub pron_guide_no_phonemes: &'static str,
	pub pron_guide_airflow_burst: &'static str,
	pub pron_guide_airflow_frication: &'static str,
	pub pron_guide_airflow_nasal: &'static str,
	pub pron_guide_airflow_lateral: &'static str,
	pub pron_guide_airflow_oral: &'static str,
	pub pron_guide_airflow_glottal: &'static str,
	pub pron_guide_stage_legend: &'static str,
	pub pron_guide_practice_tap_btn: &'static str,
	pub pron_guide_practice_tap_stop: &'static str,
	pub pron_guide_practice_hold_btn: &'static str,
	pub pron_guide_practice_hold_rec: &'static str,
	pub pron_guide_scoring_label: &'static str,
	pub pron_guide_replay_attempt_btn: &'static str,
	pub pron_guide_pass_hint: &'static str,
	pub pron_guide_retry_hint: &'static str,
	pub status_ready: &'static str,
	pub status_loading_models: &'static str,
	pub status_starting_engines: &'static str,
	pub status_listening_native: &'static str,
	pub status_demo_stopped: &'static str,
	pub status_session_deleted: &'static str,
	pub status_review_deleted: &'static str,
	pub status_review_rated: &'static str,
	pub status_recording_cancelled: &'static str,
	pub status_replaying_turn: &'static str,
	pub status_retry_cancelled: &'static str,
	pub status_mission_extended: &'static str,
	pub dock_backchain_label: &'static str,
	pub dock_chorus_btn: &'static str,
	pub pron_hvpt_title: &'static str,
	pub pron_hvpt_subtitle: &'static str,
	pub sprint_title: &'static str,
	pub sprint_subtitle: &'static str,
	pub sprint_topic_label: &'static str,
	pub sprint_preset_label: &'static str,
	pub sprint_start_btn: &'static str,
	pub sprint_stop_btn: &'static str,
	pub sprint_scoring_label: &'static str,
	pub sprint_ae_title: &'static str,
	pub sprint_progression_title: &'static str,
	pub sprint_save_island_btn: &'static str,
	pub sprint_island_saved_badge: &'static str,
	pub sprint_reset_btn: &'static str,
	pub sprint_listen_upgrade_btn: &'static str,

	pub setup_title: &'static str,
	pub setup_subtitle: &'static str,
	pub setup_titlebar_pill: &'static str,
	pub setup_core_section: &'static str,
	pub setup_mirror_label: &'static str,
	pub setup_mirror_auto: &'static str,
	pub setup_mirror_fast: &'static str,
	pub setup_mirror_official: &'static str,
	pub setup_mirror_hint: &'static str,
	pub setup_start_btn: &'static str,
	pub setup_resume_btn: &'static str,
	pub setup_pause_btn: &'static str,
	pub setup_retry_btn: &'static str,
	pub setup_rescan_btn: &'static str,
	pub setup_open_setup_btn: &'static str,
	pub setup_paused_notice: &'static str,
	pub setup_overall_progress_label: &'static str,
	pub setup_current_file_label: &'static str,
	pub setup_phase_probing: &'static str,
	pub setup_phase_resolving: &'static str,
	pub setup_phase_downloading: &'static str,
	pub setup_phase_extracting: &'static str,
	pub setup_status_installed: &'static str,
	pub setup_status_downloading: &'static str,
	pub setup_status_extracting: &'static str,
	pub setup_status_paused: &'static str,
	pub setup_status_partial: &'static str,
	pub setup_status_pending: &'static str,
	pub setup_status_failed: &'static str,
	pub setup_core_ready_badge: &'static str,
	pub setup_missing_core_hint: &'static str,
	pub setup_settings_download_missing_btn: &'static str,
	pub setup_retry_load_engines_btn: &'static str,

	pub course_title: &'static str,
	pub course_subtitle: &'static str,
	pub course_back_to_chat: &'static str,
	pub course_track_us: &'static str,
	pub course_track_uk: &'static str,
	pub course_progress_label: &'static str,
	pub course_units_label: &'static str,
	pub course_drills_label: &'static str,
	pub course_rule_label: &'static str,
	pub course_notation_label: &'static str,
	pub course_coaching_label: &'static str,
	pub course_source_label: &'static str,
	pub course_listen_btn: &'static str,
	pub course_slow_btn: &'static str,
	pub course_record_btn: &'static str,
	pub course_stop_btn: &'static str,
	pub course_scoring_label: &'static str,
	pub course_replay_mine_btn: &'static str,
	pub course_next_drill_btn: &'static str,
	pub course_next_unit_btn: &'static str,
	pub course_passed_badge: &'static str,
	pub course_try_again_badge: &'static str,
	pub course_contour_expected_rising: &'static str,
	pub course_contour_expected_falling: &'static str,
	pub course_contour_matched: &'static str,
	pub course_contour_mismatch: &'static str,
	pub course_observed_label: &'static str,
	pub course_words_hint: &'static str,
	pub course_licenses_btn: &'static str,
	pub course_licenses_title: &'static str,
	pub course_reset_progress_btn: &'static str,
	pub course_reset_confirm_btn: &'static str,
}

pub const ZH_TW: Strings = Strings {
	app_title: "Roarel",
	new_mission_btn: "+ 新對話",
	nav_due_reviews: "弱項複習",
	nav_accent_course: "口音系統課",
	nav_fluency_sprint: "4/3/2 流暢衝刺",
	nav_warmup: "熱身素材",
	nav_settings: "設定",
	sidebar_empty_chat: "新對話",
	sidebar_warmup_tag: "熱身素材",
	sidebar_bucket_today: "今天",
	sidebar_bucket_yesterday: "昨天",
	sidebar_bucket_last_7_days: "過去 7 天",
	sidebar_bucket_earlier: "更早",
	sidebar_confirm_delete: "確認刪除",
	sidebar_no_sessions: "尚無對話紀錄",
	sidebar_audio_ready: "音訊就緒",
	audio_hw_headless: "無音訊裝置",

	turn_listening: "聆聽中",
	turn_speaking: "導師說話中",
	turn_thinking: "思考中",
	turn_ready: "就緒",
	finish_summary_btn: "結束並總結",
	mock_mode_banner: "目前為模擬模式：請在 config.toml 將 active_profile 設為 \"offline_rtx4080\" 以啟用離線語音辨識。",
	cancel_esc: "取消 (Esc)",
	close_esc: "關閉 (Esc)",
	mission_complete_banner: "本回合任務已達標！建議檢視本次總結，或再加練 3 回合。",
	view_summary_btn: "檢視總結",
	continue_3_turns_btn: "再練 3 回合",

	mission_brief_badge: "任務簡報",
	mission_goal_label: "本輪目標",
	target_phrases_label: "目標片語與例句",
	worked_example_listen: "試聽",
	starter_prompt_label: "開場提問",
	begin_with_ai_btn: "由 AI 導師開場",
	mission_tip_body: "按空白鍵開始／結束說話，或在下方輸入英文。AI 導師會語音回覆，右側即時產出發音與文法診斷。",
	hero_warmup_btn: "3 分鐘熱身",
	hero_simulate_btn: "模擬範例回合",
	fsrs_review_tag: "FSRS 複習",
	active_targets_strip_label: "本輪目標片語",
	brief_sub_scenario_label: "選擇子情境",
	brief_shuffle_btn: "隨機換題",
	brief_context_label: "情境背景",
	leetcode_input_label: "指定 LeetCode 題目（題號、題名或自訂題目）",
	leetcode_input_placeholder: "輸入題號或題名，例如 146、LRU Cache、560 Subarray Sum Equals K...",
	leetcode_apply_btn: "套用題目",
	leetcode_random_btn: "盲抽一題",
	leetcode_curated_label: "精選高頻面試題庫",
	leetcode_style_label: "面試官風格",
	leetcode_roadmap_label: "口說技術面試四階段",
	leetcode_statement_label: "題目重點",
	leetcode_custom_badge: "自訂 LeetCode 題目",
	leetcode_curated_badge: "精選題庫",
	leetcode_filter_all: "全部",
	leetcode_begin_btn: "由 AI 面試官出題開場",
	leetcode_tip_body: "像真實白板面試一樣邊想邊講：先確認限制與邊界，再從暴力解推導最佳解與 Big-O 複雜度，最後口頭 dry-run。",
	sysdesign_input_label: "指定系統設計題目（題名或自訂架構需求）",
	sysdesign_input_placeholder: "例如：Rate Limiter、WhatsApp、分散式排程系統...",
	sysdesign_apply_btn: "套用題目",
	sysdesign_random_btn: "盲抽一題",
	sysdesign_level_label: "面試職級深度",
	sysdesign_curated_label: "經典系統設計題庫",
	sysdesign_roadmap_label: "系統設計口說四階段",
	sysdesign_statement_label: "設計需求",
	sysdesign_custom_badge: "自訂系統設計",
	sysdesign_curated_badge: "經典題庫",
	sysdesign_begin_btn: "由架構面試官出題開場",
	sysdesign_tip_body: "先釐清功能與規模估算，再定 API 與高階架構，主動討論分片、快取與故障容錯權衡。",
	custom_roleplay_input_label: "用一句話描述想練的任何情境",
	custom_roleplay_placeholder: "例如：明天要跟德國客戶談報價、在機場處理行李遺失...",
	custom_roleplay_generate_btn: "生成專屬情境",
	custom_roleplay_generating_btn: "正在設計情境與片語...",
	custom_roleplay_presets_label: "靈感範例（點擊直接填入）",
	custom_roleplay_begin_btn: "開始自訂情境對話",
	custom_roleplay_tip_body: "AI 會依你的描述客製角色立場、開場提問與 3 組實用表達，離線也能立即開練。",
	curveball_auto_on: "突發追問：開啟",
	curveball_auto_off: "突發追問：關閉",
	curveball_throw_btn: "丟出突發狀況",
	curveball_active_badge: "突發狀況",
	scratchpad_toggle_btn: "白板草稿",
	scratchpad_title: "面試口說白板（記限制、不變量、Big-O 或 QPS 估算）",
	scratchpad_placeholder: "邊想邊記關鍵重點，例如：n <= 1e5, HashMap + DLL -> O(1)...",
	scratchpad_clear_btn: "清空",
	rubric_section_title: "技術面試四維評分卡",
	rubric_overall_label: "綜合面試表現",
	debrief_generate_btn: "生成 AI 深度面試講評",
	debrief_generating_btn: "AI 面試官撰寫講評中...",
	debrief_strengths_label: "面試亮點",
	debrief_gaps_label: "待補強缺口",
	debrief_model_answer_label: "30 秒英文高分總結示範",

	ai_tutor_label: "AI 導師",
	ai_tutor_speaking: "AI 導師 · 語音回覆中...",
	ai_tutor_replay_btn: "再念一次",
	you_text_meta: "你 · 文字",
	composer_placeholder: "輸入英文回覆，或點擊空白處按空白鍵開關說話...",
	composer_placeholder_focused: "輸入你的英文回覆...",
	ptt_loading: "模型載入中...",
	ptt_listening: "錄音中... 放開送出",
	ptt_hold_to_speak: "按住說話 (Space)",
	toggle_click_to_speak: "點擊說話 (Space)",
	toggle_listening_tap_send: "錄音中 · 再按送出 (Space)",
	hf_auto_listening_btn: "免持自動收音 (VAD)",
	hf_recording_btn: "免持聆聽中...",
	stop_ai_btn: "中斷導師",
	stop_demo_btn: "停止示範",
	stop_short_btn: "停止",
	enter_hint: "Enter",
	send_btn: "送出",

	header_coach_drawer_btn: "教練診斷",
	coach_pane_collapse_btn: "收合",
	inline_upgrade_label: "建議說法",
	inline_natural_label: "更道地",
	inline_practice_btn: "跟讀練習",
	inline_practice_again_btn: "再練一次",
	inline_details_btn: "詳情",
	inline_done_badge: "已內化",
	practice_dock_badge: "跟讀內化練習",
	practice_dock_back_btn: "回到對話 (Esc)",
	practice_dock_listen_btn: "聽母語示範",
	practice_dock_slow_btn: "慢速 0.75x",
	practice_dock_scoring: "正在分析你的跟讀發音...",
	practice_dock_mastered_btn: "熟練 ✓",
	practice_dock_tap_speak: "開始跟讀 (Space)",
	practice_dock_tap_stop: "錄音中 · 再按評分 (Space)",
	practice_dock_hold_speak: "按住跟讀 (Space)",

	coach_pane_title: "教練診斷",
	coach_how_it_works: "主動學習循環",
	guide_step1_title: "1. 開口說或輸入",
	guide_step1_body: "按空白鍵開始／結束說英文，或輸入文字與 AI 導師對話。",
	guide_step2_title: "2. 檢視重點修正",
	guide_step2_body: "系統會標出關鍵文法修正、道地片語與需要加強的單字發音。",
	guide_step3_title: "3. 聽示範、跟讀與自評",
	guide_step3_body: "先聽母語示範再跟讀打分，最後用 FSRS 評分排入複習計畫。",
	status_pending: "排隊中",
	status_analyzing: "分析中...",
	status_failed: "分析失敗",
	replay_audio_btn: "重播錄音",
	retry_analysis_btn: "重新分析",
	stage_analyzing: "診斷中",
	stage_needs_uptake: "待內化",
	stage_drilled: "已跟讀",
	stage_mastered: "已掌握",
	section_focus_fix: "本回合重點修正",
	section_uptake_loop: "內化跟讀循環",
	step1_listen_native: "1. 聽母語示範",
	step2_repeat_score: "2. 跟讀並打分",
	step3_rate_mastery: "3. 掌握度自評",
	mark_understood_btn: "已理解",
	compare_pitch_btn: "比對語調曲線",
	tab_grammar: "文法修正",
	tab_casual: "日常口語",
	tab_workplace: "職場專業",
	toggle_more_details: "展開詳細分析",
	toggle_hide_details: "收合詳細分析",
	section_native_rewrites: "母語道地改寫",
	section_grammar_diff: "文法對照",
	section_prosody_accent: "韻律與口音",
	section_shadowing_pitch: "跟讀語調比對",
	section_word_scores: "逐字發音評分",
	label_casual: "日常口語",
	label_workplace: "職場專業",
	pitch_native: "母語示範",
	pitch_learner: "你的語調",
	fsrs_again: "生疏",
	fsrs_good: "熟練",
	fsrs_easy: "輕鬆",
	no_grammar_issues: "這句文法自然正確，可以直接練習道地口語改寫！",

	settings_title: "設定",
	settings_subtitle: "自訂介面語言、任務節奏與語音互動偏好",
	settings_back_to_chat: "← 返回對話 (Esc)",
	settings_nav_general: "一般與語言",
	settings_nav_voice: "口音與語音",
	settings_nav_recording: "錄音與收音",
	settings_nav_learning: "學習與任務",
	settings_nav_updates: "更新與關於",
	settings_target_accent: "目標口音",
	settings_target_accent_desc: "切換美式或英式（RP）發音示範、道地改寫與 3D 舌位教學",
	accent_us_label: "美式英語 (US)",
	accent_uk_label: "英式英語 (UK RP)",
	accent_us_short: "美式 US",
	accent_uk_short: "英式 UK",
	settings_scenario_label: "練習場景",
	settings_scenario_desc: "選擇 AI 導師的對話情境與目標片語組",
	settings_sec_language: "介面語言",
	settings_language_desc: "即時切換介面顯示語言（繁體中文、简体中文、English）",
	settings_sec_storage: "對話紀錄管理",
	settings_storage_desc: "清理非當前對話的歷史紀錄與本機錄音檔，保留目前對話。",
	settings_storage_none: "目前沒有其他舊對話可清理。",
	settings_sec_runtime: "已下載模型與加速套件",
	settings_runtime_desc: "即時盤點 ./models/ 與 ./runtime/bin/ 的離線模型、檔案大小與硬體加速套件。",
	settings_runtime_accel_label: "加速套件與執行環境",
	settings_runtime_models_label: "本機已下載模型",
	settings_runtime_status_ok: "已就緒",
	settings_runtime_status_missing: "缺失",
	settings_mission_length: "每輪任務目標回合",
	settings_mission_length_desc: "完成指定對話回合數後自動提醒檢視總結",
	settings_proficiency: "目前英文程度",
	settings_guided_uptake: "引導式內化提醒",
	settings_guided_uptake_desc: "每回合分析完成後，提醒先跟讀修正句再繼續對話",
	settings_guided_on: "已開啟",
	settings_guided_off: "已關閉",
	settings_tutor_voice: "AI 導師音色",
	settings_test_voice: "試聽音色",
	settings_speech_rate: "導師語速",
	settings_turn_mode: "錄音觸發方式",
	settings_mode_toggle: "點擊開關說話 (預設)",
	settings_mode_ptt: "按住空白鍵說話 (PTT)",
	settings_mode_hands_free: "免持自動收音 (VAD)",
	settings_silence_grace: "免持靜音等待時間",
	settings_mic_test_title: "麥克風與音量測試",
	settings_mic_test_desc: "檢查即時收音音量，並試錄對照原始錄音與增強重播音量。",
	settings_mic_input_device: "輸入裝置",
	settings_mic_output_device: "輸出裝置",
	settings_mic_device_none: "未偵測到音訊裝置",
	settings_mic_live_level: "即時輸入音量",
	settings_mic_status_silent: "無訊號",
	settings_mic_status_quiet: "偏小聲",
	settings_mic_status_good: "音量適中",
	settings_mic_status_loud: "過大爆音",
	settings_mic_record_btn: "開始試錄",
	settings_mic_stop_btn: "停止試錄",
	settings_mic_replay_raw_btn: "原音重播 (1.0x)",
	settings_mic_replay_norm_btn: "增強重播",
	settings_mic_stop_playback_btn: "停止播放",
	settings_mic_too_short: "試錄時間太短（至少 0.2 秒），請再試一次。",
	settings_mic_hint_quiet: "錄音訊號偏小，建議提高系統麥克風增益或靠近麥克風；重播對話時會自動適度增強音量。",
	settings_mic_hint_good: "收音音量在理想範圍（目標約 -20 dBFS），與導師語音音量一致。",
	settings_mic_hint_loud: "峰值接近爆音，建議稍微調低系統麥克風增益或離麥克風遠一點。",
	settings_mic_hint_silent: "未偵測到有效語音，請確認系統預設麥克風是否開啟或被靜音。",
	settings_saved_status: "設定已自動儲存",
	settings_test_voice_sample: "Hi! I'm Roarel, your English speaking coach. Ready when you are.",
	settings_test_voice_sample_uk: "Hello! I'm Roarel, your British English speaking coach. Shall we get started?",
	settings_sec_updates: "應用程式更新",
	settings_updates_desc: "從 GitHub Releases 檢查並下載可攜版更新（保留本機設定、對話與模型）",
	settings_auto_check_updates: "啟動時自動檢查更新",
	settings_check_updates_btn: "檢查更新",
	settings_checking_updates: "檢查中...",
	settings_up_to_date: "已是最新版本",
	settings_download_update_btn: "下載更新",
	settings_extracting_update: "正在解壓縮並驗證完整性...",
	settings_restart_update_btn: "重啟並更新",
	settings_open_releases_btn: "前往 GitHub Releases",
	settings_view_release_notes_btn: "更新說明",
	settings_retry_update_btn: "重試",
	settings_local_build_badge: "本機建置",
	settings_local_build_note: "自動下載更新僅於 GitHub Release 正式版啟用。你仍可開啟 Releases 頁面手動下載最新版本。",
	update_err_network: "無法連線至 GitHub，請檢查網路狀態。",
	update_err_rate_limited: "GitHub API 暫時限流，請稍後再試。",
	update_err_not_writable: "程式目錄無法寫入，請改用手動下載更新。",
	update_err_integrity: "更新檔案校驗失敗，已中止安裝以保護本機程式。",
	update_err_apply_failed: "啟動更新程序失敗，請稍後重試或手動下載。",
	update_err_generic: "更新過程發生錯誤，請稍後再試。",

	summary_title: "本次練習總結",
	summary_subtitle_complete: "任務達標！回顧本輪升級表達並鞏固記憶",
	summary_subtitle_in_progress: "目前進度快照——你隨時可以繼續完成剩餘回合",
	summary_stat_turns: "完成回合",
	summary_stat_phrases: "活用目標片語",
	summary_stat_uptake: "完成內化跟讀",
	summary_stat_pronunciation: "平均發音",
	summary_stat_retry_gain: "最佳跟讀進步",
	summary_sec_upgrades: "關鍵表達升級",
	summary_no_upgrades: "目前尚未產生改寫紀錄，完成對話診斷後會顯示於此。",
	summary_original_label: "原句",
	summary_upgraded_label: "升級說法",
	summary_sec_collocations: "已收錄片語搭配",
	summary_sec_weak_words: "建議加強發音的單字",
	summary_listen_btn: "試聽",
	summary_next_mission_btn: "開始下一個任務",
	summary_continue_btn: "繼續本輪練習",
	summary_review_queue_btn: "開啟複習佇列",

	warmup_title: "3 分鐘熱身素材",
	warmup_subtitle: "離線 ffmpeg 音訊切片與本機熱身卡生成",
	warmup_empty: "目前還沒有熱身卡。點選「產生範例熱身」，或複製本機 .mp4/.mp3/.wav/.txt 檔案路徑後點選「從剪貼簿匯入」。",
	warmup_sample_btn: "產生範例熱身",
	warmup_import_btn: "從剪貼簿匯入",
	warmup_practice_btn: "練習這個主題",
	warmup_play_clip_btn: "播放 8 秒片段",
	warmup_playing_clip: "正在播放 8 秒熱身音訊片段...",
	warmup_copy_path_hint: "請先複製本機 .mp4/.mp3/.wav/.txt 檔案路徑，再點選匯入。",
	sessions_clear_old_btn: "清理舊紀錄",
	sessions_cancel_clear_btn: "取消",
	reviews_subtitle: "依記憶曲線排程的弱項單字、片語搭配與文法句型",
	reviews_howto_banner: "使用方式：1. 聽整句母語示範 → 2. 點擊「開始跟讀整句」或按空白鍵開關錄音 → 3. 看即時發音評分並標記掌握度",
	reviews_empty: "目前沒有到期的 FSRS 複習項目，繼續對話並評分卡片即可累積！",
	reviews_empty_session: "目前這個對話沒有待複習的句子。先與 AI 導師對話，系統會自動收錄需要加強的完整句子！",
	reviews_clear_btn: "清空複習",
	reviews_delete_item_btn: "移除",
	reviews_step1_listen_btn: "1. 聽整句示範",
	reviews_step1_slow_btn: "慢速 0.75x",
	reviews_step2_hold_speak_btn: "2. 按住跟讀整句 (Space)",
	reviews_step2_recording_btn: "錄音中... 放開送出評分",
	reviews_step2_toggle_speak_btn: "2. 開始跟讀整句 (Space)",
	reviews_step2_toggle_recording_btn: "錄音中 · 再按送出評分 (Space)",
	reviews_step2_scoring_label: "正在辨識並分析整句發音...",
	reviews_step3_rate_label: "3. 標記掌握度（排入記憶曲線）",
	reviews_focus_words_label: "重點發音單字（點選看 3D 舌位）",
	reviews_queue_label: "待複習句子清單",
	reviews_word_tap_hint: "點任一單字可開啟 3D 舌位與嘴型指導",
	pron_guide_title: "互動式 3D 發音指導",
	pron_guide_subtitle: "點擊任意音素檢視舌位、唇形與氣流，支援常速與慢速對照",
	pron_guide_normal_btn: "正常發音",
	pron_guide_slow_btn: "慢速 0.65x",
	pron_guide_replay_mine_btn: "重播我的發音",
	pron_guide_play_anim_btn: "播放單字動畫",
	pron_guide_pause_anim_btn: "暫停",
	pron_guide_slow_anim_btn: "慢速動畫 0.5x",
	pron_guide_sec_phonemes: "音素拆解（點擊切換）",
	pron_guide_sec_tongue: "舌位與口腔形狀",
	pron_guide_sec_lips_jaw: "唇形與下巴",
	pron_guide_sec_airflow: "氣流與聲帶",
	pron_guide_sec_tip: "華語母語者發音要訣",
	pron_guide_voiced_pill: "聲帶振動 · 有聲",
	pron_guide_voiceless_pill: "無聲氣流",
	pron_guide_no_phonemes: "找不到此單字的音素拆解，可直接試聽標準發音。",
	pron_guide_airflow_burst: "爆破氣流",
	pron_guide_airflow_frication: "摩擦氣流",
	pron_guide_airflow_nasal: "鼻腔共鳴",
	pron_guide_airflow_lateral: "舌側氣流",
	pron_guide_airflow_oral: "口腔共振",
	pron_guide_airflow_glottal: "聲門氣流",
	pron_guide_stage_legend: "紅：舌位 · 黃：發音點 · 藍：氣流",
	pron_guide_practice_tap_btn: "試唸評分 (Space)",
	pron_guide_practice_tap_stop: "錄音中 · 再按評分 (Space)",
	pron_guide_practice_hold_btn: "按住試唸 (Space)",
	pron_guide_practice_hold_rec: "錄音中... 放開評分",
	pron_guide_scoring_label: "正在分析單字發音與逐音素準確度...",
	pron_guide_replay_attempt_btn: "聽剛才錄音",
	pron_guide_pass_hint: "發音清楚達標！可以直接練習下一個字。",
	pron_guide_retry_hint: "已自動對焦最弱音素，對照下方 3D 舌位再試一次！",
	status_ready: "就緒 · 按空白鍵開始／結束說話或在下方輸入",
	status_loading_models: "正在載入離線 AI 模型...",
	status_starting_engines: "正在啟動離線 AI 引擎...",
	status_listening_native: "正在播放母語示範語音...",
	status_demo_stopped: "已停止示範語音播放。",
	status_session_deleted: "已刪除該筆練習紀錄。",
	status_review_deleted: "已移除該複習句子",
	status_review_rated: "已更新複習進度",
	status_recording_cancelled: "已取消錄音",
	status_replaying_turn: "正在重播你的原音錄音...",
	status_retry_cancelled: "已取消跟讀打分。",
	status_mission_extended: "本輪任務已增加 3 回合，繼續保持節奏！",
	dock_backchain_label: "倒推練句（由尾往頭建立流暢度）",
	dock_chorus_btn: "同步合唱 0.85x",
	pron_hvpt_title: "HVPT 多聲優最小對立組",
	pron_hvpt_subtitle: "每次點擊自動輪換不同母語聲優，強化辨音與發音邊界",
	sprint_title: "4/3/2 + AE 流暢度衝刺",
	sprint_subtitle: "同一主題分三輪限時壓縮重講 + 輪間精準升級（Tran & Saito 2024），練成可重複使用的個人對話島嶼",
	sprint_topic_label: "選擇衝刺主題",
	sprint_preset_label: "時間壓縮節奏",
	sprint_start_btn: "開始本輪錄音 (Space)",
	sprint_stop_btn: "結束並即時分析 (Space)",
	sprint_scoring_label: "正在計算 CAF 流暢度指標（WPM、MLR、停頓）與輪間精準升級...",
	sprint_ae_title: "輪間精準升級（下一輪直接套用）",
	sprint_progression_title: "三輪流暢度進化曲線",
	sprint_save_island_btn: "存為對話島嶼 (FSRS)",
	sprint_island_saved_badge: "已存入 FSRS 對話島嶼 ✓",
	sprint_reset_btn: "重新開始三輪",
	sprint_listen_upgrade_btn: "聽母語示範",

	setup_title: "首次啟動初始化",
	setup_subtitle: "下載離線語音執行環境與核心 AI 模型（支援鏡像自動測速與斷點續傳）",
	setup_titlebar_pill: "需要初始化",
	setup_core_section: "核心執行環境與必備模型",
	setup_mirror_label: "下載線路",
	setup_mirror_auto: "自動測速",
	setup_mirror_fast: "加速鏡像",
	setup_mirror_official: "官方直連",
	setup_mirror_hint: "自動測速會比較 hf-mirror / jsDelivr / gh-proxy 與官方源，失敗時自動切換並從斷點續傳。",
	setup_start_btn: "開始初始化下載",
	setup_resume_btn: "繼續斷點續傳",
	setup_pause_btn: "暫停下載",
	setup_retry_btn: "重試並續傳",
	setup_rescan_btn: "重新掃描磁碟",
	setup_open_setup_btn: "開啟初始化畫面",
	setup_paused_notice: "已暫停下載。已下載的部分檔案（.part）已保留於本機，隨時可從斷點繼續。",
	setup_overall_progress_label: "整體進度",
	setup_current_file_label: "目前檔案",
	setup_phase_probing: "正在測試最快下載鏡像...",
	setup_phase_resolving: "正在解析最新 Release 下載連結...",
	setup_phase_downloading: "正在下載",
	setup_phase_extracting: "正在解壓縮執行環境...",
	setup_status_installed: "已安裝",
	setup_status_downloading: "下載中",
	setup_status_extracting: "解壓中",
	setup_status_paused: "已暫停",
	setup_status_partial: "部分已下載",
	setup_status_pending: "待下載",
	setup_status_failed: "失敗",
	setup_core_ready_badge: "核心執行環境與模型已完整安裝",
	setup_missing_core_hint: "偵測到缺少必要執行環境或核心模型，請先完成下載後再啟動離線引擎。",
	setup_settings_download_missing_btn: "下載 / 補齊缺失套件",
	setup_retry_load_engines_btn: "重新載入引擎",

	course_title: "雙口音系統發音課",
	course_subtitle: "超音段優先：依序精練美式（US）或英式（UK RP）語調、重音、連音與核心音素",
	course_back_to_chat: "← 返回對話 (Esc)",
	course_track_us: "美式口音課程 (US)",
	course_track_uk: "英式口音課程 (UK RP)",
	course_progress_label: "課程進度",
	course_units_label: "單元列表",
	course_drills_label: "本單元練習",
	course_rule_label: "核心發音規則",
	course_notation_label: "語調與連音標記",
	course_coaching_label: "發音要領",
	course_source_label: "教材來源",
	course_listen_btn: "聽母語示範",
	course_slow_btn: "慢速 0.75x",
	course_record_btn: "開始朗讀評分 (Space)",
	course_stop_btn: "錄音中 · 再按評分 (Space)",
	course_scoring_label: "正在分析逐字發音與句尾語調曲線...",
	course_replay_mine_btn: "重播我的錄音",
	course_next_drill_btn: "下一個練習 →",
	course_next_unit_btn: "前往下一單元 →",
	course_passed_badge: "已達標 ✓",
	course_try_again_badge: "再試一次",
	course_contour_expected_rising: "目標語調：句尾上揚 ↗",
	course_contour_expected_falling: "目標語調：句尾下降 ↘",
	course_contour_matched: "語調吻合 ✓",
	course_contour_mismatch: "語調偏差",
	course_observed_label: "系統辨識",
	course_words_hint: "點擊任一單字可開啟 3D 舌位與嘴型指導",
	course_licenses_btn: "開放授權聲明",
	course_licenses_title: "課程內容開放授權與參考文獻",
	course_reset_progress_btn: "重設本口音進度",
	course_reset_confirm_btn: "確認重設",
};

pub const ZH_CN: Strings = Strings {
	app_title: "Roarel",
	new_mission_btn: "+ 新对话",
	nav_due_reviews: "薄弱复习",
	nav_accent_course: "口音系统课",
	nav_fluency_sprint: "4/3/2 流畅冲刺",
	nav_warmup: "热身素材",
	nav_settings: "设置",
	sidebar_empty_chat: "新对话",
	sidebar_warmup_tag: "热身素材",
	sidebar_bucket_today: "今天",
	sidebar_bucket_yesterday: "昨天",
	sidebar_bucket_last_7_days: "过去 7 天",
	sidebar_bucket_earlier: "更早",
	sidebar_confirm_delete: "确认删除",
	sidebar_no_sessions: "暂无对话记录",
	sidebar_audio_ready: "音频就绪",
	audio_hw_headless: "无音频设备",

	turn_listening: "聆听中",
	turn_speaking: "导师说话中",
	turn_thinking: "思考中",
	turn_ready: "就绪",
	finish_summary_btn: "结束并总结",
	mock_mode_banner: "当前为模拟模式：请在 config.toml 中将 active_profile 设为 \"offline_rtx4080\" 以启用离线语音识别。",
	cancel_esc: "取消 (Esc)",
	close_esc: "关闭 (Esc)",
	mission_complete_banner: "本轮任务已达标！建议查看本次总结，或再加练 3 回合。",
	view_summary_btn: "查看总结",
	continue_3_turns_btn: "再练 3 回合",

	mission_brief_badge: "任务简报",
	mission_goal_label: "本轮目标",
	target_phrases_label: "目标表达与例句",
	worked_example_listen: "试听",
	starter_prompt_label: "开场提问",
	begin_with_ai_btn: "由 AI 导师开场",
	mission_tip_body: "按空格键开始／结束说话，或在下方输入英文。AI 导师会语音回复，右侧实时生成发音与语法诊断。",
	hero_warmup_btn: "3 分钟热身",
	hero_simulate_btn: "模拟示例回合",
	fsrs_review_tag: "FSRS 复习",
	active_targets_strip_label: "本轮目标表达",
	brief_sub_scenario_label: "选择子场景",
	brief_shuffle_btn: "随机换题",
	brief_context_label: "场景背景",
	leetcode_input_label: "指定 LeetCode 题目（题号、题名或自定义题目）",
	leetcode_input_placeholder: "输入题号或题名，例如 146、LRU Cache、560 Subarray Sum Equals K...",
	leetcode_apply_btn: "应用题目",
	leetcode_random_btn: "盲抽一题",
	leetcode_curated_label: "精选高频面试题库",
	leetcode_style_label: "面试官风格",
	leetcode_roadmap_label: "口语技术面试四阶段",
	leetcode_statement_label: "题目要点",
	leetcode_custom_badge: "自定义 LeetCode 题目",
	leetcode_curated_badge: "精选题库",
	leetcode_filter_all: "全部",
	leetcode_begin_btn: "由 AI 面试官出题开场",
	leetcode_tip_body: "像真实白板面试一样边想边说：先确认限制与边界，再从暴力解推导最优解与 Big-O 复杂度，最后口头 dry-run。",
	sysdesign_input_label: "指定系统设计题目（题名或自定义架构需求）",
	sysdesign_input_placeholder: "例如：Rate Limiter、WhatsApp、分布式调度系统...",
	sysdesign_apply_btn: "应用题目",
	sysdesign_random_btn: "盲抽一题",
	sysdesign_level_label: "面试职级深度",
	sysdesign_curated_label: "经典系统设计题库",
	sysdesign_roadmap_label: "系统设计口语四阶段",
	sysdesign_statement_label: "设计需求",
	sysdesign_custom_badge: "自定义系统设计",
	sysdesign_curated_badge: "经典题库",
	sysdesign_begin_btn: "由架构面试官出题开场",
	sysdesign_tip_body: "先厘清功能与规模估算，再定 API 与高层架构，主动讨论分片、缓存与故障容错权衡。",
	custom_roleplay_input_label: "用一句话描述想练的任何场景",
	custom_roleplay_placeholder: "例如：明天要跟德国客户谈报价、在机场处理行李丢失...",
	custom_roleplay_generate_btn: "生成专属场景",
	custom_roleplay_generating_btn: "正在设计场景与表达...",
	custom_roleplay_presets_label: "灵感示例（点击直接填入）",
	custom_roleplay_begin_btn: "开始自定义场景对话",
	custom_roleplay_tip_body: "AI 会按你的描述定制角色立场、开场提问与 3 组实用表达，离线也能立即开练。",
	curveball_auto_on: "突发追问：开启",
	curveball_auto_off: "突发追问：关闭",
	curveball_throw_btn: "抛出突发状况",
	curveball_active_badge: "突发状况",
	scratchpad_toggle_btn: "白板草稿",
	scratchpad_title: "面试口语白板（记限制、不变量、Big-O 或 QPS 估算）",
	scratchpad_placeholder: "边想边记关键要点，例如：n <= 1e5, HashMap + DLL -> O(1)...",
	scratchpad_clear_btn: "清空",
	rubric_section_title: "技术面试四维评分卡",
	rubric_overall_label: "综合面试表现",
	debrief_generate_btn: "生成 AI 深度面试讲评",
	debrief_generating_btn: "AI 面试官撰写讲评中...",
	debrief_strengths_label: "面试亮点",
	debrief_gaps_label: "待补强缺口",
	debrief_model_answer_label: "30 秒英文高分总结示范",

	ai_tutor_label: "AI 导师",
	ai_tutor_speaking: "AI 导师 · 语音回复中...",
	ai_tutor_replay_btn: "再读一遍",
	you_text_meta: "你 · 文字",
	composer_placeholder: "输入英文回复，或点击空白处按空格键开关说话...",
	composer_placeholder_focused: "输入你的英文回复...",
	ptt_loading: "模型加载中...",
	ptt_listening: "录音中... 松开发送",
	ptt_hold_to_speak: "按住说话 (Space)",
	toggle_click_to_speak: "点击说话 (Space)",
	toggle_listening_tap_send: "录音中 · 再按发送 (Space)",
	hf_auto_listening_btn: "免提自动收音 (VAD)",
	hf_recording_btn: "免提聆听中...",
	stop_ai_btn: "打断导师",
	stop_demo_btn: "停止示范",
	stop_short_btn: "停止",
	enter_hint: "Enter",
	send_btn: "发送",

	header_coach_drawer_btn: "教练诊断",
	coach_pane_collapse_btn: "收起",
	inline_upgrade_label: "建议说法",
	inline_natural_label: "更地道",
	inline_practice_btn: "跟读练习",
	inline_practice_again_btn: "再练一次",
	inline_details_btn: "详情",
	inline_done_badge: "已内化",
	practice_dock_badge: "跟读内化练习",
	practice_dock_back_btn: "回到对话 (Esc)",
	practice_dock_listen_btn: "听母语示范",
	practice_dock_slow_btn: "慢速 0.75x",
	practice_dock_scoring: "正在分析你的跟读发音...",
	practice_dock_mastered_btn: "熟练 ✓",
	practice_dock_tap_speak: "开始跟读 (Space)",
	practice_dock_tap_stop: "录音中 · 再按评分 (Space)",
	practice_dock_hold_speak: "按住跟读 (Space)",

	coach_pane_title: "教练诊断",
	coach_how_it_works: "主动学习闭环",
	guide_step1_title: "1. 开口说或输入",
	guide_step1_body: "按空格键开始／结束说英文，或输入文字与 AI 导师对话。",
	guide_step2_title: "2. 查看重点修正",
	guide_step2_body: "系统会标出关键语法修正、地道表达和需要加强的单词发音。",
	guide_step3_title: "3. 听示范、跟读与自评",
	guide_step3_body: "先听母语示范再跟读打分，最后用 FSRS 评分安排复习计划。",
	status_pending: "排队中",
	status_analyzing: "分析中...",
	status_failed: "分析失败",
	replay_audio_btn: "重播录音",
	retry_analysis_btn: "重新分析",
	stage_analyzing: "诊断中",
	stage_needs_uptake: "待内化",
	stage_drilled: "已跟读",
	stage_mastered: "已掌握",
	section_focus_fix: "本回合重点修正",
	section_uptake_loop: "内化跟读闭环",
	step1_listen_native: "1. 听母语示范",
	step2_repeat_score: "2. 跟读并打分",
	step3_rate_mastery: "3. 掌握度自评",
	mark_understood_btn: "已理解",
	compare_pitch_btn: "对比语调曲线",
	tab_grammar: "语法修正",
	tab_casual: "日常口语",
	tab_workplace: "职场专业",
	toggle_more_details: "展开详细分析",
	toggle_hide_details: "收起详细分析",
	section_native_rewrites: "母语地道改写",
	section_grammar_diff: "语法对照",
	section_prosody_accent: "韵律与口音",
	section_shadowing_pitch: "跟读语调对比",
	section_word_scores: "逐词发音评分",
	label_casual: "日常口语",
	label_workplace: "职场专业",
	pitch_native: "母语示范",
	pitch_learner: "你的语调",
	fsrs_again: "生疏",
	fsrs_good: "熟练",
	fsrs_easy: "轻松",
	no_grammar_issues: "这句语法自然准确，可以直接练习地道口语改写！",

	settings_title: "设置",
	settings_subtitle: "自定义界面语言、任务节奏与语音交互偏好",
	settings_back_to_chat: "← 返回对话 (Esc)",
	settings_nav_general: "常规与语言",
	settings_nav_voice: "口音与语音",
	settings_nav_recording: "录音与收音",
	settings_nav_learning: "学习与任务",
	settings_nav_updates: "更新与关于",
	settings_target_accent: "目标口音",
	settings_target_accent_desc: "切换美式或英式（RP）发音示范、地道改写与 3D 舌位教学",
	accent_us_label: "美式英语 (US)",
	accent_uk_label: "英式英语 (UK RP)",
	accent_us_short: "美式 US",
	accent_uk_short: "英式 UK",
	settings_scenario_label: "练习场景",
	settings_scenario_desc: "选择 AI 导师的对话情境与目标表达组",
	settings_sec_language: "界面语言",
	settings_language_desc: "即时切换界面显示语言（繁體中文、简体中文、English）",
	settings_sec_storage: "对话记录管理",
	settings_storage_desc: "清理非当前对话的历史记录与本地录音文件，保留当前对话。",
	settings_storage_none: "当前没有其他旧对话可清理。",
	settings_sec_runtime: "已下载模型与加速套件",
	settings_runtime_desc: "实时盘点 ./models/ 与 ./runtime/bin/ 的离线模型、文件大小与硬件加速套件。",
	settings_runtime_accel_label: "加速套件与运行环境",
	settings_runtime_models_label: "本地已下载模型",
	settings_runtime_status_ok: "已就绪",
	settings_runtime_status_missing: "缺失",
	settings_mission_length: "每轮任务目标回合",
	settings_mission_length_desc: "完成指定对话回合数后自动提醒查看总结",
	settings_proficiency: "当前英语水平",
	settings_guided_uptake: "引导式内化提醒",
	settings_guided_uptake_desc: "每回合分析完成后，提醒先跟读修正句再继续对话",
	settings_guided_on: "已开启",
	settings_guided_off: "已关闭",
	settings_tutor_voice: "AI 导师音色",
	settings_test_voice: "试听音色",
	settings_speech_rate: "导师语速",
	settings_turn_mode: "录音触发方式",
	settings_mode_toggle: "点击开关说话 (默认)",
	settings_mode_ptt: "按住空格键说话 (PTT)",
	settings_mode_hands_free: "免提自动收音 (VAD)",
	settings_silence_grace: "免提静音等待时间",
	settings_mic_test_title: "麦克风与音量测试",
	settings_mic_test_desc: "检查实时收音音量，并试录对照原始录音与增强重播音量。",
	settings_mic_input_device: "输入设备",
	settings_mic_output_device: "输出设备",
	settings_mic_device_none: "未检测到音频设备",
	settings_mic_live_level: "实时输入音量",
	settings_mic_status_silent: "无信号",
	settings_mic_status_quiet: "偏小声",
	settings_mic_status_good: "音量适中",
	settings_mic_status_loud: "过大爆音",
	settings_mic_record_btn: "开始试录",
	settings_mic_stop_btn: "停止试录",
	settings_mic_replay_raw_btn: "原音重播 (1.0x)",
	settings_mic_replay_norm_btn: "增强重播",
	settings_mic_stop_playback_btn: "停止播放",
	settings_mic_too_short: "试录时间太短（至少 0.2 秒），请再试一次。",
	settings_mic_hint_quiet: "录音信号偏小，建议提高系统麦克风增益或靠近麦克风；重播对话时会自动适度增强音量。",
	settings_mic_hint_good: "收音音量在理想范围（目标约 -20 dBFS），与导师语音音量一致。",
	settings_mic_hint_loud: "峰值接近爆音，建议稍微调低系统麦克风增益或离麦克风远一点。",
	settings_mic_hint_silent: "未检测到有效语音，请确认系统默认麦克风是否开启或被静音。",
	settings_saved_status: "设置已自动保存",
	settings_test_voice_sample: "Hi! I'm Roarel, your English speaking coach. Ready when you are.",
	settings_test_voice_sample_uk: "Hello! I'm Roarel, your British English speaking coach. Shall we get started?",
	settings_sec_updates: "应用程序更新",
	settings_updates_desc: "从 GitHub Releases 检查并下载便携版更新（保留本地设置、对话与模型）",
	settings_auto_check_updates: "启动时自动检查更新",
	settings_check_updates_btn: "检查更新",
	settings_checking_updates: "检查中...",
	settings_up_to_date: "已是最新版本",
	settings_download_update_btn: "下载更新",
	settings_extracting_update: "正在解压并验证完整性...",
	settings_restart_update_btn: "重启并更新",
	settings_open_releases_btn: "前往 GitHub Releases",
	settings_view_release_notes_btn: "更新说明",
	settings_retry_update_btn: "重试",
	settings_local_build_badge: "本地构建",
	settings_local_build_note: "自动下载更新仅在 GitHub Release 正式版中启用。你仍可打开 Releases 页面手动下载最新版本。",
	update_err_network: "无法连接至 GitHub，请检查网络状态。",
	update_err_rate_limited: "GitHub API 暂时限流，请稍后再试。",
	update_err_not_writable: "程序目录不可写入，请改用手动下载更新。",
	update_err_integrity: "更新文件校验失败，已中止安装以保护本地程序。",
	update_err_apply_failed: "启动更新程序失败，请稍后重试或手动下载。",
	update_err_generic: "更新过程发生错误，请稍后再试。",

	summary_title: "本次练习总结",
	summary_subtitle_complete: "任务达标！回顾本轮升级表达并巩固记忆",
	summary_subtitle_in_progress: "当前进度快照——你随时可以继续完成剩余回合",
	summary_stat_turns: "完成回合",
	summary_stat_phrases: "运用目标表达",
	summary_stat_uptake: "完成内化跟读",
	summary_stat_pronunciation: "平均发音",
	summary_stat_retry_gain: "最佳跟读提升",
	summary_sec_upgrades: "关键表达升级",
	summary_no_upgrades: "当前尚未生成改写记录，完成对话诊断后会显示在此处。",
	summary_original_label: "原句",
	summary_upgraded_label: "升级表达",
	summary_sec_collocations: "已收录搭配表达",
	summary_sec_weak_words: "建议加强发音的单词",
	summary_listen_btn: "试听",
	summary_next_mission_btn: "开始下一个任务",
	summary_continue_btn: "继续本轮练习",
	summary_review_queue_btn: "打开复习队列",

	warmup_title: "3 分钟热身素材",
	warmup_subtitle: "离线 ffmpeg 音频切片与本地热身卡生成",
	warmup_empty: "目前还没有热身卡。点击“生成示例热身”，或复制本地 .mp4/.mp3/.wav/.txt 文件路径后点击“从剪贴板导入”。",
	warmup_sample_btn: "生成示例热身",
	warmup_import_btn: "从剪贴板导入",
	warmup_practice_btn: "练习这个主题",
	warmup_play_clip_btn: "播放 8 秒片段",
	warmup_playing_clip: "正在播放 8 秒热身音频片段...",
	warmup_copy_path_hint: "请先复制本地 .mp4/.mp3/.wav/.txt 文件路径，再点击导入。",
	sessions_clear_old_btn: "清理旧记录",
	sessions_cancel_clear_btn: "取消",
	reviews_subtitle: "按记忆曲线排期的薄弱单词、常用搭配与语法句型",
	reviews_howto_banner: "使用方式：1. 听整句母语示范 → 2. 点击“开始跟读整句”或按空格键开关录音 → 3. 看实时发音评分并标记掌握度",
	reviews_empty: "当前没有到期的 FSRS 复习项目，继续对话并为卡片评分即可积累！",
	reviews_empty_session: "当前对话没有待复习的句子。先与 AI 导师对话，系统会自动收录需要加强的完整句子！",
	reviews_clear_btn: "清空复习",
	reviews_delete_item_btn: "移除",
	reviews_step1_listen_btn: "1. 听整句示范",
	reviews_step1_slow_btn: "慢速 0.75x",
	reviews_step2_hold_speak_btn: "2. 按住跟读整句 (Space)",
	reviews_step2_recording_btn: "录音中... 松开发送评分",
	reviews_step2_toggle_speak_btn: "2. 开始跟读整句 (Space)",
	reviews_step2_toggle_recording_btn: "录音中 · 再按发送评分 (Space)",
	reviews_step2_scoring_label: "正在识别并分析整句发音...",
	reviews_step3_rate_label: "3. 标记掌握度（排入记忆曲线）",
	reviews_focus_words_label: "重点发音单词（点击看 3D 舌位）",
	reviews_queue_label: "待复习句子清单",
	reviews_word_tap_hint: "点任一单词可打开 3D 舌位与嘴型指导",
	pron_guide_title: "交互式 3D 发音指导",
	pron_guide_subtitle: "点击任意音素查看舌位、唇形与气流，支持常速与慢速对照",
	pron_guide_normal_btn: "正常发音",
	pron_guide_slow_btn: "慢速 0.65x",
	pron_guide_replay_mine_btn: "重播我的发音",
	pron_guide_play_anim_btn: "播放单词动画",
	pron_guide_pause_anim_btn: "暂停",
	pron_guide_slow_anim_btn: "慢速动画 0.5x",
	pron_guide_sec_phonemes: "音素拆解（点击切换）",
	pron_guide_sec_tongue: "舌位与口腔形状",
	pron_guide_sec_lips_jaw: "唇形与下巴",
	pron_guide_sec_airflow: "气流与声带",
	pron_guide_sec_tip: "中文母语者发音要诀",
	pron_guide_voiced_pill: "声带振动 · 浊音",
	pron_guide_voiceless_pill: "清音无振动",
	pron_guide_no_phonemes: "未找到该单词的音素拆解，可直接试听标准发音。",
	pron_guide_airflow_burst: "爆破气流",
	pron_guide_airflow_frication: "摩擦气流",
	pron_guide_airflow_nasal: "鼻腔共鸣",
	pron_guide_airflow_lateral: "舌侧气流",
	pron_guide_airflow_oral: "口腔共振",
	pron_guide_airflow_glottal: "声门气流",
	pron_guide_stage_legend: "红：舌位 · 黄：发音点 · 蓝：气流",
	pron_guide_practice_tap_btn: "试念评分 (Space)",
	pron_guide_practice_tap_stop: "录音中 · 再按评分 (Space)",
	pron_guide_practice_hold_btn: "按住试念 (Space)",
	pron_guide_practice_hold_rec: "录音中... 松开评分",
	pron_guide_scoring_label: "正在分析单词发音与逐音素准确度...",
	pron_guide_replay_attempt_btn: "听刚才录音",
	pron_guide_pass_hint: "发音清晰达标！可以直接练习下一个词。",
	pron_guide_retry_hint: "已自动聚焦最弱音素，对照下方 3D 舌位再试一次！",
	status_ready: "就绪 · 按空格键开始／结束说话或在下方输入",
	status_loading_models: "正在加载离线 AI 模型...",
	status_starting_engines: "正在启动离线 AI 引擎...",
	status_listening_native: "正在播放母语示范语音...",
	status_demo_stopped: "已停止示范语音播放。",
	status_session_deleted: "已删除该条练习记录。",
	status_review_deleted: "已移除该复习句子",
	status_review_rated: "已更新复习进度",
	status_recording_cancelled: "已取消录音",
	status_replaying_turn: "正在重播你的原音录音...",
	status_retry_cancelled: "已取消跟读打分。",
	status_mission_extended: "本轮任务已增加 3 回合，继续保持节奏！",
	dock_backchain_label: "倒推练句（从尾到头建立流畅度）",
	dock_chorus_btn: "同步跟读 0.85x",
	pron_hvpt_title: "HVPT 多声优最小对立组",
	pron_hvpt_subtitle: "每次点击自动轮换不同母语声优，强化辨音与发音边界",
	sprint_title: "4/3/2 + AE 流畅度冲刺",
	sprint_subtitle: "同一主题分三轮限时压缩重讲 + 轮间精准升级（Tran & Saito 2024），沉淀为可复用的个人对话岛屿",
	sprint_topic_label: "选择冲刺主题",
	sprint_preset_label: "时间压缩节奏",
	sprint_start_btn: "开始本轮录音 (Space)",
	sprint_stop_btn: "结束并即时分析 (Space)",
	sprint_scoring_label: "正在计算 CAF 流畅度指标（WPM、MLR、停顿）与轮间精准升级...",
	sprint_ae_title: "轮间精准升级（下一轮直接套用）",
	sprint_progression_title: "三轮流畅度进化曲线",
	sprint_save_island_btn: "存为对话岛屿 (FSRS)",
	sprint_island_saved_badge: "已存入 FSRS 对话岛屿 ✓",
	sprint_reset_btn: "重新开始三轮",
	sprint_listen_upgrade_btn: "听母语示范",

	setup_title: "首次启动初始化",
	setup_subtitle: "下载离线语音运行环境与核心 AI 模型（支持镜像自动测速与断点续传）",
	setup_titlebar_pill: "需要初始化",
	setup_core_section: "核心运行环境与必备模型",
	setup_mirror_label: "下载线路",
	setup_mirror_auto: "自动测速",
	setup_mirror_fast: "加速镜像",
	setup_mirror_official: "官方直连",
	setup_mirror_hint: "自动测速会比较 hf-mirror / jsDelivr / gh-proxy 与官方源，失败时自动切换并从断点续传。",
	setup_start_btn: "开始初始化下载",
	setup_resume_btn: "继续断点续传",
	setup_pause_btn: "暂停下载",
	setup_retry_btn: "重试并续传",
	setup_rescan_btn: "重新扫描磁盘",
	setup_open_setup_btn: "打开初始化界面",
	setup_paused_notice: "已暂停下载。已下载的部分文件（.part）已保留在本地，随时可从断点继续。",
	setup_overall_progress_label: "总体进度",
	setup_current_file_label: "当前文件",
	setup_phase_probing: "正在测试最快下载镜像...",
	setup_phase_resolving: "正在解析最新 Release 下载链接...",
	setup_phase_downloading: "正在下载",
	setup_phase_extracting: "正在解压运行环境...",
	setup_status_installed: "已安装",
	setup_status_downloading: "下载中",
	setup_status_extracting: "解压中",
	setup_status_paused: "已暂停",
	setup_status_partial: "部分已下载",
	setup_status_pending: "待下载",
	setup_status_failed: "失败",
	setup_core_ready_badge: "核心运行环境与模型已完整安装",
	setup_missing_core_hint: "检测到缺少必要运行环境或核心模型，请先完成下载后再启动离线引擎。",
	setup_settings_download_missing_btn: "下载 / 补齐缺失套件",
	setup_retry_load_engines_btn: "重新加载引擎",

	course_title: "双口音系统发音课",
	course_subtitle: "超音段优先：循序精练美式（US）或英式（UK RP）语调、重音、连读与核心音素",
	course_back_to_chat: "← 返回对话 (Esc)",
	course_track_us: "美式口音课程 (US)",
	course_track_uk: "英式口音课程 (UK RP)",
	course_progress_label: "课程进度",
	course_units_label: "单元列表",
	course_drills_label: "本单元练习",
	course_rule_label: "核心发音规则",
	course_notation_label: "语调与连读标记",
	course_coaching_label: "发音要领",
	course_source_label: "教材来源",
	course_listen_btn: "听母语示范",
	course_slow_btn: "慢速 0.75x",
	course_record_btn: "开始朗读评分 (Space)",
	course_stop_btn: "录音中 · 再按评分 (Space)",
	course_scoring_label: "正在分析逐词发音与句尾语调曲线...",
	course_replay_mine_btn: "重播我的录音",
	course_next_drill_btn: "下一个练习 →",
	course_next_unit_btn: "前往下一单元 →",
	course_passed_badge: "已达标 ✓",
	course_try_again_badge: "再试一次",
	course_contour_expected_rising: "目标语调：句尾上扬 ↗",
	course_contour_expected_falling: "目标语调：句尾下降 ↘",
	course_contour_matched: "语调吻合 ✓",
	course_contour_mismatch: "语调偏差",
	course_observed_label: "系统识别",
	course_words_hint: "点击任一单词可打开 3D 舌位与嘴型指导",
	course_licenses_btn: "开放授权声明",
	course_licenses_title: "课程内容开放授权与参考文献",
	course_reset_progress_btn: "重置本口音进度",
	course_reset_confirm_btn: "确认重置",
};

pub const EN: Strings = Strings {
	app_title: "Roarel",
	new_mission_btn: "+ New chat",
	nav_due_reviews: "Review Queue",
	nav_accent_course: "Accent Course",
	nav_fluency_sprint: "4/3/2 Sprint",
	nav_warmup: "Warmup Library",
	nav_settings: "Settings",
	sidebar_empty_chat: "New chat",
	sidebar_warmup_tag: "Warmup",
	sidebar_bucket_today: "Today",
	sidebar_bucket_yesterday: "Yesterday",
	sidebar_bucket_last_7_days: "Previous 7 Days",
	sidebar_bucket_earlier: "Earlier",
	sidebar_confirm_delete: "Delete?",
	sidebar_no_sessions: "No conversations yet",
	sidebar_audio_ready: "Audio ready",
	audio_hw_headless: "No audio device",

	turn_listening: "Listening",
	turn_speaking: "Speaking",
	turn_thinking: "Thinking",
	turn_ready: "Ready",
	finish_summary_btn: "Finish & Summary",
	mock_mode_banner: "Mock mode active: set active_profile = \"offline_rtx4080\" in config.toml for real offline recognition.",
	cancel_esc: "Cancel (Esc)",
	close_esc: "Close (Esc)",
	mission_complete_banner: "Mission target reached! Review your summary or extend by 3 more turns.",
	view_summary_btn: "View Summary",
	continue_3_turns_btn: "+3 Turns",

	mission_brief_badge: "MISSION BRIEF",
	mission_goal_label: "Mission Goal",
	target_phrases_label: "Target Phrases & Worked Examples",
	worked_example_listen: "Listen",
	starter_prompt_label: "Opening Question",
	begin_with_ai_btn: "Start with AI Tutor",
	mission_tip_body: "Press Space to start or stop speaking, or type below. Your tutor replies aloud while Coach Diagnostics inspect every turn.",
	hero_warmup_btn: "3-Min Warmup",
	hero_simulate_btn: "Simulate Turn",
	fsrs_review_tag: "FSRS Review",
	active_targets_strip_label: "Target Phrases",
	brief_sub_scenario_label: "Pick a Sub-Scenario",
	brief_shuffle_btn: "Shuffle",
	brief_context_label: "Scene & Stakes",
	leetcode_input_label: "LeetCode Problem (number, title, or custom prompt)",
	leetcode_input_placeholder: "Type a number or title, e.g. 146, LRU Cache, 560 Subarray Sum Equals K...",
	leetcode_apply_btn: "Use Problem",
	leetcode_random_btn: "Random LC",
	leetcode_curated_label: "Curated Interview Classics",
	leetcode_style_label: "Interviewer Style",
	leetcode_roadmap_label: "Technical Interview Arc",
	leetcode_statement_label: "Problem Brief",
	leetcode_custom_badge: "Custom Problem",
	leetcode_curated_badge: "Curated",
	leetcode_filter_all: "All",
	leetcode_begin_btn: "Start Technical Interview",
	leetcode_tip_body: "Think aloud like a real coding interview: clarify constraints first, evolve brute force to optimal with Big-O complexity, then dry-run edge cases.",
	sysdesign_input_label: "System Design Prompt (classic or custom system)",
	sysdesign_input_placeholder: "e.g. Rate Limiter, WhatsApp, Distributed Job Scheduler...",
	sysdesign_apply_btn: "Use Topic",
	sysdesign_random_btn: "Random SD",
	sysdesign_level_label: "Interview Level",
	sysdesign_curated_label: "Curated System Design Classics",
	sysdesign_roadmap_label: "System Design Arc",
	sysdesign_statement_label: "Design Brief",
	sysdesign_custom_badge: "Custom Design",
	sysdesign_curated_badge: "Curated",
	sysdesign_begin_btn: "Start System Design",
	sysdesign_tip_body: "Clarify scope and scale first, lay out APIs and high-level components, then proactively weigh sharding, caching, and failure modes.",
	custom_roleplay_input_label: "Describe Any Scenario in One Line",
	custom_roleplay_placeholder: "e.g. Negotiate pricing with a German client, handle lost luggage...",
	custom_roleplay_generate_btn: "Generate Mission",
	custom_roleplay_generating_btn: "Generating...",
	custom_roleplay_presets_label: "Quick Ideas",
	custom_roleplay_begin_btn: "Start Custom Roleplay",
	custom_roleplay_tip_body: "Generates a tailored interlocutor persona, opening prompt, and 3 target phrases for your exact situation.",
	curveball_auto_on: "Curveballs: On",
	curveball_auto_off: "Curveballs: Off",
	curveball_throw_btn: "Throw Curveball",
	curveball_active_badge: "Curveball Twist",
	scratchpad_toggle_btn: "Scratchpad",
	scratchpad_title: "Interview Scratchpad (constraints, invariants, Big-O, or QPS notes)",
	scratchpad_placeholder: "Jot down key constraints, invariants, or complexity while speaking...",
	scratchpad_clear_btn: "Clear",
	rubric_section_title: "Technical Interview Rubric",
	rubric_overall_label: "Overall Interview Signal",
	debrief_generate_btn: "Generate AI Interview Debrief",
	debrief_generating_btn: "Generating Debrief...",
	debrief_strengths_label: "Strengths",
	debrief_gaps_label: "Gaps to Close",
	debrief_model_answer_label: "30-Second Executive Model Answer",

	ai_tutor_label: "AI Tutor",
	ai_tutor_speaking: "AI Tutor · speaking...",
	ai_tutor_replay_btn: "Read Again",
	you_text_meta: "You · text",
	composer_placeholder: "Type an English reply, or press Space outside to speak...",
	composer_placeholder_focused: "Type your English response...",
	ptt_loading: "Loading Models...",
	ptt_listening: "Listening... Release",
	ptt_hold_to_speak: "Hold to Speak (Space)",
	toggle_click_to_speak: "Tap to Speak (Space)",
	toggle_listening_tap_send: "Recording · Tap to Send (Space)",
	hf_auto_listening_btn: "Hands-Free Active (VAD)",
	hf_recording_btn: "Hands-Free Listening...",
	stop_ai_btn: "Stop AI",
	stop_demo_btn: "Stop Demo",
	stop_short_btn: "Stop",
	enter_hint: "Enter",
	send_btn: "Send",

	header_coach_drawer_btn: "Coach Details",
	coach_pane_collapse_btn: "Hide",
	inline_upgrade_label: "Upgrade",
	inline_natural_label: "Natural",
	inline_practice_btn: "Practice",
	inline_practice_again_btn: "Retry",
	inline_details_btn: "Details",
	inline_done_badge: "Practiced",
	practice_dock_badge: "Focused Shadowing",
	practice_dock_back_btn: "Back to Chat (Esc)",
	practice_dock_listen_btn: "Listen Native",
	practice_dock_slow_btn: "Slow 0.75x",
	practice_dock_scoring: "Scoring your repetition...",
	practice_dock_mastered_btn: "Got It ✓",
	practice_dock_tap_speak: "Tap to Repeat (Space)",
	practice_dock_tap_stop: "Recording · Tap to Score",
	practice_dock_hold_speak: "Hold to Repeat (Space)",

	coach_pane_title: "Coach Diagnostics",
	coach_how_it_works: "ACTIVE LEARNING LOOP",
	guide_step1_title: "1. Speak or type",
	guide_step1_body: "Press Space to start or stop speaking aloud, or send a written English reply.",
	guide_step2_title: "2. Review your focus fix",
	guide_step2_body: "Spot key grammar upgrades, natural phrasing, and low-scoring words.",
	guide_step3_title: "3. Shadow & rate mastery",
	guide_step3_body: "Listen to the native model, repeat for a score, and schedule FSRS reviews.",
	status_pending: "Pending",
	status_analyzing: "Analyzing...",
	status_failed: "Failed",
	replay_audio_btn: "Replay Audio",
	retry_analysis_btn: "Retry Analysis",
	stage_analyzing: "Analyzing",
	stage_needs_uptake: "Needs Uptake",
	stage_drilled: "Drilled",
	stage_mastered: "Mastered",
	section_focus_fix: "FOCUS FIX",
	section_uptake_loop: "UPTAKE LOOP",
	step1_listen_native: "1. Listen Native",
	step2_repeat_score: "2. Repeat & Score",
	step3_rate_mastery: "3. Rate Mastery",
	mark_understood_btn: "Got It",
	compare_pitch_btn: "Compare Pitch",
	tab_grammar: "Grammar",
	tab_casual: "Casual",
	tab_workplace: "Workplace",
	toggle_more_details: "Show Details",
	toggle_hide_details: "Hide Details",
	section_native_rewrites: "NATIVE REWRITES",
	section_grammar_diff: "GRAMMAR DIFF",
	section_prosody_accent: "PROSODY & ACCENT",
	section_shadowing_pitch: "SHADOWING PITCH",
	section_word_scores: "WORD SCORES",
	label_casual: "Casual",
	label_workplace: "Workplace",
	pitch_native: "Native",
	pitch_learner: "You",
	fsrs_again: "Again",
	fsrs_good: "Good",
	fsrs_easy: "Easy",
	no_grammar_issues: "Clean grammar! Try shadowing one of the native rewrites.",

	settings_title: "Settings",
	settings_subtitle: "Configure interface language, mission pacing, and voice interaction",
	settings_back_to_chat: "← Back to Chat (Esc)",
	settings_nav_general: "General & Language",
	settings_nav_voice: "Accent & Voice",
	settings_nav_recording: "Recording & Audio",
	settings_nav_learning: "Learning & Mission",
	settings_nav_updates: "Updates & About",
	settings_target_accent: "Target Accent",
	settings_target_accent_desc: "Switch between American and British (RP) voice demos, native rewrites, and 3D tongue guides",
	accent_us_label: "American (US)",
	accent_uk_label: "British (UK RP)",
	accent_us_short: "US",
	accent_uk_short: "UK RP",
	settings_scenario_label: "Speaking Scenario",
	settings_scenario_desc: "Choose the role-play scenario and target phrase set",
	settings_sec_language: "INTERFACE LANGUAGE",
	settings_language_desc: "Switch UI language immediately (繁體中文, 简体中文, English)",
	settings_sec_storage: "Conversation History",
	settings_storage_desc: "Remove inactive conversations and their local recordings while keeping the current chat.",
	settings_storage_none: "No other conversations to clear.",
	settings_sec_runtime: "Downloaded Models & Acceleration",
	settings_runtime_desc: "Live inventory of local weights under ./models/ and hardware runtimes under ./runtime/bin/.",
	settings_runtime_accel_label: "Acceleration & Runtime Packages",
	settings_runtime_models_label: "Downloaded Local Models",
	settings_runtime_status_ok: "Installed",
	settings_runtime_status_missing: "Missing",
	settings_mission_length: "Mission Target Turns",
	settings_mission_length_desc: "Prompt for a session summary once you complete this many turns",
	settings_proficiency: "Proficiency Level",
	settings_guided_uptake: "Guided Uptake Nudge",
	settings_guided_uptake_desc: "Remind you to shadow key upgrades after each diagnosed turn",
	settings_guided_on: "On",
	settings_guided_off: "Off",
	settings_tutor_voice: "AI Tutor Voice",
	settings_test_voice: "Test Voice",
	settings_speech_rate: "Speech Rate",
	settings_turn_mode: "Turn Control Mode",
	settings_mode_toggle: "Toggle to Talk (Default)",
	settings_mode_ptt: "Push-to-Talk (Space)",
	settings_mode_hands_free: "Hands-Free (VAD)",
	settings_silence_grace: "Silence Grace Period",
	settings_mic_test_title: "Microphone & Level Test",
	settings_mic_test_desc: "Check live mic input level and compare raw recording volume against normalized replay.",
	settings_mic_input_device: "Input Device",
	settings_mic_output_device: "Output Device",
	settings_mic_device_none: "No audio device detected",
	settings_mic_live_level: "Live Input Level",
	settings_mic_status_silent: "Silent",
	settings_mic_status_quiet: "Too Quiet",
	settings_mic_status_good: "Good Level",
	settings_mic_status_loud: "Too Loud",
	settings_mic_record_btn: "Record Test",
	settings_mic_stop_btn: "Stop Recording",
	settings_mic_replay_raw_btn: "Replay Raw (1.0x)",
	settings_mic_replay_norm_btn: "Replay Boosted",
	settings_mic_stop_playback_btn: "Stop Playback",
	settings_mic_too_short: "Test recording was too short (min 0.2s). Try again.",
	settings_mic_hint_quiet: "Input signal is quiet. Raise your OS mic level or move closer; conversation replay applies safe automatic boost.",
	settings_mic_hint_good: "Input level is in the target range (around -20 dBFS), matching AI tutor playback.",
	settings_mic_hint_loud: "Peak is near clipping. Lower your OS mic gain or step back slightly.",
	settings_mic_hint_silent: "No voice signal detected. Verify your default microphone is enabled and unmuted.",
	settings_saved_status: "Settings saved",
	settings_test_voice_sample: "Hi! I'm Roarel, your English speaking coach. Ready when you are.",
	settings_test_voice_sample_uk: "Hello! I'm Roarel, your British English speaking coach. Shall we get started?",
	settings_sec_updates: "APP UPDATES",
	settings_updates_desc: "Check and install updates from GitHub Releases while preserving your data, config, and models",
	settings_auto_check_updates: "Auto-check on Startup",
	settings_check_updates_btn: "Check for Updates",
	settings_checking_updates: "Checking...",
	settings_up_to_date: "Up to date",
	settings_download_update_btn: "Download Update",
	settings_extracting_update: "Extracting & verifying checksum...",
	settings_restart_update_btn: "Restart & Update",
	settings_open_releases_btn: "Open GitHub Releases",
	settings_view_release_notes_btn: "Release Notes",
	settings_retry_update_btn: "Retry",
	settings_local_build_badge: "Local Build",
	settings_local_build_note: "Automatic updates are enabled in official GitHub Release builds. You can still browse Releases manually.",
	update_err_network: "Could not reach GitHub. Check your network connection.",
	update_err_rate_limited: "GitHub API rate limit reached. Please try again later.",
	update_err_not_writable: "Application folder is not writable. Please update manually.",
	update_err_integrity: "Update checksum verification failed. Installation was aborted.",
	update_err_apply_failed: "Failed to launch updater helper. Retry or update manually.",
	update_err_generic: "Update check or download failed. Please try again.",

	summary_title: "Session Summary",
	summary_subtitle_complete: "Mission complete! Review your upgrades and lock in key takeaways",
	summary_subtitle_in_progress: "Progress snapshot — you can keep practicing any time",
	summary_stat_turns: "Turns Completed",
	summary_stat_phrases: "Target Phrases Used",
	summary_stat_uptake: "Uptake Drilled",
	summary_stat_pronunciation: "Avg Pronunciation",
	summary_stat_retry_gain: "Best Retry Gain",
	summary_sec_upgrades: "KEY EXPRESSION UPGRADES",
	summary_no_upgrades: "No expression upgrades yet. Complete a diagnosed turn to see takeaways here.",
	summary_original_label: "Original",
	summary_upgraded_label: "Upgraded",
	summary_sec_collocations: "SAVED COLLOCATIONS",
	summary_sec_weak_words: "WORDS TO DRILL",
	summary_listen_btn: "Listen",
	summary_next_mission_btn: "Start Next Mission",
	summary_continue_btn: "Continue Session",
	summary_review_queue_btn: "Open Review Queue",

	warmup_title: "3-Minute Warmup Materials",
	warmup_subtitle: "Offline ffmpeg audio slicing + local warmup generation",
	warmup_empty: "No warmup cards yet. Click 'Sample 3-Min Warmup', or copy a local .mp4/.mp3/.wav/.txt file path to your clipboard and click 'Import Clipboard Path'.",
	warmup_sample_btn: "Sample 3-Min Warmup",
	warmup_import_btn: "Import Clipboard Path",
	warmup_practice_btn: "Practice This Topic",
	warmup_play_clip_btn: "Play 8s Clip",
	warmup_playing_clip: "Playing 8s warmup audio clip...",
	warmup_copy_path_hint: "Copy a local .mp4/.mp3/.wav/.txt path first, then click Import.",
	sessions_clear_old_btn: "Clear Old",
	sessions_cancel_clear_btn: "Cancel",
	reviews_subtitle: "Weak words, collocations, and grammar patterns scheduled for review",
	reviews_howto_banner: "How to review: 1. Listen to the sentence → 2. Tap Repeat or press Space to start/stop → 3. Check your score & rate mastery",
	reviews_empty: "No due FSRS review items right now. Keep speaking and rating cards!",
	reviews_empty_session: "No due review sentences in this conversation yet. Speak with your AI tutor to build sentence reviews automatically.",
	reviews_clear_btn: "Clear Reviews",
	reviews_delete_item_btn: "Remove",
	reviews_step1_listen_btn: "1. Listen Sentence",
	reviews_step1_slow_btn: "Slow 0.75x",
	reviews_step2_hold_speak_btn: "2. Hold to Repeat (Space)",
	reviews_step2_recording_btn: "Recording... Release to Score",
	reviews_step2_toggle_speak_btn: "2. Tap to Repeat (Space)",
	reviews_step2_toggle_recording_btn: "Recording · Tap to Score (Space)",
	reviews_step2_scoring_label: "Scoring your sentence pronunciation...",
	reviews_step3_rate_label: "3. Rate Mastery (FSRS)",
	reviews_focus_words_label: "Focus words (click for 3D tongue guide)",
	reviews_queue_label: "Review Sentence Queue",
	reviews_word_tap_hint: "Click any word for the 3D tongue & mouth guide",
	pron_guide_title: "Interactive 3D Pronunciation Guide",
	pron_guide_subtitle: "Inspect tongue, lip, and airflow mechanics for each phoneme at normal or slow speed",
	pron_guide_normal_btn: "Normal 1.0x",
	pron_guide_slow_btn: "Slow 0.65x",
	pron_guide_replay_mine_btn: "Replay Mine",
	pron_guide_play_anim_btn: "Play Word Animation",
	pron_guide_pause_anim_btn: "Pause",
	pron_guide_slow_anim_btn: "Slow Motion 0.5x",
	pron_guide_sec_phonemes: "PHONEME BREAKDOWN (CLICK TO INSPECT)",
	pron_guide_sec_tongue: "TONGUE PLACEMENT",
	pron_guide_sec_lips_jaw: "LIPS & JAW",
	pron_guide_sec_airflow: "AIRFLOW & VOICING",
	pron_guide_sec_tip: "COACHING TIP",
	pron_guide_voiced_pill: "Voiced · Vocal Cords",
	pron_guide_voiceless_pill: "Voiceless",
	pron_guide_no_phonemes: "No phoneme breakdown available for this word, but you can listen to the native model.",
	pron_guide_airflow_burst: "Plosive Burst",
	pron_guide_airflow_frication: "Frication Stream",
	pron_guide_airflow_nasal: "Nasal Resonance",
	pron_guide_airflow_lateral: "Lateral Flow",
	pron_guide_airflow_oral: "Open Oral",
	pron_guide_airflow_glottal: "Glottal Breath",
	pron_guide_stage_legend: "Red: Tongue · Amber: Target · Blue: Airflow",
	pron_guide_practice_tap_btn: "Practice & Score (Space)",
	pron_guide_practice_tap_stop: "Recording · Tap to Score",
	pron_guide_practice_hold_btn: "Hold to Practice (Space)",
	pron_guide_practice_hold_rec: "Recording... Release",
	pron_guide_scoring_label: "Scoring word & phoneme accuracy...",
	pron_guide_replay_attempt_btn: "Replay Attempt",
	pron_guide_pass_hint: "Clear pronunciation! Ready for the next word.",
	pron_guide_retry_hint: "Focused on the weakest phoneme below—adjust tongue position and try again!",
	status_ready: "Ready · Press Space to talk or type below",
	status_loading_models: "Loading offline models...",
	status_starting_engines: "Starting offline AI engines...",
	status_listening_native: "Listening to native English model...",
	status_demo_stopped: "Stopped native audio playback.",
	status_session_deleted: "Deleted practice session.",
	status_review_deleted: "Review sentence removed.",
	status_review_rated: "Review progress updated.",
	status_recording_cancelled: "Recording cancelled.",
	status_replaying_turn: "Replaying learner turn audio.",
	status_retry_cancelled: "Retry drill cancelled.",
	status_mission_extended: "Extended mission by 3 more turns.",
	dock_backchain_label: "Backchaining (build from end backward)",
	dock_chorus_btn: "Chorus 0.85x",
	pron_hvpt_title: "HVPT Multi-Voice Minimal Pairs",
	pron_hvpt_subtitle: "Each tap rotates across different native voices to sharpen phonetic boundaries",
	sprint_title: "4/3/2 + AE Fluency Sprint",
	sprint_subtitle: "Retell the same monologue under shrinking timers + targeted Accuracy Enhancement between rounds (Tran & Saito 2024)",
	sprint_topic_label: "Choose Sprint Topic",
	sprint_preset_label: "Compression Schedule",
	sprint_start_btn: "Start Round Recording (Space)",
	sprint_stop_btn: "Stop & Analyze Round (Space)",
	sprint_scoring_label: "Computing CAF fluency metrics (WPM, MLR, pauses) & Accuracy Enhancement...",
	sprint_ae_title: "Accuracy Enhancement (Apply Next Round)",
	sprint_progression_title: "3-Round Fluency Progression",
	sprint_save_island_btn: "Save Speaking Island (FSRS)",
	sprint_island_saved_badge: "Saved to FSRS Islands ✓",
	sprint_reset_btn: "Restart 3 Rounds",
	sprint_listen_upgrade_btn: "Listen Native",

	setup_title: "First-Run Setup",
	setup_subtitle: "Download offline speech runtimes & core AI models with smart mirror selection and resumable downloads",
	setup_titlebar_pill: "Setup needed",
	setup_core_section: "Core Runtimes & Required Models",
	setup_mirror_label: "Download Source",
	setup_mirror_auto: "Auto Fastest",
	setup_mirror_fast: "Fast Mirror",
	setup_mirror_official: "Official Direct",
	setup_mirror_hint: "Auto probes hf-mirror, jsDelivr, gh-proxy, and official hosts, falling back and resuming via HTTP Range on errors.",
	setup_start_btn: "Start Initialization",
	setup_resume_btn: "Resume Download",
	setup_pause_btn: "Pause",
	setup_retry_btn: "Retry / Resume",
	setup_rescan_btn: "Rescan Disk",
	setup_open_setup_btn: "Open Setup",
	setup_paused_notice: "Download paused. Partial .part files are saved on disk so you can resume from the exact byte offset later.",
	setup_overall_progress_label: "Overall Progress",
	setup_current_file_label: "Current File",
	setup_phase_probing: "Probing fastest download mirrors...",
	setup_phase_resolving: "Resolving latest release archive URL...",
	setup_phase_downloading: "Downloading",
	setup_phase_extracting: "Extracting runtime binaries...",
	setup_status_installed: "Installed",
	setup_status_downloading: "Downloading",
	setup_status_extracting: "Extracting",
	setup_status_paused: "Paused",
	setup_status_partial: "Partial",
	setup_status_pending: "Pending",
	setup_status_failed: "Failed",
	setup_core_ready_badge: "All core runtimes and models installed",
	setup_missing_core_hint: "Core runtimes or models are missing. Download them to start offline speech coaching.",
	setup_settings_download_missing_btn: "Download Missing Assets",
	setup_retry_load_engines_btn: "Reload Engines",

	course_title: "Dual-Accent Pronunciation Course",
	course_subtitle: "Suprasegmentals-first mastery of American (US) or British (UK RP) intonation, stress, linking, and core sounds",
	course_back_to_chat: "← Back to Chat (Esc)",
	course_track_us: "American Track (US)",
	course_track_uk: "British Track (UK RP)",
	course_progress_label: "Course Progress",
	course_units_label: "Units",
	course_drills_label: "Unit Drills",
	course_rule_label: "Key Rule",
	course_notation_label: "Stress & Linking Notation",
	course_coaching_label: "Coaching Note",
	course_source_label: "Source",
	course_listen_btn: "Listen Native",
	course_slow_btn: "Slow 0.75x",
	course_record_btn: "Record & Score (Space)",
	course_stop_btn: "Recording · Stop & Score (Space)",
	course_scoring_label: "Scoring word pronunciation & pitch contour...",
	course_replay_mine_btn: "Replay Mine",
	course_next_drill_btn: "Next Drill →",
	course_next_unit_btn: "Next Unit →",
	course_passed_badge: "Passed ✓",
	course_try_again_badge: "Try Again",
	course_contour_expected_rising: "Target Contour: Rising ↗",
	course_contour_expected_falling: "Target Contour: Falling ↘",
	course_contour_matched: "Contour Matched ✓",
	course_contour_mismatch: "Contour Mismatch",
	course_observed_label: "Heard",
	course_words_hint: "Click any word to open the 3D tongue & mouth guide",
	course_licenses_btn: "OER Licenses",
	course_licenses_title: "Course OER Attributions & Licenses",
	course_reset_progress_btn: "Reset Track Progress",
	course_reset_confirm_btn: "Confirm Reset",
};

pub fn strings(locale: UiLocale) -> &'static Strings {
	match locale {
		UiLocale::ZhTw => &ZH_TW,
		UiLocale::ZhCn => &ZH_CN,
		UiLocale::En => &EN,
	}
}

pub fn fmt_turn_progress(locale: UiLocale, done: usize, target: u8) -> String {
	match locale {
		UiLocale::ZhTw | UiLocale::ZhCn => format!("第 {done}/{target} 回合"),
		UiLocale::En => format!("Turn {done}/{target}"),
	}
}

pub fn fmt_expressions_progress(locale: UiLocale, used: usize, total: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("片語 {used}/{total}"),
		UiLocale::ZhCn => format!("表达 {used}/{total}"),
		UiLocale::En => format!("Phrases {used}/{total}"),
	}
}

pub fn fmt_cards_count(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("{count} 張卡片"),
		UiLocale::ZhCn => format!("{count} 张卡片"),
		UiLocale::En => {
			if count == 1 {
				"1 card".to_string()
			} else {
				format!("{count} cards")
			}
		}
	}
}

pub fn fmt_you_voice_meta(locale: UiLocale, secs: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("你 · {secs:.1}s 語音"),
		UiLocale::ZhCn => format!("你 · {secs:.1}s 语音"),
		UiLocale::En => format!("You · {secs:.1}s voice"),
	}
}

pub fn fmt_retry_armed(locale: UiLocale, mode: TurnModeConfig, target: &str) -> String {
	match (locale, mode) {
		(UiLocale::ZhTw, TurnModeConfig::ToggleToTalk) => {
			format!("跟讀打分已就緒：按空白鍵開始朗讀「{target}」，唸完再按一次送出")
		}
		(UiLocale::ZhTw, TurnModeConfig::PushToTalk) => {
			format!("跟讀打分已就緒：按住空白鍵朗讀「{target}」")
		}
		(UiLocale::ZhTw, TurnModeConfig::HandsFree) => {
			format!("跟讀打分已就緒：直接開口朗讀「{target}」")
		}
		(UiLocale::ZhCn, TurnModeConfig::ToggleToTalk) => {
			format!("跟读打分已就绪：按空格键开始朗读“{target}”，念完再按一次发送")
		}
		(UiLocale::ZhCn, TurnModeConfig::PushToTalk) => {
			format!("跟读打分已就绪：按住空格键朗读“{target}”")
		}
		(UiLocale::ZhCn, TurnModeConfig::HandsFree) => {
			format!("跟读打分已就绪：直接开口朗读“{target}”")
		}
		(UiLocale::En, TurnModeConfig::ToggleToTalk) => {
			format!("Retry Drill armed: tap Space to read \"{target}\", then tap again to score")
		}
		(UiLocale::En, TurnModeConfig::PushToTalk) => {
			format!("Retry Drill armed: hold Space and read \"{target}\"")
		}
		(UiLocale::En, TurnModeConfig::HandsFree) => {
			format!("Retry Drill armed: speak aloud to read \"{target}\"")
		}
	}
}

pub fn fmt_retry_result(
	locale: UiLocale,
	before_pct: f32,
	after_pct: f32,
	delta_pct: f32,
) -> String {
	let sign = if delta_pct >= 0.0 { "+" } else { "" };
	match locale {
		UiLocale::ZhTw => {
			format!("跟讀結果：{before_pct:.0}% -> {after_pct:.0}% ({sign}{delta_pct:.0}%)")
		}
		UiLocale::ZhCn => {
			format!("跟读结果：{before_pct:.0}% -> {after_pct:.0}% ({sign}{delta_pct:.0}%)")
		}
		UiLocale::En => {
			format!("Retry Result: {before_pct:.0}% -> {after_pct:.0}% ({sign}{delta_pct:.0}%)")
		}
	}
}

pub fn fmt_heard_text(locale: UiLocale, text: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("辨識內容：{text}"),
		UiLocale::ZhCn => format!("识别内容：{text}"),
		UiLocale::En => format!("Heard: {text}"),
	}
}

pub fn fmt_pitch_stats(locale: UiLocale, sim_pct: f32, err_st: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("吻合度 {sim_pct:.0}% · 平均誤差 {err_st:.2} 半音"),
		UiLocale::ZhCn => format!("吻合度 {sim_pct:.0}% · 平均误差 {err_st:.2} 半音"),
		UiLocale::En => format!("{sim_pct:.0}% match · {err_st:.2} st avg err"),
	}
}

pub fn fmt_wpm_chip(locale: UiLocale, wpm: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("{wpm:.0} 詞/分"),
		UiLocale::ZhCn => format!("{wpm:.0} 词/分"),
		UiLocale::En => format!("{wpm:.0} WPM"),
	}
}

pub fn fmt_npvi_chip(locale: UiLocale, npvi: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("節奏 nPVI {npvi:.1}"),
		UiLocale::ZhCn => format!("节奏 nPVI {npvi:.1}"),
		UiLocale::En => format!("nPVI {npvi:.1}"),
	}
}

pub fn fmt_pauses_chip(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("{count} 次停頓"),
		UiLocale::ZhCn => format!("{count} 次停顿"),
		UiLocale::En => {
			if count == 1 {
				"1 pause".to_string()
			} else {
				format!("{count} pauses")
			}
		}
	}
}

pub fn fmt_ending_contour(locale: UiLocale, contour: EndingContour) -> &'static str {
	match (locale, contour) {
		(UiLocale::ZhTw, EndingContour::Rising) => "語尾上揚",
		(UiLocale::ZhTw, EndingContour::Falling) => "語尾下降",
		(UiLocale::ZhTw, EndingContour::Flat) => "語尾平調",
		(UiLocale::ZhCn, EndingContour::Rising) => "尾音上扬",
		(UiLocale::ZhCn, EndingContour::Falling) => "尾音下降",
		(UiLocale::ZhCn, EndingContour::Flat) => "尾音平调",
		(UiLocale::En, EndingContour::Rising) => "Rising",
		(UiLocale::En, EndingContour::Falling) => "Falling",
		(UiLocale::En, EndingContour::Flat) => "Flat",
	}
}

pub fn fmt_sidebar_session_meta(
	locale: UiLocale,
	scenario_label: &str,
	user_turn_count: usize,
) -> String {
	if user_turn_count == 0 {
		return match locale {
			UiLocale::ZhTw => format!("{scenario_label} · 剛開始"),
			UiLocale::ZhCn => format!("{scenario_label} · 刚开始"),
			UiLocale::En => format!("{scenario_label} · Not started"),
		};
	}
	match locale {
		UiLocale::ZhTw | UiLocale::ZhCn => format!("{scenario_label} · {user_turn_count} 回合"),
		UiLocale::En => {
			if user_turn_count == 1 {
				format!("{scenario_label} · 1 turn")
			} else {
				format!("{scenario_label} · {user_turn_count} turns")
			}
		}
	}
}

pub fn fmt_due_reviews_title(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("FSRS 待複習佇列 ({count})"),
		UiLocale::ZhCn => format!("FSRS 待复习队列 ({count})"),
		UiLocale::En => format!("Due FSRS Review Queue ({count})"),
	}
}

pub fn fmt_reviews_tab_session(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("本對話複習 ({count})"),
		UiLocale::ZhCn => format!("本对话复习 ({count})"),
		UiLocale::En => format!("This Chat ({count})"),
	}
}

pub fn fmt_reviews_tab_all(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("全部對話 ({count})"),
		UiLocale::ZhCn => format!("全部对话 ({count})"),
		UiLocale::En => format!("All Chats ({count})"),
	}
}

pub fn fmt_confirm_clear_reviews(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("確認清空 ({count})"),
		UiLocale::ZhCn => format!("确认清空 ({count})"),
		UiLocale::En => format!("Confirm Clear ({count})"),
	}
}

pub fn fmt_cleared_reviews(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("已清空 {count} 個複習句子。"),
		UiLocale::ZhCn => format!("已清空 {count} 个复习句子。"),
		UiLocale::En => {
			if count == 1 {
				"Cleared 1 review sentence.".to_string()
			} else {
				format!("Cleared {count} review sentences.")
			}
		}
	}
}

pub fn fmt_review_position(locale: UiLocale, idx_1based: usize, total: usize) -> String {
	match locale {
		UiLocale::ZhTw | UiLocale::ZhCn => format!("第 {idx_1based}/{total} 句"),
		UiLocale::En => format!("Sentence {idx_1based}/{total}"),
	}
}

pub fn fmt_review_score_result(locale: UiLocale, score_pct: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("整句發音評分：{score_pct:.0}%"),
		UiLocale::ZhCn => format!("整句发音评分：{score_pct:.0}%"),
		UiLocale::En => format!("Sentence Score: {score_pct:.0}%"),
	}
}

pub fn fmt_review_item_stats(
	locale: UiLocale,
	state: FsrsState,
	reps: u32,
	lapses: u32,
) -> String {
	let state_label = match (locale, state) {
		(UiLocale::ZhTw, FsrsState::New) => "新項目",
		(UiLocale::ZhTw, FsrsState::Learning) => "學習中",
		(UiLocale::ZhTw, FsrsState::Review) => "複習中",
		(UiLocale::ZhTw, FsrsState::Relearning) => "重新學習",
		(UiLocale::ZhCn, FsrsState::New) => "新条目",
		(UiLocale::ZhCn, FsrsState::Learning) => "学习中",
		(UiLocale::ZhCn, FsrsState::Review) => "复习中",
		(UiLocale::ZhCn, FsrsState::Relearning) => "重学中",
		(UiLocale::En, FsrsState::New) => "New",
		(UiLocale::En, FsrsState::Learning) => "Learning",
		(UiLocale::En, FsrsState::Review) => "Review",
		(UiLocale::En, FsrsState::Relearning) => "Relearning",
	};
	match locale {
		UiLocale::ZhTw => format!("狀態：{state_label} · 複習 {reps} 次 · 遺忘 {lapses} 次"),
		UiLocale::ZhCn => format!("状态：{state_label} · 复习 {reps} 次 · 遗忘 {lapses} 次"),
		UiLocale::En => format!("State: {state_label} · Reps: {reps} · Lapses: {lapses}"),
	}
}

pub fn fmt_collocations_line(locale: UiLocale, joined: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("重點片語：{joined}"),
		UiLocale::ZhCn => format!("重点搭配：{joined}"),
		UiLocale::En => format!("Collocations: {joined}"),
	}
}

pub fn fmt_discussion_line(locale: UiLocale, prompt: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("討論問題：{prompt}"),
		UiLocale::ZhCn => format!("讨论问题：{prompt}"),
		UiLocale::En => format!("Discussion: {prompt}"),
	}
}

pub fn fmt_replay_slice(locale: UiLocale, start_ms: u32, end_ms: u32) -> String {
	match locale {
		UiLocale::ZhTw => format!("重播片段 {start_ms}ms..{end_ms}ms"),
		UiLocale::ZhCn => format!("重播片段 {start_ms}ms..{end_ms}ms"),
		UiLocale::En => format!("Replaying slice {start_ms}ms..{end_ms}ms"),
	}
}

pub fn fmt_accent_status(locale: UiLocale, accent_label: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("目標口音已切換為：{accent_label}"),
		UiLocale::ZhCn => format!("目标口音已切换为：{accent_label}"),
		UiLocale::En => format!("Target accent switched to {accent_label}"),
	}
}

pub fn fmt_scenario_status(locale: UiLocale, title: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("已切換場景：{title}"),
		UiLocale::ZhCn => format!("已切换场景：{title}"),
		UiLocale::En => format!("Scenario: {title}"),
	}
}

pub fn fmt_leetcode_status(locale: UiLocale, problem_label: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("已載入 LeetCode 面試題：{problem_label}"),
		UiLocale::ZhCn => format!("已加载 LeetCode 面试题：{problem_label}"),
		UiLocale::En => format!("LeetCode Interview: {problem_label}"),
	}
}

pub fn fmt_sysdesign_status(locale: UiLocale, title: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("已載入系統設計題：{title}"),
		UiLocale::ZhCn => format!("已加载系统设计题：{title}"),
		UiLocale::En => format!("System Design: {title}"),
	}
}

pub fn fmt_curveball_triggered(locale: UiLocale, title: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("突發追問已觸發：{title}"),
		UiLocale::ZhCn => format!("突发追问已触发：{title}"),
		UiLocale::En => format!("Curveball armed: {title}"),
	}
}

pub fn fmt_topic_active_status(locale: UiLocale, title: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("已啟用主題：{title}"),
		UiLocale::ZhCn => format!("已启用主题：{title}"),
		UiLocale::En => format!("Topic active: {title}"),
	}
}

pub fn fmt_phrase_activated_status(locale: UiLocale, phrases: &[String]) -> String {
	match locale {
		UiLocale::ZhTw => format!("太棒了！已活用目標片語：{}", phrases.join("、")),
		UiLocale::ZhCn => format!("太棒了！已运用目标表达：{}", phrases.join("、")),
		UiLocale::En => format!("Nice! Activated target phrase: {}", phrases.join(", ")),
	}
}

pub fn fmt_turn_pill(locale: UiLocale, index_1based: usize) -> String {
	match locale {
		UiLocale::ZhTw | UiLocale::ZhCn => format!("第 {index_1based} 回合"),
		UiLocale::En => format!("Turn {index_1based}"),
	}
}

pub fn fmt_mission_turns_option(locale: UiLocale, turns: u8) -> String {
	match locale {
		UiLocale::ZhTw | UiLocale::ZhCn => format!("{turns} 回合"),
		UiLocale::En => {
			if turns == 1 {
				"1 turn".to_string()
			} else {
				format!("{turns} turns")
			}
		}
	}
}

pub fn fmt_analysis_error(locale: UiLocale, err: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("分析錯誤：{err}"),
		UiLocale::ZhCn => format!("分析错误：{err}"),
		UiLocale::En => format!("Analysis error: {err}"),
	}
}

pub fn fmt_audio_replay_error(locale: UiLocale, err: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("音訊重播錯誤：{err}"),
		UiLocale::ZhCn => format!("音频重播错误：{err}"),
		UiLocale::En => format!("Audio replay error: {err}"),
	}
}

pub fn fmt_engine_load_failed(locale: UiLocale, err: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("引擎載入失敗：{err}"),
		UiLocale::ZhCn => format!("引擎加载失败：{err}"),
		UiLocale::En => format!("Engine load failed: {err}"),
	}
}

pub fn fmt_grace_seconds(grace_ms: u32) -> String {
	format!("{:.1}s", grace_ms as f32 / 1000.0)
}

pub fn fmt_mic_replay_norm_btn(locale: UiLocale, gain_db: f32) -> String {
	let label = strings(locale).settings_mic_replay_norm_btn;
	let clamped = gain_db.max(0.0);
	format!("{label} (+{clamped:.1} dB)")
}

pub fn fmt_mic_clip_stats(
	locale: UiLocale,
	duration_ms: u32,
	active_rms_dbfs: f32,
	peak_dbfs: f32,
) -> String {
	let secs = duration_ms as f32 / 1000.0;
	match locale {
		UiLocale::ZhTw => {
			format!("{secs:.1} 秒 · 有效音量 {active_rms_dbfs:.1} dBFS · 峰值 {peak_dbfs:.1} dBFS")
		}
		UiLocale::ZhCn => {
			format!("{secs:.1} 秒 · 有效音量 {active_rms_dbfs:.1} dBFS · 峰值 {peak_dbfs:.1} dBFS")
		}
		UiLocale::En => {
			format!("{secs:.1}s · Active {active_rms_dbfs:.1} dBFS · Peak {peak_dbfs:.1} dBFS")
		}
	}
}

pub fn fmt_confirm_clear_sessions(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("確認清理 ({count})"),
		UiLocale::ZhCn => format!("确认清理 ({count})"),
		UiLocale::En => format!("Confirm Clear ({count})"),
	}
}

pub fn fmt_cleared_old_sessions(locale: UiLocale, count: usize) -> String {
	match locale {
		UiLocale::ZhTw => format!("已清理 {count} 筆舊練習紀錄。"),
		UiLocale::ZhCn => format!("已清理 {count} 条旧练习记录。"),
		UiLocale::En => {
			if count == 1 {
				"Cleared 1 old session.".to_string()
			} else {
				format!("Cleared {count} old sessions.")
			}
		}
	}
}

pub fn fmt_mlr_chip(locale: UiLocale, mlr: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("流暢語塊 {mlr:.1} 詞/段"),
		UiLocale::ZhCn => format!("流畅语块 {mlr:.1} 词/段"),
		UiLocale::En => format!("MLR {mlr:.1} w/run"),
	}
}

pub fn fmt_art_wpm_chip(locale: UiLocale, art_wpm: f32) -> String {
	match locale {
		UiLocale::ZhTw => format!("純發聲 {art_wpm:.0} 詞/分"),
		UiLocale::ZhCn => format!("纯发声 {art_wpm:.0} 词/分"),
		UiLocale::En => format!("Artic {art_wpm:.0} WPM"),
	}
}

pub fn fmt_stress_mismatch_chip(
	locale: UiLocale,
	word: &str,
	expected_syl: u8,
	observed_syl: u8,
) -> String {
	match locale {
		UiLocale::ZhTw => {
			format!("重音偏移：{word}（應重讀第 {expected_syl} 音節，實測落於第 {observed_syl} 音節）")
		}
		UiLocale::ZhCn => {
			format!("重音偏移：{word}（应重读第 {expected_syl} 音节，实测落于第 {observed_syl} 音节）")
		}
		UiLocale::En => {
			format!("Stress shift: {word} (expected syl {expected_syl}, heard syl {observed_syl})")
		}
	}
}

pub fn fmt_sprint_round_badge(locale: UiLocale, round_num: u8, target_secs: u32) -> String {
	match locale {
		UiLocale::ZhTw => format!("第 {round_num}/3 輪 · {target_secs} 秒"),
		UiLocale::ZhCn => format!("第 {round_num}/3 轮 · {target_secs} 秒"),
		UiLocale::En => format!("Round {round_num}/3 · {target_secs}s"),
	}
}

pub fn fmt_sprint_delta_summary(
	locale: UiLocale,
	wpm_delta: f32,
	mlr_delta: f32,
	filler_delta: i32,
) -> String {
	let wpm_sign = if wpm_delta >= 0.0 { "+" } else { "" };
	let mlr_sign = if mlr_delta >= 0.0 { "+" } else { "" };
	let f_sign = if filler_delta > 0 { "+" } else { "" };
	match locale {
		UiLocale::ZhTw => format!(
			"語速 {wpm_sign}{wpm_delta:.0} 詞/分 · 流暢長度 {mlr_sign}{mlr_delta:.1} 詞/段 · 贅詞 {f_sign}{filler_delta}"
		),
		UiLocale::ZhCn => format!(
			"语速 {wpm_sign}{wpm_delta:.0} 词/分 · 流畅长度 {mlr_sign}{mlr_delta:.1} 词/段 · 赘词 {f_sign}{filler_delta}"
		),
		UiLocale::En => format!(
			"Pace {wpm_sign}{wpm_delta:.0} WPM · MLR {mlr_sign}{mlr_delta:.1} w/run · Fillers {f_sign}{filler_delta}"
		),
	}
}

pub fn fmt_pron_example_word(locale: UiLocale, word: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("例字：{word}"),
		UiLocale::ZhCn => format!("例词：{word}"),
		UiLocale::En => format!("Example: {word}"),
	}
}

pub fn fmt_pron_observed_mismatch(locale: UiLocale, observed: &str, expected: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("系統聽到你發成 /{observed}/，目標音為 /{expected}/"),
		UiLocale::ZhCn => format!("系统听到你发成 /{observed}/，目标音为 /{expected}/"),
		UiLocale::En => format!("Heard /{observed}/ instead of target /{expected}/"),
	}
}

pub fn fmt_word_drill_score(
	locale: UiLocale,
	before_pct: Option<f32>,
	after_pct: f32,
) -> String {
	match before_pct {
		Some(before) => {
			let delta = after_pct - before;
			let sign = if delta >= 0.0 { "+" } else { "" };
			match locale {
				UiLocale::ZhTw => {
					let label = if delta >= 0.0 { "發音進步" } else { "發音結果" };
					format!("{label}：{before:.0}% -> {after_pct:.0}% ({sign}{delta:.0}%)")
				}
				UiLocale::ZhCn => {
					format!("发音结果：{before:.0}% -> {after_pct:.0}% ({sign}{delta:.0}%)")
				}
				UiLocale::En => {
					format!("Score: {before:.0}% -> {after_pct:.0}% ({sign}{delta:.0}%)")
				}
			}
		}
		None => match locale {
			UiLocale::ZhTw => format!("本次發音：{after_pct:.0}%"),
			UiLocale::ZhCn => format!("本次发音：{after_pct:.0}%"),
			UiLocale::En => format!("Pronunciation: {after_pct:.0}%"),
		},
	}
}

pub fn fmt_current_version(locale: UiLocale, version: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("目前版本 v{version}"),
		UiLocale::ZhCn => format!("当前版本 v{version}"),
		UiLocale::En => format!("Current version v{version}"),
	}
}

pub fn fmt_update_available(locale: UiLocale, version: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("有新版本 v{version}"),
		UiLocale::ZhCn => format!("有新版本 v{version}"),
		UiLocale::En => format!("Update v{version}"),
	}
}

pub fn fmt_update_ready(locale: UiLocale, version: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("v{version} 已就緒，重啟即可更新"),
		UiLocale::ZhCn => format!("v{version} 已就绪，重启即可更新"),
		UiLocale::En => format!("v{version} ready to install"),
	}
}

pub fn fmt_update_downloading(
	locale: UiLocale,
	version: &str,
	downloaded: u64,
	total: Option<u64>,
) -> String {
	const MB: f64 = 1024.0 * 1024.0;
	let dl_mb = downloaded as f64 / MB;
	match total.filter(|&t| t > 0) {
		Some(tot) => {
			let tot_mb = tot as f64 / MB;
			match locale {
				UiLocale::ZhTw => format!("正在下載 v{version} ({dl_mb:.1} / {tot_mb:.1} MB)"),
				UiLocale::ZhCn => format!("正在下载 v{version} ({dl_mb:.1} / {tot_mb:.1} MB)"),
				UiLocale::En => format!("Downloading v{version} ({dl_mb:.1} / {tot_mb:.1} MB)"),
			}
		}
		None => match locale {
			UiLocale::ZhTw => format!("正在下載 v{version} ({dl_mb:.1} MB)"),
			UiLocale::ZhCn => format!("正在下载 v{version} ({dl_mb:.1} MB)"),
			UiLocale::En => format!("Downloading v{version} ({dl_mb:.1} MB)"),
		},
	}
}

pub fn fmt_bootstrap_resumed(locale: UiLocale, resumed_human: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("已從 {resumed_human} 斷點續傳"),
		UiLocale::ZhCn => format!("已从 {resumed_human} 断点续传"),
		UiLocale::En => format!("Resumed from {resumed_human}"),
	}
}

pub fn fmt_bootstrap_overall(
	locale: UiLocale,
	downloaded_human: &str,
	total_human: &str,
	completed_files: usize,
	total_files: usize,
) -> String {
	match locale {
		UiLocale::ZhTw => {
			format!("{downloaded_human} / {total_human} · {completed_files}/{total_files} 個檔案")
		}
		UiLocale::ZhCn => {
			format!("{downloaded_human} / {total_human} · {completed_files}/{total_files} 个文件")
		}
		UiLocale::En => {
			format!("{downloaded_human} / {total_human} · {completed_files}/{total_files} files")
		}
	}
}

pub fn fmt_bootstrap_speed_eta(
	locale: UiLocale,
	speed_mb_s: f64,
	eta_human: Option<&str>,
) -> String {
	let speed = if speed_mb_s >= 0.05 {
		format!("{speed_mb_s:.1} MB/s")
	} else {
		"— MB/s".to_string()
	};
	match (locale, eta_human) {
		(UiLocale::ZhTw, Some(eta)) => format!("{speed} · 預估剩餘 {eta}"),
		(UiLocale::ZhCn, Some(eta)) => format!("{speed} · 预计剩余 {eta}"),
		(UiLocale::En, Some(eta)) => format!("{speed} · ETA {eta}"),
		(_, None) => speed,
	}
}

pub fn fmt_bootstrap_remaining(
	locale: UiLocale,
	missing_human: &str,
	partial_human: Option<&str>,
) -> String {
	match (locale, partial_human) {
		(UiLocale::ZhTw, Some(part)) => {
			format!("尚需下載約 {missing_human}（已暫存 {part} 可直接續傳）")
		}
		(UiLocale::ZhCn, Some(part)) => {
			format!("还需下载约 {missing_human}（已缓存 {part} 可直接续传）")
		}
		(UiLocale::En, Some(part)) => {
			format!("~{missing_human} remaining ({part} cached on disk for resume)")
		}
		(UiLocale::ZhTw, None) => format!("預估需下載約 {missing_human}"),
		(UiLocale::ZhCn, None) => format!("预计需下载约 {missing_human}"),
		(UiLocale::En, None) => format!("Estimated download: ~{missing_human}"),
	}
}

pub fn fmt_bootstrap_source_host(locale: UiLocale, host: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("來源：{host}"),
		UiLocale::ZhCn => format!("来源：{host}"),
		UiLocale::En => format!("Source: {host}"),
	}
}

pub fn fmt_bootstrap_group_pct(locale: UiLocale, pct: u8) -> String {
	match locale {
		UiLocale::ZhTw => format!("下載中 {pct}%"),
		UiLocale::ZhCn => format!("下载中 {pct}%"),
		UiLocale::En => format!("Downloading {pct}%"),
	}
}

pub fn fmt_bootstrap_group_partial(locale: UiLocale, partial_human: &str) -> String {
	match locale {
		UiLocale::ZhTw => format!("已暫存 {partial_human}"),
		UiLocale::ZhCn => format!("已缓存 {partial_human}"),
		UiLocale::En => format!("Partial {partial_human}"),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn all_string_fields(s: &Strings) -> Vec<(&'static str, &'static str)> {
		vec![
			("app_title", s.app_title),
			("new_mission_btn", s.new_mission_btn),
			("nav_due_reviews", s.nav_due_reviews),
			("nav_warmup", s.nav_warmup),
			("nav_settings", s.nav_settings),
			("sidebar_empty_chat", s.sidebar_empty_chat),
			("sidebar_warmup_tag", s.sidebar_warmup_tag),
			("sidebar_bucket_today", s.sidebar_bucket_today),
			("sidebar_bucket_yesterday", s.sidebar_bucket_yesterday),
			("sidebar_bucket_last_7_days", s.sidebar_bucket_last_7_days),
			("sidebar_bucket_earlier", s.sidebar_bucket_earlier),
			("sidebar_confirm_delete", s.sidebar_confirm_delete),
			("sidebar_no_sessions", s.sidebar_no_sessions),
			("sidebar_audio_ready", s.sidebar_audio_ready),
			("audio_hw_headless", s.audio_hw_headless),
			("turn_listening", s.turn_listening),
			("turn_speaking", s.turn_speaking),
			("turn_thinking", s.turn_thinking),
			("turn_ready", s.turn_ready),
			("finish_summary_btn", s.finish_summary_btn),
			("mock_mode_banner", s.mock_mode_banner),
			("cancel_esc", s.cancel_esc),
			("close_esc", s.close_esc),
			("mission_complete_banner", s.mission_complete_banner),
			("view_summary_btn", s.view_summary_btn),
			("continue_3_turns_btn", s.continue_3_turns_btn),
			("mission_brief_badge", s.mission_brief_badge),
			("mission_goal_label", s.mission_goal_label),
			("target_phrases_label", s.target_phrases_label),
			("worked_example_listen", s.worked_example_listen),
			("starter_prompt_label", s.starter_prompt_label),
			("begin_with_ai_btn", s.begin_with_ai_btn),
			("mission_tip_body", s.mission_tip_body),
			("hero_warmup_btn", s.hero_warmup_btn),
			("hero_simulate_btn", s.hero_simulate_btn),
			("fsrs_review_tag", s.fsrs_review_tag),
			("active_targets_strip_label", s.active_targets_strip_label),
			("brief_sub_scenario_label", s.brief_sub_scenario_label),
			("brief_shuffle_btn", s.brief_shuffle_btn),
			("brief_context_label", s.brief_context_label),
			("leetcode_input_label", s.leetcode_input_label),
			("leetcode_input_placeholder", s.leetcode_input_placeholder),
			("leetcode_apply_btn", s.leetcode_apply_btn),
			("leetcode_random_btn", s.leetcode_random_btn),
			("leetcode_curated_label", s.leetcode_curated_label),
			("leetcode_style_label", s.leetcode_style_label),
			("leetcode_roadmap_label", s.leetcode_roadmap_label),
			("leetcode_statement_label", s.leetcode_statement_label),
			("leetcode_custom_badge", s.leetcode_custom_badge),
			("leetcode_curated_badge", s.leetcode_curated_badge),
			("leetcode_filter_all", s.leetcode_filter_all),
			("leetcode_begin_btn", s.leetcode_begin_btn),
			("leetcode_tip_body", s.leetcode_tip_body),
			("sysdesign_input_label", s.sysdesign_input_label),
			("sysdesign_input_placeholder", s.sysdesign_input_placeholder),
			("sysdesign_apply_btn", s.sysdesign_apply_btn),
			("sysdesign_random_btn", s.sysdesign_random_btn),
			("sysdesign_level_label", s.sysdesign_level_label),
			("sysdesign_curated_label", s.sysdesign_curated_label),
			("sysdesign_roadmap_label", s.sysdesign_roadmap_label),
			("sysdesign_statement_label", s.sysdesign_statement_label),
			("sysdesign_custom_badge", s.sysdesign_custom_badge),
			("sysdesign_curated_badge", s.sysdesign_curated_badge),
			("sysdesign_begin_btn", s.sysdesign_begin_btn),
			("sysdesign_tip_body", s.sysdesign_tip_body),
			("custom_roleplay_input_label", s.custom_roleplay_input_label),
			("custom_roleplay_placeholder", s.custom_roleplay_placeholder),
			("custom_roleplay_generate_btn", s.custom_roleplay_generate_btn),
			("custom_roleplay_generating_btn", s.custom_roleplay_generating_btn),
			("custom_roleplay_presets_label", s.custom_roleplay_presets_label),
			("custom_roleplay_begin_btn", s.custom_roleplay_begin_btn),
			("custom_roleplay_tip_body", s.custom_roleplay_tip_body),
			("curveball_auto_on", s.curveball_auto_on),
			("curveball_auto_off", s.curveball_auto_off),
			("curveball_throw_btn", s.curveball_throw_btn),
			("curveball_active_badge", s.curveball_active_badge),
			("scratchpad_toggle_btn", s.scratchpad_toggle_btn),
			("scratchpad_title", s.scratchpad_title),
			("scratchpad_placeholder", s.scratchpad_placeholder),
			("scratchpad_clear_btn", s.scratchpad_clear_btn),
			("rubric_section_title", s.rubric_section_title),
			("rubric_overall_label", s.rubric_overall_label),
			("debrief_generate_btn", s.debrief_generate_btn),
			("debrief_generating_btn", s.debrief_generating_btn),
			("debrief_strengths_label", s.debrief_strengths_label),
			("debrief_gaps_label", s.debrief_gaps_label),
			("debrief_model_answer_label", s.debrief_model_answer_label),
			("ai_tutor_label", s.ai_tutor_label),
			("ai_tutor_speaking", s.ai_tutor_speaking),
			("ai_tutor_replay_btn", s.ai_tutor_replay_btn),
			("you_text_meta", s.you_text_meta),
			("composer_placeholder", s.composer_placeholder),
			("composer_placeholder_focused", s.composer_placeholder_focused),
			("ptt_loading", s.ptt_loading),
			("ptt_listening", s.ptt_listening),
			("ptt_hold_to_speak", s.ptt_hold_to_speak),
			("toggle_click_to_speak", s.toggle_click_to_speak),
			("toggle_listening_tap_send", s.toggle_listening_tap_send),
			("hf_auto_listening_btn", s.hf_auto_listening_btn),
			("hf_recording_btn", s.hf_recording_btn),
			("stop_ai_btn", s.stop_ai_btn),
			("stop_demo_btn", s.stop_demo_btn),
			("stop_short_btn", s.stop_short_btn),
			("enter_hint", s.enter_hint),
			("send_btn", s.send_btn),
			("header_coach_drawer_btn", s.header_coach_drawer_btn),
			("coach_pane_collapse_btn", s.coach_pane_collapse_btn),
			("inline_upgrade_label", s.inline_upgrade_label),
			("inline_natural_label", s.inline_natural_label),
			("inline_practice_btn", s.inline_practice_btn),
			("inline_practice_again_btn", s.inline_practice_again_btn),
			("inline_details_btn", s.inline_details_btn),
			("inline_done_badge", s.inline_done_badge),
			("practice_dock_badge", s.practice_dock_badge),
			("practice_dock_back_btn", s.practice_dock_back_btn),
			("practice_dock_listen_btn", s.practice_dock_listen_btn),
			("practice_dock_slow_btn", s.practice_dock_slow_btn),
			("practice_dock_scoring", s.practice_dock_scoring),
			("practice_dock_mastered_btn", s.practice_dock_mastered_btn),
			("practice_dock_tap_speak", s.practice_dock_tap_speak),
			("practice_dock_tap_stop", s.practice_dock_tap_stop),
			("practice_dock_hold_speak", s.practice_dock_hold_speak),
			("coach_pane_title", s.coach_pane_title),
			("coach_how_it_works", s.coach_how_it_works),
			("guide_step1_title", s.guide_step1_title),
			("guide_step1_body", s.guide_step1_body),
			("guide_step2_title", s.guide_step2_title),
			("guide_step2_body", s.guide_step2_body),
			("guide_step3_title", s.guide_step3_title),
			("guide_step3_body", s.guide_step3_body),
			("status_pending", s.status_pending),
			("status_analyzing", s.status_analyzing),
			("status_failed", s.status_failed),
			("replay_audio_btn", s.replay_audio_btn),
			("retry_analysis_btn", s.retry_analysis_btn),
			("stage_analyzing", s.stage_analyzing),
			("stage_needs_uptake", s.stage_needs_uptake),
			("stage_drilled", s.stage_drilled),
			("stage_mastered", s.stage_mastered),
			("section_focus_fix", s.section_focus_fix),
			("section_uptake_loop", s.section_uptake_loop),
			("step1_listen_native", s.step1_listen_native),
			("step2_repeat_score", s.step2_repeat_score),
			("step3_rate_mastery", s.step3_rate_mastery),
			("mark_understood_btn", s.mark_understood_btn),
			("compare_pitch_btn", s.compare_pitch_btn),
			("tab_grammar", s.tab_grammar),
			("tab_casual", s.tab_casual),
			("tab_workplace", s.tab_workplace),
			("toggle_more_details", s.toggle_more_details),
			("toggle_hide_details", s.toggle_hide_details),
			("section_native_rewrites", s.section_native_rewrites),
			("section_grammar_diff", s.section_grammar_diff),
			("section_prosody_accent", s.section_prosody_accent),
			("section_shadowing_pitch", s.section_shadowing_pitch),
			("section_word_scores", s.section_word_scores),
			("label_casual", s.label_casual),
			("label_workplace", s.label_workplace),
			("pitch_native", s.pitch_native),
			("pitch_learner", s.pitch_learner),
			("fsrs_again", s.fsrs_again),
			("fsrs_good", s.fsrs_good),
			("fsrs_easy", s.fsrs_easy),
			("no_grammar_issues", s.no_grammar_issues),
			("settings_title", s.settings_title),
			("settings_subtitle", s.settings_subtitle),
			("settings_back_to_chat", s.settings_back_to_chat),
			("settings_nav_general", s.settings_nav_general),
			("settings_nav_voice", s.settings_nav_voice),
			("settings_nav_recording", s.settings_nav_recording),
			("settings_nav_learning", s.settings_nav_learning),
			("settings_nav_updates", s.settings_nav_updates),
			("settings_target_accent", s.settings_target_accent),
			("settings_target_accent_desc", s.settings_target_accent_desc),
			("accent_us_label", s.accent_us_label),
			("accent_uk_label", s.accent_uk_label),
			("accent_us_short", s.accent_us_short),
			("accent_uk_short", s.accent_uk_short),
			("settings_scenario_label", s.settings_scenario_label),
			("settings_scenario_desc", s.settings_scenario_desc),
			("settings_sec_language", s.settings_sec_language),
			("settings_language_desc", s.settings_language_desc),
			("settings_sec_storage", s.settings_sec_storage),
			("settings_storage_desc", s.settings_storage_desc),
			("settings_storage_none", s.settings_storage_none),
			("settings_sec_runtime", s.settings_sec_runtime),
			("settings_runtime_desc", s.settings_runtime_desc),
			("settings_runtime_accel_label", s.settings_runtime_accel_label),
			("settings_runtime_models_label", s.settings_runtime_models_label),
			("settings_runtime_status_ok", s.settings_runtime_status_ok),
			("settings_runtime_status_missing", s.settings_runtime_status_missing),
			("settings_mission_length", s.settings_mission_length),
			("settings_mission_length_desc", s.settings_mission_length_desc),
			("settings_proficiency", s.settings_proficiency),
			("settings_guided_uptake", s.settings_guided_uptake),
			("settings_guided_uptake_desc", s.settings_guided_uptake_desc),
			("settings_guided_on", s.settings_guided_on),
			("settings_guided_off", s.settings_guided_off),
			("settings_tutor_voice", s.settings_tutor_voice),
			("settings_test_voice", s.settings_test_voice),
			("settings_speech_rate", s.settings_speech_rate),
			("settings_turn_mode", s.settings_turn_mode),
			("settings_mode_toggle", s.settings_mode_toggle),
			("settings_mode_ptt", s.settings_mode_ptt),
			("settings_mode_hands_free", s.settings_mode_hands_free),
			("settings_silence_grace", s.settings_silence_grace),
			("settings_mic_test_title", s.settings_mic_test_title),
			("settings_mic_test_desc", s.settings_mic_test_desc),
			("settings_mic_input_device", s.settings_mic_input_device),
			("settings_mic_output_device", s.settings_mic_output_device),
			("settings_mic_device_none", s.settings_mic_device_none),
			("settings_mic_live_level", s.settings_mic_live_level),
			("settings_mic_status_silent", s.settings_mic_status_silent),
			("settings_mic_status_quiet", s.settings_mic_status_quiet),
			("settings_mic_status_good", s.settings_mic_status_good),
			("settings_mic_status_loud", s.settings_mic_status_loud),
			("settings_mic_record_btn", s.settings_mic_record_btn),
			("settings_mic_stop_btn", s.settings_mic_stop_btn),
			("settings_mic_replay_raw_btn", s.settings_mic_replay_raw_btn),
			("settings_mic_replay_norm_btn", s.settings_mic_replay_norm_btn),
			("settings_mic_stop_playback_btn", s.settings_mic_stop_playback_btn),
			("settings_mic_too_short", s.settings_mic_too_short),
			("settings_mic_hint_quiet", s.settings_mic_hint_quiet),
			("settings_mic_hint_good", s.settings_mic_hint_good),
			("settings_mic_hint_loud", s.settings_mic_hint_loud),
			("settings_mic_hint_silent", s.settings_mic_hint_silent),
			("settings_saved_status", s.settings_saved_status),
			("settings_test_voice_sample", s.settings_test_voice_sample),
			("settings_test_voice_sample_uk", s.settings_test_voice_sample_uk),
			("settings_sec_updates", s.settings_sec_updates),
			("settings_updates_desc", s.settings_updates_desc),
			("settings_auto_check_updates", s.settings_auto_check_updates),
			("settings_check_updates_btn", s.settings_check_updates_btn),
			("settings_checking_updates", s.settings_checking_updates),
			("settings_up_to_date", s.settings_up_to_date),
			("settings_download_update_btn", s.settings_download_update_btn),
			("settings_extracting_update", s.settings_extracting_update),
			("settings_restart_update_btn", s.settings_restart_update_btn),
			("settings_open_releases_btn", s.settings_open_releases_btn),
			("settings_view_release_notes_btn", s.settings_view_release_notes_btn),
			("settings_retry_update_btn", s.settings_retry_update_btn),
			("settings_local_build_badge", s.settings_local_build_badge),
			("settings_local_build_note", s.settings_local_build_note),
			("update_err_network", s.update_err_network),
			("update_err_rate_limited", s.update_err_rate_limited),
			("update_err_not_writable", s.update_err_not_writable),
			("update_err_integrity", s.update_err_integrity),
			("update_err_apply_failed", s.update_err_apply_failed),
			("update_err_generic", s.update_err_generic),
			("summary_title", s.summary_title),
			("summary_subtitle_complete", s.summary_subtitle_complete),
			("summary_subtitle_in_progress", s.summary_subtitle_in_progress),
			("summary_stat_turns", s.summary_stat_turns),
			("summary_stat_phrases", s.summary_stat_phrases),
			("summary_stat_uptake", s.summary_stat_uptake),
			("summary_stat_pronunciation", s.summary_stat_pronunciation),
			("summary_stat_retry_gain", s.summary_stat_retry_gain),
			("summary_sec_upgrades", s.summary_sec_upgrades),
			("summary_no_upgrades", s.summary_no_upgrades),
			("summary_original_label", s.summary_original_label),
			("summary_upgraded_label", s.summary_upgraded_label),
			("summary_sec_collocations", s.summary_sec_collocations),
			("summary_sec_weak_words", s.summary_sec_weak_words),
			("summary_listen_btn", s.summary_listen_btn),
			("summary_next_mission_btn", s.summary_next_mission_btn),
			("summary_continue_btn", s.summary_continue_btn),
			("summary_review_queue_btn", s.summary_review_queue_btn),
			("warmup_title", s.warmup_title),
			("warmup_subtitle", s.warmup_subtitle),
			("warmup_empty", s.warmup_empty),
			("warmup_sample_btn", s.warmup_sample_btn),
			("warmup_import_btn", s.warmup_import_btn),
			("warmup_practice_btn", s.warmup_practice_btn),
			("warmup_play_clip_btn", s.warmup_play_clip_btn),
			("warmup_playing_clip", s.warmup_playing_clip),
			("warmup_copy_path_hint", s.warmup_copy_path_hint),
			("sessions_clear_old_btn", s.sessions_clear_old_btn),
			("sessions_cancel_clear_btn", s.sessions_cancel_clear_btn),
			("reviews_subtitle", s.reviews_subtitle),
			("reviews_howto_banner", s.reviews_howto_banner),
			("reviews_empty", s.reviews_empty),
			("reviews_empty_session", s.reviews_empty_session),
			("reviews_clear_btn", s.reviews_clear_btn),
			("reviews_delete_item_btn", s.reviews_delete_item_btn),
			("reviews_step1_listen_btn", s.reviews_step1_listen_btn),
			("reviews_step1_slow_btn", s.reviews_step1_slow_btn),
			("reviews_step2_hold_speak_btn", s.reviews_step2_hold_speak_btn),
			("reviews_step2_recording_btn", s.reviews_step2_recording_btn),
			("reviews_step2_toggle_speak_btn", s.reviews_step2_toggle_speak_btn),
			("reviews_step2_toggle_recording_btn", s.reviews_step2_toggle_recording_btn),
			("reviews_step2_scoring_label", s.reviews_step2_scoring_label),
			("reviews_step3_rate_label", s.reviews_step3_rate_label),
			("reviews_focus_words_label", s.reviews_focus_words_label),
			("reviews_queue_label", s.reviews_queue_label),
			("reviews_word_tap_hint", s.reviews_word_tap_hint),
			("pron_guide_title", s.pron_guide_title),
			("pron_guide_subtitle", s.pron_guide_subtitle),
			("pron_guide_normal_btn", s.pron_guide_normal_btn),
			("pron_guide_slow_btn", s.pron_guide_slow_btn),
			("pron_guide_replay_mine_btn", s.pron_guide_replay_mine_btn),
			("pron_guide_play_anim_btn", s.pron_guide_play_anim_btn),
			("pron_guide_pause_anim_btn", s.pron_guide_pause_anim_btn),
			("pron_guide_slow_anim_btn", s.pron_guide_slow_anim_btn),
			("pron_guide_sec_phonemes", s.pron_guide_sec_phonemes),
			("pron_guide_sec_tongue", s.pron_guide_sec_tongue),
			("pron_guide_sec_lips_jaw", s.pron_guide_sec_lips_jaw),
			("pron_guide_sec_airflow", s.pron_guide_sec_airflow),
			("pron_guide_sec_tip", s.pron_guide_sec_tip),
			("pron_guide_voiced_pill", s.pron_guide_voiced_pill),
			("pron_guide_voiceless_pill", s.pron_guide_voiceless_pill),
			("pron_guide_no_phonemes", s.pron_guide_no_phonemes),
			("pron_guide_airflow_burst", s.pron_guide_airflow_burst),
			("pron_guide_airflow_frication", s.pron_guide_airflow_frication),
			("pron_guide_airflow_nasal", s.pron_guide_airflow_nasal),
			("pron_guide_airflow_lateral", s.pron_guide_airflow_lateral),
			("pron_guide_airflow_oral", s.pron_guide_airflow_oral),
			("pron_guide_airflow_glottal", s.pron_guide_airflow_glottal),
			("pron_guide_stage_legend", s.pron_guide_stage_legend),
			("pron_guide_practice_tap_btn", s.pron_guide_practice_tap_btn),
			("pron_guide_practice_tap_stop", s.pron_guide_practice_tap_stop),
			("pron_guide_practice_hold_btn", s.pron_guide_practice_hold_btn),
			("pron_guide_practice_hold_rec", s.pron_guide_practice_hold_rec),
			("pron_guide_scoring_label", s.pron_guide_scoring_label),
			("pron_guide_replay_attempt_btn", s.pron_guide_replay_attempt_btn),
			("pron_guide_pass_hint", s.pron_guide_pass_hint),
			("pron_guide_retry_hint", s.pron_guide_retry_hint),
			("status_ready", s.status_ready),
			("status_loading_models", s.status_loading_models),
			("status_starting_engines", s.status_starting_engines),
			("status_listening_native", s.status_listening_native),
			("status_demo_stopped", s.status_demo_stopped),
			("status_session_deleted", s.status_session_deleted),
			("status_review_deleted", s.status_review_deleted),
			("status_review_rated", s.status_review_rated),
			("status_recording_cancelled", s.status_recording_cancelled),
			("status_replaying_turn", s.status_replaying_turn),
			("status_retry_cancelled", s.status_retry_cancelled),
			("status_mission_extended", s.status_mission_extended),
			("nav_fluency_sprint", s.nav_fluency_sprint),
			("dock_backchain_label", s.dock_backchain_label),
			("dock_chorus_btn", s.dock_chorus_btn),
			("pron_hvpt_title", s.pron_hvpt_title),
			("pron_hvpt_subtitle", s.pron_hvpt_subtitle),
			("sprint_title", s.sprint_title),
			("sprint_subtitle", s.sprint_subtitle),
			("sprint_topic_label", s.sprint_topic_label),
			("sprint_preset_label", s.sprint_preset_label),
			("sprint_start_btn", s.sprint_start_btn),
			("sprint_stop_btn", s.sprint_stop_btn),
			("sprint_scoring_label", s.sprint_scoring_label),
			("sprint_ae_title", s.sprint_ae_title),
			("sprint_progression_title", s.sprint_progression_title),
			("sprint_save_island_btn", s.sprint_save_island_btn),
			("sprint_island_saved_badge", s.sprint_island_saved_badge),
			("sprint_reset_btn", s.sprint_reset_btn),
			("sprint_listen_upgrade_btn", s.sprint_listen_upgrade_btn),
			("setup_title", s.setup_title),
			("setup_subtitle", s.setup_subtitle),
			("setup_titlebar_pill", s.setup_titlebar_pill),
			("setup_core_section", s.setup_core_section),
			("setup_mirror_label", s.setup_mirror_label),
			("setup_mirror_auto", s.setup_mirror_auto),
			("setup_mirror_fast", s.setup_mirror_fast),
			("setup_mirror_official", s.setup_mirror_official),
			("setup_mirror_hint", s.setup_mirror_hint),
			("setup_start_btn", s.setup_start_btn),
			("setup_resume_btn", s.setup_resume_btn),
			("setup_pause_btn", s.setup_pause_btn),
			("setup_retry_btn", s.setup_retry_btn),
			("setup_rescan_btn", s.setup_rescan_btn),
			("setup_open_setup_btn", s.setup_open_setup_btn),
			("setup_paused_notice", s.setup_paused_notice),
			("setup_overall_progress_label", s.setup_overall_progress_label),
			("setup_current_file_label", s.setup_current_file_label),
			("setup_phase_probing", s.setup_phase_probing),
			("setup_phase_resolving", s.setup_phase_resolving),
			("setup_phase_downloading", s.setup_phase_downloading),
			("setup_phase_extracting", s.setup_phase_extracting),
			("setup_status_installed", s.setup_status_installed),
			("setup_status_downloading", s.setup_status_downloading),
			("setup_status_extracting", s.setup_status_extracting),
			("setup_status_paused", s.setup_status_paused),
			("setup_status_partial", s.setup_status_partial),
			("setup_status_pending", s.setup_status_pending),
			("setup_status_failed", s.setup_status_failed),
			("setup_core_ready_badge", s.setup_core_ready_badge),
			("setup_missing_core_hint", s.setup_missing_core_hint),
			("setup_settings_download_missing_btn", s.setup_settings_download_missing_btn),
			("setup_retry_load_engines_btn", s.setup_retry_load_engines_btn),
			("nav_accent_course", s.nav_accent_course),
			("course_title", s.course_title),
			("course_subtitle", s.course_subtitle),
			("course_back_to_chat", s.course_back_to_chat),
			("course_track_us", s.course_track_us),
			("course_track_uk", s.course_track_uk),
			("course_progress_label", s.course_progress_label),
			("course_units_label", s.course_units_label),
			("course_drills_label", s.course_drills_label),
			("course_rule_label", s.course_rule_label),
			("course_notation_label", s.course_notation_label),
			("course_coaching_label", s.course_coaching_label),
			("course_source_label", s.course_source_label),
			("course_listen_btn", s.course_listen_btn),
			("course_slow_btn", s.course_slow_btn),
			("course_record_btn", s.course_record_btn),
			("course_stop_btn", s.course_stop_btn),
			("course_scoring_label", s.course_scoring_label),
			("course_replay_mine_btn", s.course_replay_mine_btn),
			("course_next_drill_btn", s.course_next_drill_btn),
			("course_next_unit_btn", s.course_next_unit_btn),
			("course_passed_badge", s.course_passed_badge),
			("course_try_again_badge", s.course_try_again_badge),
			("course_contour_expected_rising", s.course_contour_expected_rising),
			("course_contour_expected_falling", s.course_contour_expected_falling),
			("course_contour_matched", s.course_contour_matched),
			("course_contour_mismatch", s.course_contour_mismatch),
			("course_observed_label", s.course_observed_label),
			("course_words_hint", s.course_words_hint),
			("course_licenses_btn", s.course_licenses_btn),
			("course_licenses_title", s.course_licenses_title),
			("course_reset_progress_btn", s.course_reset_progress_btn),
			("course_reset_confirm_btn", s.course_reset_confirm_btn),
		]
	}

	#[test]
	fn all_locales_are_non_empty_and_distinct() {
		let tw = strings(UiLocale::ZhTw);
		let cn = strings(UiLocale::ZhCn);
		let en = strings(UiLocale::En);

		for (locale, bundle) in [
			(UiLocale::ZhTw, tw),
			(UiLocale::ZhCn, cn),
			(UiLocale::En, en),
		] {
			for (field, val) in all_string_fields(bundle) {
				assert!(
					!val.trim().is_empty(),
					"{locale:?}.{field} must not be empty"
				);
			}
		}

		assert_ne!(tw, cn);
		assert_ne!(tw, en);
		assert_ne!(cn, en);

		assert_eq!(tw.app_title, "Roarel");
		assert_eq!(cn.app_title, "Roarel");
		assert_eq!(en.app_title, "Roarel");

		assert_eq!(tw.nav_settings, "設定");
		assert_eq!(cn.nav_settings, "设置");
		assert_eq!(en.nav_settings, "Settings");

		assert!(tw.target_phrases_label.contains("片語"));
		assert!(cn.target_phrases_label.contains("表达"));
		assert!(en.target_phrases_label.contains("Phrases"));

		assert!(tw.summary_title.contains("總結"));
		assert!(cn.summary_title.contains("总结"));
		assert!(en.summary_title.contains("Summary"));
	}

	#[test]
	fn dynamic_formatters_produce_localized_output() {
		assert_eq!(fmt_turn_progress(UiLocale::ZhTw, 2, 5), "第 2/5 回合");
		assert_eq!(fmt_turn_progress(UiLocale::ZhCn, 2, 5), "第 2/5 回合");
		assert_eq!(fmt_turn_progress(UiLocale::En, 2, 5), "Turn 2/5");

		assert_eq!(fmt_expressions_progress(UiLocale::ZhTw, 2, 4), "片語 2/4");
		assert_eq!(fmt_expressions_progress(UiLocale::ZhCn, 2, 4), "表达 2/4");
		assert_eq!(fmt_expressions_progress(UiLocale::En, 2, 4), "Phrases 2/4");

		assert_eq!(fmt_cards_count(UiLocale::ZhTw, 3), "3 張卡片");
		assert_eq!(fmt_cards_count(UiLocale::ZhCn, 3), "3 张卡片");
		assert_eq!(fmt_cards_count(UiLocale::En, 1), "1 card");
		assert_eq!(fmt_cards_count(UiLocale::En, 3), "3 cards");

		assert_eq!(fmt_you_voice_meta(UiLocale::ZhTw, 3.45), "你 · 3.5s 語音");
		assert_eq!(fmt_you_voice_meta(UiLocale::ZhCn, 3.45), "你 · 3.5s 语音");
		assert_eq!(fmt_you_voice_meta(UiLocale::En, 3.45), "You · 3.5s voice");

		assert!(
			fmt_retry_armed(UiLocale::ZhTw, TurnModeConfig::ToggleToTalk, "wind down")
				.contains("空白鍵")
		);
		assert!(
			fmt_retry_armed(UiLocale::ZhCn, TurnModeConfig::PushToTalk, "wind down")
				.contains("按住空格键")
		);
		assert!(
			fmt_retry_armed(UiLocale::En, TurnModeConfig::PushToTalk, "wind down")
				.contains("hold Space")
		);
		assert!(
			fmt_retry_armed(UiLocale::En, TurnModeConfig::ToggleToTalk, "wind down")
				.contains("tap Space")
		);

		assert_eq!(
			fmt_retry_result(UiLocale::ZhTw, 70.0, 86.0, 16.0),
			"跟讀結果：70% -> 86% (+16%)"
		);
		assert_eq!(
			fmt_retry_result(UiLocale::ZhCn, 70.0, 65.0, -5.0),
			"跟读结果：70% -> 65% (-5%)"
		);
		assert_eq!(
			fmt_retry_result(UiLocale::En, 70.0, 86.0, 16.0),
			"Retry Result: 70% -> 86% (+16%)"
		);

		assert_eq!(fmt_heard_text(UiLocale::ZhTw, "hello"), "辨識內容：hello");
		assert_eq!(fmt_heard_text(UiLocale::ZhCn, "hello"), "识别内容：hello");
		assert_eq!(fmt_heard_text(UiLocale::En, "hello"), "Heard: hello");

		assert_eq!(
			fmt_pitch_stats(UiLocale::ZhTw, 84.0, 1.25),
			"吻合度 84% · 平均誤差 1.25 半音"
		);
		assert_eq!(
			fmt_pitch_stats(UiLocale::ZhCn, 84.0, 1.25),
			"吻合度 84% · 平均误差 1.25 半音"
		);
		assert_eq!(
			fmt_pitch_stats(UiLocale::En, 84.0, 1.25),
			"84% match · 1.25 st avg err"
		);

		assert_eq!(fmt_wpm_chip(UiLocale::ZhTw, 132.0), "132 詞/分");
		assert_eq!(fmt_wpm_chip(UiLocale::ZhCn, 132.0), "132 词/分");
		assert_eq!(fmt_wpm_chip(UiLocale::En, 132.0), "132 WPM");

		assert_eq!(fmt_npvi_chip(UiLocale::ZhTw, 58.2), "節奏 nPVI 58.2");
		assert_eq!(fmt_npvi_chip(UiLocale::ZhCn, 58.2), "节奏 nPVI 58.2");
		assert_eq!(fmt_npvi_chip(UiLocale::En, 58.2), "nPVI 58.2");

		assert_eq!(fmt_pauses_chip(UiLocale::ZhTw, 2), "2 次停頓");
		assert_eq!(fmt_pauses_chip(UiLocale::ZhCn, 2), "2 次停顿");
		assert_eq!(fmt_pauses_chip(UiLocale::En, 1), "1 pause");
		assert_eq!(fmt_pauses_chip(UiLocale::En, 2), "2 pauses");

		assert_eq!(fmt_ending_contour(UiLocale::ZhTw, EndingContour::Rising), "語尾上揚");
		assert_eq!(fmt_ending_contour(UiLocale::ZhCn, EndingContour::Falling), "尾音下降");
		assert_eq!(fmt_ending_contour(UiLocale::En, EndingContour::Flat), "Flat");

		assert_eq!(
			fmt_sidebar_session_meta(UiLocale::ZhTw, "日常閒聊", 0),
			"日常閒聊 · 剛開始"
		);
		assert_eq!(
			fmt_sidebar_session_meta(UiLocale::ZhCn, "日常闲聊", 0),
			"日常闲聊 · 刚开始"
		);
		assert_eq!(
			fmt_sidebar_session_meta(UiLocale::En, "Small Talk", 0),
			"Small Talk · Not started"
		);
		assert_eq!(
			fmt_sidebar_session_meta(UiLocale::ZhTw, "求職面試", 4),
			"求職面試 · 4 回合"
		);
		assert_eq!(
			fmt_sidebar_session_meta(UiLocale::En, "Interview", 1),
			"Interview · 1 turn"
		);
		assert_eq!(
			fmt_sidebar_session_meta(UiLocale::En, "Interview", 3),
			"Interview · 3 turns"
		);

		assert_eq!(fmt_due_reviews_title(UiLocale::ZhTw, 6), "FSRS 待複習佇列 (6)");
		assert_eq!(fmt_due_reviews_title(UiLocale::ZhCn, 6), "FSRS 待复习队列 (6)");
		assert_eq!(fmt_due_reviews_title(UiLocale::En, 6), "Due FSRS Review Queue (6)");

		assert_eq!(fmt_reviews_tab_session(UiLocale::ZhTw, 3), "本對話複習 (3)");
		assert_eq!(fmt_reviews_tab_session(UiLocale::ZhCn, 3), "本对话复习 (3)");
		assert_eq!(fmt_reviews_tab_session(UiLocale::En, 3), "This Chat (3)");

		assert_eq!(fmt_reviews_tab_all(UiLocale::ZhTw, 5), "全部對話 (5)");
		assert_eq!(fmt_reviews_tab_all(UiLocale::ZhCn, 5), "全部对话 (5)");
		assert_eq!(fmt_reviews_tab_all(UiLocale::En, 5), "All Chats (5)");

		assert_eq!(fmt_confirm_clear_reviews(UiLocale::ZhTw, 4), "確認清空 (4)");
		assert_eq!(fmt_confirm_clear_reviews(UiLocale::ZhCn, 4), "确认清空 (4)");
		assert_eq!(fmt_confirm_clear_reviews(UiLocale::En, 4), "Confirm Clear (4)");

		assert_eq!(fmt_cleared_reviews(UiLocale::ZhTw, 2), "已清空 2 個複習句子。");
		assert_eq!(fmt_cleared_reviews(UiLocale::ZhCn, 2), "已清空 2 个复习句子。");
		assert_eq!(fmt_cleared_reviews(UiLocale::En, 1), "Cleared 1 review sentence.");
		assert_eq!(fmt_cleared_reviews(UiLocale::En, 2), "Cleared 2 review sentences.");

		assert_eq!(fmt_review_position(UiLocale::ZhTw, 1, 3), "第 1/3 句");
		assert_eq!(fmt_review_position(UiLocale::ZhCn, 1, 3), "第 1/3 句");
		assert_eq!(fmt_review_position(UiLocale::En, 1, 3), "Sentence 1/3");

		assert_eq!(fmt_review_score_result(UiLocale::ZhTw, 86.2), "整句發音評分：86%");
		assert_eq!(fmt_review_score_result(UiLocale::ZhCn, 86.2), "整句发音评分：86%");
		assert_eq!(fmt_review_score_result(UiLocale::En, 86.2), "Sentence Score: 86%");

		assert_eq!(
			fmt_review_item_stats(UiLocale::ZhTw, FsrsState::Relearning, 3, 1),
			"狀態：重新學習 · 複習 3 次 · 遺忘 1 次"
		);
		assert_eq!(
			fmt_review_item_stats(UiLocale::ZhCn, FsrsState::Review, 5, 0),
			"状态：复习中 · 复习 5 次 · 遗忘 0 次"
		);
		assert_eq!(
			fmt_review_item_stats(UiLocale::En, FsrsState::New, 0, 0),
			"State: New · Reps: 0 · Lapses: 0"
		);

		assert_eq!(
			fmt_collocations_line(UiLocale::ZhTw, "wind down · catch up"),
			"重點片語：wind down · catch up"
		);
		assert_eq!(
			fmt_discussion_line(UiLocale::ZhCn, "How do you relax?"),
			"讨论问题：How do you relax?"
		);
		assert_eq!(
			fmt_replay_slice(UiLocale::En, 120, 480),
			"Replaying slice 120ms..480ms"
		);
		assert_eq!(
			fmt_accent_status(UiLocale::ZhTw, "英式英語 (UK RP)"),
			"目標口音已切換為：英式英語 (UK RP)"
		);
		assert_eq!(
			fmt_accent_status(UiLocale::ZhCn, "英式英语 (UK RP)"),
			"目标口音已切换为：英式英语 (UK RP)"
		);
		assert_eq!(
			fmt_accent_status(UiLocale::En, "British (UK RP)"),
			"Target accent switched to British (UK RP)"
		);
		assert_eq!(fmt_scenario_status(UiLocale::En, "Interview"), "Scenario: Interview");
		assert_eq!(
			fmt_leetcode_status(UiLocale::ZhTw, "#146 LRU Cache"),
			"已載入 LeetCode 面試題：#146 LRU Cache"
		);
		assert_eq!(
			fmt_leetcode_status(UiLocale::ZhCn, "#146 LRU Cache"),
			"已加载 LeetCode 面试题：#146 LRU Cache"
		);
		assert_eq!(
			fmt_leetcode_status(UiLocale::En, "#146 LRU Cache"),
			"LeetCode Interview: #146 LRU Cache"
		);
		assert_eq!(
			fmt_sysdesign_status(UiLocale::ZhTw, "Rate Limiter"),
			"已載入系統設計題：Rate Limiter"
		);
		assert_eq!(
			fmt_sysdesign_status(UiLocale::ZhCn, "Rate Limiter"),
			"已加载系统设计题：Rate Limiter"
		);
		assert_eq!(
			fmt_sysdesign_status(UiLocale::En, "Rate Limiter"),
			"System Design: Rate Limiter"
		);
		assert_eq!(
			fmt_curveball_triggered(UiLocale::ZhTw, "10x Traffic Spike"),
			"突發追問已觸發：10x Traffic Spike"
		);
		assert_eq!(
			fmt_curveball_triggered(UiLocale::ZhCn, "10x Traffic Spike"),
			"突发追问已触发：10x Traffic Spike"
		);
		assert_eq!(
			fmt_curveball_triggered(UiLocale::En, "10x Traffic Spike"),
			"Curveball armed: 10x Traffic Spike"
		);
		assert_eq!(fmt_topic_active_status(UiLocale::ZhTw, "AI News"), "已啟用主題：AI News");

		let phrases = vec!["wind down".to_string(), "pay off".to_string()];
		assert_eq!(
			fmt_phrase_activated_status(UiLocale::ZhTw, &phrases),
			"太棒了！已活用目標片語：wind down、pay off"
		);
		assert_eq!(
			fmt_phrase_activated_status(UiLocale::ZhCn, &phrases),
			"太棒了！已运用目标表达：wind down、pay off"
		);
		assert_eq!(
			fmt_phrase_activated_status(UiLocale::En, &phrases),
			"Nice! Activated target phrase: wind down, pay off"
		);

		assert_eq!(fmt_turn_pill(UiLocale::ZhTw, 3), "第 3 回合");
		assert_eq!(fmt_turn_pill(UiLocale::En, 3), "Turn 3");

		assert_eq!(fmt_mission_turns_option(UiLocale::ZhTw, 5), "5 回合");
		assert_eq!(fmt_mission_turns_option(UiLocale::En, 5), "5 turns");
		assert_eq!(fmt_mission_turns_option(UiLocale::En, 1), "1 turn");

		assert_eq!(fmt_analysis_error(UiLocale::ZhTw, "timeout"), "分析錯誤：timeout");
		assert_eq!(fmt_audio_replay_error(UiLocale::ZhCn, "missing"), "音频重播错误：missing");
		assert_eq!(fmt_engine_load_failed(UiLocale::En, "oom"), "Engine load failed: oom");
		assert_eq!(fmt_grace_seconds(1800), "1.8s");
		assert_eq!(
			fmt_mic_replay_norm_btn(UiLocale::ZhTw, 12.4),
			"增強重播 (+12.4 dB)"
		);
		assert_eq!(
			fmt_mic_replay_norm_btn(UiLocale::ZhCn, 12.4),
			"增强重播 (+12.4 dB)"
		);
		assert_eq!(
			fmt_mic_replay_norm_btn(UiLocale::En, 12.4),
			"Replay Boosted (+12.4 dB)"
		);
		assert_eq!(
			fmt_mic_clip_stats(UiLocale::ZhTw, 1500, -38.2, -24.0),
			"1.5 秒 · 有效音量 -38.2 dBFS · 峰值 -24.0 dBFS"
		);
		assert_eq!(
			fmt_mic_clip_stats(UiLocale::ZhCn, 1500, -38.2, -24.0),
			"1.5 秒 · 有效音量 -38.2 dBFS · 峰值 -24.0 dBFS"
		);
		assert_eq!(
			fmt_mic_clip_stats(UiLocale::En, 1500, -38.2, -24.0),
			"1.5s · Active -38.2 dBFS · Peak -24.0 dBFS"
		);
		assert_eq!(fmt_confirm_clear_sessions(UiLocale::ZhTw, 4), "確認清理 (4)");
		assert_eq!(fmt_confirm_clear_sessions(UiLocale::ZhCn, 4), "确认清理 (4)");
		assert_eq!(fmt_confirm_clear_sessions(UiLocale::En, 4), "Confirm Clear (4)");
		assert_eq!(fmt_cleared_old_sessions(UiLocale::ZhTw, 3), "已清理 3 筆舊練習紀錄。");
		assert_eq!(fmt_cleared_old_sessions(UiLocale::ZhCn, 3), "已清理 3 条旧练习记录。");
		assert_eq!(fmt_cleared_old_sessions(UiLocale::En, 1), "Cleared 1 old session.");
		assert_eq!(fmt_cleared_old_sessions(UiLocale::En, 3), "Cleared 3 old sessions.");
		assert_eq!(fmt_pron_example_word(UiLocale::ZhTw, "think"), "例字：think");
		assert_eq!(fmt_pron_example_word(UiLocale::ZhCn, "think"), "例词：think");
		assert_eq!(fmt_pron_example_word(UiLocale::En, "think"), "Example: think");
		assert_eq!(
			fmt_pron_observed_mismatch(UiLocale::En, "s", "θ"),
			"Heard /s/ instead of target /θ/"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::ZhTw, Some(48.0), 91.0),
			"發音進步：48% -> 91% (+43%)"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::ZhTw, Some(80.0), 72.0),
			"發音結果：80% -> 72% (-8%)"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::ZhCn, Some(48.0), 91.0),
			"发音结果：48% -> 91% (+43%)"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::En, Some(48.0), 91.0),
			"Score: 48% -> 91% (+43%)"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::En, Some(70.0), 65.0),
			"Score: 70% -> 65% (-5%)"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::ZhTw, None, 91.0),
			"本次發音：91%"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::ZhCn, None, 91.0),
			"本次发音：91%"
		);
		assert_eq!(
			fmt_word_drill_score(UiLocale::En, None, 91.0),
			"Pronunciation: 91%"
		);
		assert_eq!(fmt_current_version(UiLocale::ZhTw, "0.2.0"), "目前版本 v0.2.0");
		assert_eq!(fmt_current_version(UiLocale::ZhCn, "0.2.0"), "当前版本 v0.2.0");
		assert_eq!(fmt_current_version(UiLocale::En, "0.2.0"), "Current version v0.2.0");
		assert_eq!(fmt_update_available(UiLocale::ZhTw, "0.2.0"), "有新版本 v0.2.0");
		assert_eq!(fmt_update_available(UiLocale::ZhCn, "0.2.0"), "有新版本 v0.2.0");
		assert_eq!(fmt_update_available(UiLocale::En, "0.2.0"), "Update v0.2.0");
		assert_eq!(
			fmt_update_ready(UiLocale::ZhTw, "0.2.0"),
			"v0.2.0 已就緒，重啟即可更新"
		);
		assert_eq!(
			fmt_update_ready(UiLocale::ZhCn, "0.2.0"),
			"v0.2.0 已就绪，重启即可更新"
		);
		assert_eq!(
			fmt_update_ready(UiLocale::En, "0.2.0"),
			"v0.2.0 ready to install"
		);
		assert_eq!(
			fmt_update_downloading(
				UiLocale::ZhTw,
				"0.2.0",
				13_002_342,
				Some(25_165_824),
			),
			"正在下載 v0.2.0 (12.4 / 24.0 MB)"
		);
		assert_eq!(
			fmt_update_downloading(
				UiLocale::ZhCn,
				"0.2.0",
				13_002_342,
				Some(25_165_824),
			),
			"正在下载 v0.2.0 (12.4 / 24.0 MB)"
		);
		assert_eq!(
			fmt_update_downloading(UiLocale::En, "0.2.0", 13_002_342, None),
			"Downloading v0.2.0 (12.4 MB)"
		);
		assert_eq!(
			fmt_bootstrap_resumed(UiLocale::En, "42.0 MB"),
			"Resumed from 42.0 MB"
		);
		assert_eq!(
			fmt_bootstrap_overall(UiLocale::ZhTw, "1.20 GB", "9.80 GB", 3, 20),
			"1.20 GB / 9.80 GB · 3/20 個檔案"
		);
		assert_eq!(
			fmt_bootstrap_speed_eta(UiLocale::En, 18.4, Some("4m 12s")),
			"18.4 MB/s · ETA 4m 12s"
		);
		assert_eq!(
			fmt_bootstrap_remaining(UiLocale::ZhCn, "7.50 GB", Some("120.0 MB")),
			"还需下载约 7.50 GB（已缓存 120.0 MB 可直接续传）"
		);
	}
}
