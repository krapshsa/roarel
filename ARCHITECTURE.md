# Roarel offline AI speaking coach architecture (Rust + GPUI)

本文件定義完全離線（100% Offline）的 Rust 與 GPUI 原生桌面口語刻意練習工具架構。目標情境鎖定為**繁體中文母語者練習英文**（預設美式英文 `en-US`，可切換英式英文 `en-GB`），不納入日文與非英語管線。所有外部執行檔與函式庫皆置於專案相對目錄 `./runtime/`，不依賴全域安裝的 Python、Node.js 或系統 `ffmpeg`。

## 1. 本機環境盤點（實測結果）

以下數據於 2026-12-22 在本機執行指令實測取得。

| 項目 | 實測結果 | 對架構的影響 |
| --- | --- | --- |
| 作業系統 | Windows 11 (`Win32NT 10.0.26300.0`, x86_64) | 實測。GPUI 採用原生 DirectX 11 與 DirectWrite 渲染。 |
| CPU | Intel Core i7-13700K（24 邏輯執行緒） | 實測。足以全權承擔所有 CPU ONNX 語音與聲學模型，避免與 LLM 搶佔 GPU。 |
| 系統記憶體（RAM） | 63.77 GB 總量，46.78 GB 可用（負載 26%） | 實測。可常駐全部 CPU 語音模型且零磁碟 Swap。 |
| GPU | NVIDIA GeForce RTX 4080，16,376 MiB VRAM（13,605 MiB 可用） | 實測。驅動 581.80，CUDA 13.0。專供單一 `llama-server` 行程使用。 |
| Rust 工具鏈 | `rustc 1.100.1`、`cargo 1.100.1`（`x86_64-pc-windows-msvc`）、`rustup` | 實測已就緒。 |
| Git | `git 2.56.1` | 實測已就緒。 |
| C++ Build Tools / CMake | 預設 `PATH` 未偵測到 `cl.exe` 與 `cmake` | 實測。編譯 GPUI 前需確認本機 Visual Studio C++ Build Tools 路徑，可攜式 CMake 可下載至 `./runtime/tools/`。 |
| 磁碟剩餘空間 | 沙盒遮蔽容量查詢（回傳 0） | 未驗證。下載模型前需確認磁碟至少保留 30 GB 可用空間。 |

## 2. 行程隔離與 2026 模型配額（方案 A：單一 CUDA 行程獨佔模式）

為避免多框架競爭 CUDA Context 與 VRAM 碎片化，本架構讓 `./runtime/bin/llama-server.exe` 成為系統**唯一的 CUDA 計算行程**，所有語音與聲學模型（ONNX / Candle / 純 Rust DSP）皆於 GPUI 主程式內在 24 執行緒 CPU 上執行。

```mermaid
flowchart LR
    Mic["WASAPI Mic (cpal)"] --> AEC["Pure-Rust AEC3 (aec3 / sonora-aec3)"]
    Spk["WASAPI Speaker (cpal)"] -->|Render Reference| AEC
    AEC --> Fast["Fast Path (TEN VAD + Smart Turn v3 + Cohere Transcribe 2.0 Nano + Pocket TTS)"]
    Fast <-->|Local HTTP 127.0.0.1| LLM["Process 2: ./runtime/bin/llama-server.exe (CUDA Exclusive)"]
    Fast -->|Immutable WAV + turn_id| Slow["Slow Path Worker (CPU Thread Pool)"]
    Slow --> Align["MMS-300M Forced Aligner + SpeechOcean762 E2E-GOP + SwiftF0 + Rust DSP"]
    Align -->|GBNF json_schema| LLM
    Slow --> DB[("SQLite WAL ./data/roarel.db")]
    Fast --> UI["GPUI Native Window (DX11, 120fps Canvas)"]
    DB --> UI
```

### 模型選型與資源預算

所有模型路徑皆由 `config.toml` 以專案相對路徑管理，可透過統一 Rust trait 熱切換。

| 模組 | 選定模型（2026） | 執行框架與位置 | 裝置 | 預估 VRAM | 預估 RAM |
| --- | --- | --- | --- | --- | --- |
| 桌面介面 | `gpui` + `gpui-component` | 主程式（DX11） | GPU | 0.25 GB | 0.20 GB |
| 回音消除（AEC） | Pure-Rust WebRTC AEC3（`aec3` / `sonora-aec3` + `rubato`） | 主程式音訊執行緒 | CPU | 0 GB | 0.02 GB |
| VAD | **TEN VAD**（ONNX） | 主程式 `ort` | CPU | 0 GB | 0.05 GB |
| 語意輪次偵測 | **Smart Turn v3**（INT8 ONNX, ~8 MB） | 主程式 `ort` | CPU | 0 GB | 0.10 GB |
| Fast / Verbatim ASR | **Cohere Transcribe 2.0 Nano (450M)**（`Q8_0` / `FP16`，保留 10 ms 詞時間戳精度） | 主程式 `ort` / GGUF | CPU（可選切 CUDA） | 0 GB | 0.90 GB |
| Fast + Slow LLM | **Qwen3.5-14B**（`Q5_K_M` GGUF，8K Q8 KV Cache）<br>可切換 **Gemma 4 12B**（`Q6_K` / `Q8_0`） | `./runtime/bin/llama-server.exe`（獨立行程） | CUDA | 10.50 GB | 1.00 GB |
| 串流 TTS + 5 秒克隆 | **Kyutai Pocket TTS (100M)**（支援 5 秒參考音檔零樣本美/英口音克隆） | 主程式 `candle` / `ort` | CPU | 0 GB | 0.50 GB |
| 音素強制對齊（Phase 2） | **Meta MMS Forced Aligner**（`mms-300m-1130-forced-aligner-ONNX` INT8）+ 純 Rust Viterbi CTC | Slow Path `ort` | CPU | 0 GB | 0.45 GB |
| L2 音素 GOP 評分（Phase 2） | **SpeechOcean762 WavLM / DistilHuBERT E2E-GOP**（INT8 ONNX，華語母語者標註校準）+ 內嵌 CMUdict + `./runtime/espeak-ng/` | Slow Path `ort` | CPU | 0 GB | 0.45 GB |
| 語調與節奏提取（Phase 2） | **SwiftF0**（ONNX, < 0.5 MB）+ 純 Rust DSP（半音正規化、RMS 重音、母音時長比、nPVI、WPM、停頓） | Slow Path `ort` + DSP | CPU | 0 GB | 0.05 GB |
| **常駐總計** | 2 個常駐行程（GPUI 主程式 + `llama-server`） | — | — | **約 10.75 GB**（13.6 GB 可用內） | **約 3.72 GB**（46.8 GB 可用內，零 Swap） |

### 關鍵設計理由

1. **只做華語母語者練習英文**：移除日文後，TTS 收斂為單一純 CPU 的 `Kyutai Pocket TTS`（原生支援 5 秒口音克隆，約 200 ms TTFA，6x 即時速度），GOP 評分收斂為專為華語母語者設計的 `SpeechOcean762` + `CMUdict` + `eSpeak-NG`（支援美式 GA 與英式 RP 轉換）。
2. **Cohere Transcribe 2.0 維持 `Q8_0` 以上量化**：查證資料指出，過度量化至 `Q4` 會損害其內建的 10 ms 詞時間戳與邊界頭。450M 版本在 `Q8_0` 下僅佔約 0.9 GB RAM，在 24 執行緒 CPU 即可兼顧低延遲、`clean` / `verbatim` 雙風格輸出與精準詞時間戳。
3. **發音與語調拆成確定性三子管線**：棄用 2021 年代通用音素模型 `wav2vec2-lv-60-espeak-cv-ft`，改由 `MMS-300M` 強制對齊、`SpeechOcean762` 華語母語 L2-GOP，以及 `SwiftF0` + 純 Rust 重音/節奏（nPVI、母音時長比）DSP 分工產出結構化聲學證據。教練 LLM 嚴格限制只能依據此份結構化聲學數據點評。
4. **`llama-server` 原生 GBNF `json_schema` 強制約束**：Slow Path 教練呼叫 `llama-server` 時直接傳入 JSON Schema 採樣約束，確保 100% 輸出合法結構化 JSON；Fast Path 則強制關閉思考模式（`reasoning_effort=none` / `--reasoning off`）並限制回覆為 1 至 3 句自然口語加引導提問。

## 3. 相對目錄與可攜式依賴佈局

所有第三方二進位、模型權重與執行期資料一律存於專案目錄內，啟動腳本自動設定相對路徑，不污染系統 `PATH`。

```text
roarel/
├── ARCHITECTURE.md
├── README.md
├── Cargo.toml                     # Rust Workspace 根設定
├── config.toml                    # 預設離線設定檔（全為相對路徑）
├── scripts/
│   ├── fetch-runtime.ps1          # 下載 ffmpeg、llama-server (CUDA)、espeak-ng、onnxruntime 至 ./runtime/
│   ├── fetch-models.ps1           # 下載並校驗 SHA256 權重至 ./models/
│   └── run.ps1                    # 檢查相對依賴並啟動離線桌面程式
├── runtime/                       # .gitignore 排除，由 fetch-runtime.ps1 填充
│   ├── bin/
│   │   ├── ffmpeg.exe
│   │   ├── ffprobe.exe
│   │   ├── llama-server.exe       # CUDA 12/13 Windows build + ggml DLLs
│   │   ├── onnxruntime.dll
│   │   ├── espeak-ng.exe
│   │   └── yt-dlp.exe             # Phase 3 選用（有網時抓片；離線直接拖曳本地音/影片）
│   └── espeak-ng-data/
├── models/                        # .gitignore 排除，由 fetch-models.ps1 填充
│   ├── llm/                       # Qwen3.5-14B-Q5_K_M.gguf (可切換 Gemma-4-12B)
│   ├── asr/                       # cohere-transcribe-2.0-nano-q8/
│   ├── tts/                       # pocket-tts/ + voices/*.wav
│   ├── vad/                       # ten-vad.onnx + smart-turn-v3-int8.onnx
│   ├── pronunciation/             # mms-300m-fa-int8.onnx + speechocean762-gop-int8.onnx + cmudict.dict
│   └── prosody/                   # swiftf0.onnx
├── data/                          # .gitignore 排除，執行期自動建立
│   ├── roarel.db                  # SQLite (WAL 模式，rusqlite bundled)
│   └── audio/{session_id}/{turn_id}.wav
└── crates/
    ├── roarel-domain/             # 純函式領域邏輯（FSM、切片、F0/nPVI/DTW、FSRS、JSON 修復）
    ├── roarel-audio/              # cpal WASAPI 雙工音訊、純 Rust AEC3、rubato 重採樣、WAV I/O
    ├── roarel-providers/          # Trait 抽象與實作（Mock、llama-server、ort、Pocket TTS）
    ├── roarel-storage/            # SQLite WAL Schema 與 Repository
    └── roarel-app/                # GPUI + gpui-component 雙欄桌面 UI 與快慢雙軌編排器
```

## 4. 核心領域型別與狀態機

所有純業務邏輯置於 `crates/roarel-domain`（零 GPUI、零 `cpal`、零 SQLite、零 `ort` 依賴），以毫秒級 `cargo test` 完整覆蓋。

### 識別符與語意新類型（Newtypes）

- `SessionId(Uuid)`、`TurnId(Uuid)`、`ReviewItemId(Uuid)`、`MaterialId(Uuid)`（UUIDv7）。
- `Millis(u32)`、`SampleRateHz(u32)`（核心標準 `16_000` Hz 單聲道 `f32`/`i16` PCM）、`Semitones(f32)`、`Wpm(f32)`。

### 核心資料結構

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetAccent {
	GeneralAmerican, // en-US 預設
	BritishRp,       // en-GB
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearnerProfile {
	pub target_accent: TargetAccent,
	pub proficiency_level: String, // 預設 "B1-B2"
	pub scenario: String,
	pub speech_rate: f32,
	pub voice_reference_rel_path: Option<String>, // 5-10 秒參考音檔相對路徑
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnRecord {
	pub turn_id: TurnId,
	pub session_id: SessionId,
	pub role: TurnRole,
	pub fast_transcript: String,
	pub audio_rel_path: Option<String>,
	pub duration_ms: Millis,
	pub created_at_epoch_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhonemeScore {
	pub expected_arpabet: String,
	pub expected_ipa: String,
	pub observed_ipa: Option<String>,
	pub gop_score: f32, // 0.0 - 1.0
	pub start_ms: Millis,
	pub end_ms: Millis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordTiming {
	pub word: String,
	pub start_ms: Millis,
	pub end_ms: Millis,
	pub pronunciation_score: f32,
	pub traffic_light: TrafficLight, // Green / Yellow / Red
	pub phonemes: Vec<PhonemeScore>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProsodySummary {
	pub wpm: f32,
	pub pause_events: Vec<PauseEvent>,             // duration_ms > 1000
	pub pitch_semitones: Vec<(Millis, Option<f32>)>, // 相對講者中位數 F0 的半音曲線
	pub ending_contour: EndingContour,             // Rising / Falling / Flat
	pub npvi_rhythm: f32,                          // 重音節奏變異指標
	pub stress_mismatches: Vec<StressMismatch>,    // 能量/音高重音音節偏移
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoachDiagnosis {
	pub turn_id: TurnId,
	pub status: AnalysisStatus, // Pending / Running / Completed / Failed
	pub verbatim_text: String,
	pub words: Vec<WordTiming>,
	pub prosody: Option<ProsodySummary>,
	pub grammar_original: String,
	pub grammar_corrected: String,
	pub grammar_explanation_zh: String,
	pub native_casual: String,
	pub native_workplace: String,
	pub chinglish_note_zh: String,
	pub accent_coaching_zh: Vec<String>, // 嚴格限定引用 ProsodySummary 與紅黃燈 PhonemeScore
	pub collocations_to_save: Vec<String>,
}
```

### 對話輪次狀態機（Turn Control FSM）

以單一不可變狀態機取代分散布林旗標，所有轉移由 `roarel_domain::turn_fsm::transition(state, event)` 驗證。

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Listening: PTT press / Hands-Free TEN VAD speech start
    Listening --> FinalizingUserTurn: PTT release / Hands-Free silence >= grace_ms & SmartTurn complete
    FinalizingUserTurn --> AssistantThinking: Fast ASR complete
    AssistantThinking --> AssistantSpeaking: First Pocket TTS PCM chunk ready
    AssistantSpeaking --> Idle: Speaker queue drained
    AssistantThinking --> Listening: Barge-in (abort llama-server stream)
    AssistantSpeaking --> Listening: Barge-in (flush speaker ring buffer & abort LLM/TTS)
    Listening --> Idle: Cancel / utterance < 250ms
```

兩種模式透過 `TurnControlMode` 策略切換：

1. `PushToTalk`：按住空白鍵進入 `Listening`，放開即送出 `CommitUtterance`。
2. `HandsFree { silence_grace_ms: u32, use_smart_turn: bool }`：預設 `silence_grace_ms = 1800`，經純 Rust AEC3 消回音後由 `TEN VAD` 偵測停頓，再由 `Smart Turn v3` 評估語意與語調是否完結，避免在 `"I think... uh..."` 思考時搶話。

## 5. 雙軌非同步管線與執行緒分工

- **Audio I/O 執行緒（最高即時優先，無鎖 Ring Buffer）**：`cpal` 16 kHz / 48 kHz WASAPI 雙工回呼，經 `rubato` 重採樣與 `aec3` 10 ms 幀回音消除，送出乾淨麥克風 PCM 與即時波形 RMS 給 GPUI。
- **Fast Path（Tokio 獨立高優先 Task）**：
  1. 錄音結束時將原始 16 kHz 單聲道 WAV 一次性寫入 `./data/audio/{session_id}/{turn_id}.wav`（建立後不可變）。
  2. 呼叫 `Cohere Transcribe 2.0 Nano`（`clean` 模式）轉寫文字。
  3. 透過本機 `127.0.0.1` HTTP 串流呼叫 `./runtime/bin/llama-server.exe`（強制關閉思考模式，帶入到期 FSRS 複習提示，僅回覆 1 至 3 句自然英文加提問）。
  4. 按句送入 `Kyutai Pocket TTS` 串流合成 24 kHz PCM 寫入播放 Ring Buffer；收到 Barge-in 時透過 `CancellationToken` 立即中止 HTTP 與 TTS 並清空播放緩衝。
- **Slow Path（背景單併發 Worker，不阻塞 Fast Path）**：
  1. 僅讀取已落盤的不可變 WAV 檔與 `turn_id`。
  2. 依序執行 Verbatim ASR（保留 `um/uh`、重複與錯詞）-> `MMS-300M` 強制對齊 -> `SpeechOcean762` L2-GOP 評分 -> `SwiftF0` + 純 Rust 韻律與節奏 DSP -> `llama-server` 思考模式 + GBNF `json_schema` 產出 `CoachDiagnosis`。
  3. 寫入獨立 `turn_analyses` 表（SQLite WAL 模式，絕不修改 `turns` 表），透過 channel 通知 GPUI 立即刷新右欄教練卡片。

## 6. SQLite Schema（WAL 模式，`rusqlite` bundled）

1. `sessions`：`id`, `profile_json`, `active_review_item_ids_json`, `material_id`, `created_at_ms`, `ended_at_ms`。
2. `turns`：`id`, `session_id`, `seq`, `role`, `fast_transcript`, `audio_rel_path`, `duration_ms`, `created_at_ms`。
3. `turn_analyses`：`turn_id`（PK, FK -> `turns.id`）, `status`, `verbatim_text`, `words_json`, `prosody_json`, `diagnosis_json`, `error_message`, `updated_at_ms`。
4. `retry_drills`：`id`, `source_turn_id`, `target_text`, `audio_rel_path`, `before_score`, `after_score`, `words_json`, `created_at_ms`。
5. `review_items`：`id`, `kind`（`phoneme` | `grammar` | `collocation` | `hesitation`）, `key`, `prompt_hint`, `examples_json`, `stability`, `difficulty`, `reps`, `lapses`, `state`, `due_at_ms`, `last_reviewed_at_ms`。
6. `materials`：`id`, `source_ref`（本地檔案路徑或網址）, `source_type`（`local_media` | `local_text` | `youtube` | `article`）, `title`, `summary_zh`, `collocations_json`, `discussion_prompt`, `clip_audio_rel_path`, `clip_transcript`, `created_at_ms`。

## 7. 三階段演進路線

| 階段 | 核心交付 | 驗收門檻 |
| --- | --- | --- |
| **Phase 1** | Cargo Workspace 骨架、相對路徑 `./runtime/` 與 `./models/` 管理、Provider Trait、SQLite WAL、WASAPI + 純 Rust AEC3、PTT 與 Hands-Free（TEN VAD + Smart Turn 介面）、Barge-in、Fast Path 閉環、Slow Path 非同步占位卡片、GPUI 雙欄介面 | Mock 與真實本地 `llama-server` + 語音管線皆可離線跑通；Barge-in 靜音延遲 < 100 ms；純領域單元測試全綠 |
| **Phase 2** | `Cohere Transcribe 2.0 Nano` Verbatim 模式、精確音訊切片回放（±120 ms padding）與標準發音對照、`MMS-300M` 強制對齊、`SpeechOcean762` 華語 L2-GOP、`SwiftF0` + 節奏/重音 DSP、`llama-server` GBNF `json_schema` 嚴格教練卡片與 Retry Drill | 點擊紅黃字即時播原音與標準音；教練發音點評 100% 源自實測 GOP 與 DSP 數據；Retry Drill 顯示前後分數對比 |
| **Phase 3** | GPUI Canvas 120fps Shadowing 疊圖（DTW 對齊 + 半音正規化母語/使用者 F0 曲線）、SQLite + FSRS 錯題排程與新對話外教 System Prompt 自動注入、本地音/影片拖曳與選用 `yt-dlp` 熱身卡生成 | Shadowing 疊圖正確對齊高低與快慢；FSRS 到期項目自然出現在外教引導對話中；離線本地素材可產出 3 分鐘熱身卡與 5 至 10 秒原聲切片 |
