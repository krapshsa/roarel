use roarel_domain::config::TargetAccent;
use roarel_domain::course::CourseDrillProgress;
use roarel_domain::models::{
	AnalysisStatus, CoachDiagnosis, FsrsState, LearnerMemoryItem, LearnerProfile, MaterialCard,
	MaterialId, MaterialSourceType, Millis, ReviewItem, ReviewItemId, ReviewItemKind, SessionId,
	SessionSummary, TurnId, TurnRecord, TurnRole, UserSettings,
};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
	#[error("SQLite error: {0}")]
	Sql(#[from] rusqlite::Error),
	#[error("JSON serialization error: {0}")]
	Json(#[from] serde_json::Error),
	#[error("invalid UUID in database: {0}")]
	Uuid(#[from] uuid::Error),
	#[error("IO error creating database directory: {0}")]
	Io(#[from] std::io::Error),
}

pub struct CoachStore {
	conn: Connection,
}

impl CoachStore {
	pub fn open(path: &Path) -> Result<Self, StorageError> {
		if let Some(parent) = path.parent()
			&& !parent.as_os_str().is_empty()
		{
			std::fs::create_dir_all(parent)?;
		}
		let conn = Connection::open(path)?;
		let store = Self { conn };
		store.configure_and_migrate()?;
		Ok(store)
	}

	pub fn open_in_memory() -> Result<Self, StorageError> {
		let conn = Connection::open_in_memory()?;
		let store = Self { conn };
		store.configure_and_migrate()?;
		Ok(store)
	}

	pub fn journal_mode(&self) -> Result<String, StorageError> {
		let mode: String = self
			.conn
			.query_row("PRAGMA journal_mode;", [], |row| row.get(0))?;
		Ok(mode)
	}

	#[cfg(test)]
	pub fn table_names(&self) -> Result<Vec<String>, StorageError> {
		let mut stmt = self
			.conn
			.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?;
		let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
		let mut names = Vec::new();
		for r in rows {
			names.push(r?);
		}
		Ok(names)
	}

	fn configure_and_migrate(&self) -> Result<(), StorageError> {
		self.conn.execute_batch(
			"
			PRAGMA journal_mode = WAL;
			PRAGMA foreign_keys = ON;
			PRAGMA busy_timeout = 5000;

			CREATE TABLE IF NOT EXISTS sessions (
				id TEXT PRIMARY KEY,
				profile_json TEXT NOT NULL,
				active_review_item_ids_json TEXT NOT NULL DEFAULT '[]',
				material_id TEXT,
				created_at_ms INTEGER NOT NULL,
				ended_at_ms INTEGER
			);

			CREATE TABLE IF NOT EXISTS turns (
				id TEXT PRIMARY KEY,
				session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
				seq INTEGER NOT NULL,
				role TEXT NOT NULL,
				fast_transcript TEXT NOT NULL,
				audio_rel_path TEXT,
				duration_ms INTEGER NOT NULL DEFAULT 0,
				created_at_ms INTEGER NOT NULL
			);
			CREATE INDEX IF NOT EXISTS idx_turns_session_seq ON turns(session_id, seq);

			CREATE TABLE IF NOT EXISTS turn_analyses (
				turn_id TEXT PRIMARY KEY REFERENCES turns(id) ON DELETE CASCADE,
				status TEXT NOT NULL,
				verbatim_text TEXT NOT NULL,
				words_json TEXT NOT NULL DEFAULT '[]',
				prosody_json TEXT,
				diagnosis_json TEXT NOT NULL,
				error_message TEXT,
				updated_at_ms INTEGER NOT NULL
			);

			CREATE TABLE IF NOT EXISTS retry_drills (
				id TEXT PRIMARY KEY,
				source_turn_id TEXT NOT NULL REFERENCES turns(id) ON DELETE CASCADE,
				target_text TEXT NOT NULL,
				audio_rel_path TEXT NOT NULL,
				before_score REAL NOT NULL,
				after_score REAL NOT NULL,
				words_json TEXT NOT NULL DEFAULT '[]',
				created_at_ms INTEGER NOT NULL
			);

			CREATE TABLE IF NOT EXISTS review_items (
				id TEXT PRIMARY KEY,
				session_id TEXT REFERENCES sessions(id) ON DELETE CASCADE,
				kind TEXT NOT NULL,
				key TEXT NOT NULL UNIQUE,
				prompt_hint TEXT NOT NULL,
				examples_json TEXT NOT NULL DEFAULT '[]',
				focus_words_json TEXT NOT NULL DEFAULT '[]',
				stability REAL NOT NULL,
				difficulty REAL NOT NULL,
				reps INTEGER NOT NULL,
				lapses INTEGER NOT NULL,
				state TEXT NOT NULL,
				due_at_ms INTEGER NOT NULL,
				last_reviewed_at_ms INTEGER
			);
			CREATE INDEX IF NOT EXISTS idx_review_items_due ON review_items(due_at_ms);

			CREATE TABLE IF NOT EXISTS materials (
				id TEXT PRIMARY KEY,
				source_ref TEXT NOT NULL,
				source_type TEXT NOT NULL,
				title TEXT NOT NULL,
				summary_zh TEXT NOT NULL,
				collocations_json TEXT NOT NULL DEFAULT '[]',
				discussion_prompt TEXT NOT NULL,
				clip_audio_rel_path TEXT,
				clip_transcript TEXT,
				created_at_ms INTEGER NOT NULL
			);

			CREATE TABLE IF NOT EXISTS app_settings (
				key TEXT PRIMARY KEY,
				value_json TEXT NOT NULL,
				updated_at_ms INTEGER NOT NULL
			);

			CREATE TABLE IF NOT EXISTS learner_memory (
				key TEXT PRIMARY KEY,
				kind TEXT NOT NULL,
				summary TEXT NOT NULL,
				updated_at_ms INTEGER NOT NULL
			);
			CREATE INDEX IF NOT EXISTS idx_learner_memory_updated ON learner_memory(updated_at_ms DESC);

			CREATE TABLE IF NOT EXISTS course_progress (
				drill_id TEXT PRIMARY KEY,
				accent TEXT NOT NULL,
				unit_id TEXT NOT NULL,
				best_score REAL NOT NULL,
				attempts INTEGER NOT NULL,
				passed INTEGER NOT NULL,
				last_practiced_at_ms INTEGER NOT NULL
			);
			CREATE INDEX IF NOT EXISTS idx_course_progress_accent ON course_progress(accent, unit_id);
			",
		)?;

		let existing_columns = {
			let mut stmt = self.conn.prepare("PRAGMA table_info(review_items)")?;
			let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
			let mut cols = Vec::new();
			for col in rows {
				cols.push(col?);
			}
			cols
		};
		if !existing_columns.iter().any(|c| c == "session_id") {
			self.conn.execute(
				"ALTER TABLE review_items ADD COLUMN session_id TEXT REFERENCES sessions(id) ON DELETE CASCADE",
				[],
			)?;
		}
		if !existing_columns.iter().any(|c| c == "focus_words_json") {
			self.conn.execute(
				"ALTER TABLE review_items ADD COLUMN focus_words_json TEXT NOT NULL DEFAULT '[]'",
				[],
			)?;
		}
		self.conn.execute(
			"CREATE INDEX IF NOT EXISTS idx_review_items_session_due ON review_items(session_id, due_at_ms)",
			[],
		)?;
		Ok(())
	}

	pub fn create_session(
		&self,
		session_id: SessionId,
		profile: &LearnerProfile,
		active_review_ids: &[ReviewItemId],
		created_at_ms: i64,
	) -> Result<(), StorageError> {
		let profile_json = serde_json::to_string(profile)?;
		let review_json = serde_json::to_string(active_review_ids)?;
		self.conn.execute(
			"INSERT INTO sessions (id, profile_json, active_review_item_ids_json, created_at_ms)
			 VALUES (?1, ?2, ?3, ?4)",
			params![session_id.as_str(), profile_json, review_json, created_at_ms],
		)?;
		Ok(())
	}

	pub fn ensure_session_exists(
		&self,
		session_id: SessionId,
		profile: &LearnerProfile,
		created_at_ms: i64,
	) -> Result<(), StorageError> {
		let profile_json = serde_json::to_string(profile)?;
		self.conn.execute(
			"INSERT OR IGNORE INTO sessions (id, profile_json, active_review_item_ids_json, created_at_ms)
			 VALUES (?1, ?2, '[]', ?3)",
			params![session_id.as_str(), profile_json, created_at_ms],
		)?;
		Ok(())
	}

	pub fn latest_session(&self) -> Result<Option<(SessionId, LearnerProfile)>, StorageError> {
		let row = self
			.conn
			.query_row(
				"SELECT id, profile_json FROM sessions ORDER BY created_at_ms DESC LIMIT 1",
				[],
				|r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
			)
			.optional()?;
		match row {
			Some((id_str, profile_json)) => {
				let id = SessionId::parse(&id_str)?;
				let profile: LearnerProfile = serde_json::from_str(&profile_json)?;
				Ok(Some((id, profile)))
			}
			None => Ok(None),
		}
	}

	pub fn get_session_profile(
		&self,
		session_id: SessionId,
	) -> Result<Option<LearnerProfile>, StorageError> {
		let row = self
			.conn
			.query_row(
				"SELECT profile_json FROM sessions WHERE id = ?1",
				params![session_id.as_str()],
				|r| r.get::<_, String>(0),
			)
			.optional()?;
		match row {
			Some(json) => Ok(Some(serde_json::from_str(&json)?)),
			None => Ok(None),
		}
	}

	pub fn update_session_profile(
		&self,
		session_id: SessionId,
		profile: &LearnerProfile,
	) -> Result<(), StorageError> {
		let profile_json = serde_json::to_string(profile)?;
		self.conn.execute(
			"UPDATE sessions SET profile_json = ?1 WHERE id = ?2",
			params![profile_json, session_id.as_str()],
		)?;
		Ok(())
	}

	pub fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, StorageError> {
		self.query_sessions(false, limit)
	}

	pub fn list_non_empty_sessions(
		&self,
		limit: usize,
	) -> Result<Vec<SessionSummary>, StorageError> {
		self.query_sessions(true, limit)
	}

	fn query_sessions(
		&self,
		only_non_empty: bool,
		limit: usize,
	) -> Result<Vec<SessionSummary>, StorageError> {
		let where_clause = if only_non_empty {
			"WHERE EXISTS (SELECT 1 FROM turns t WHERE t.session_id = s.id)"
		} else {
			""
		};
		let sql = format!(
			"SELECT s.id, s.created_at_ms, s.profile_json,
			        (SELECT COUNT(*) FROM turns t WHERE t.session_id = s.id),
			        COALESCE((SELECT t2.fast_transcript FROM turns t2 WHERE t2.session_id = s.id ORDER BY t2.seq DESC LIMIT 1), ''),
			        (SELECT COUNT(*) FROM turns t WHERE t.session_id = s.id AND t.role = 'user'),
			        COALESCE(
			            (SELECT t1.fast_transcript FROM turns t1 WHERE t1.session_id = s.id AND t1.role = 'user' ORDER BY t1.seq ASC LIMIT 1),
			            (SELECT t1.fast_transcript FROM turns t1 WHERE t1.session_id = s.id ORDER BY t1.seq ASC LIMIT 1),
			            ''
			        )
			 FROM sessions s
			 {where_clause}
			 ORDER BY s.created_at_ms DESC
			 LIMIT ?1"
		);
		let mut stmt = self.conn.prepare(&sql)?;
		let rows = stmt.query_map(params![limit as i64], |r| {
			Ok((
				r.get::<_, String>(0)?,
				r.get::<_, i64>(1)?,
				r.get::<_, String>(2)?,
				r.get::<_, i64>(3)?,
				r.get::<_, String>(4)?,
				r.get::<_, i64>(5)?,
				r.get::<_, String>(6)?,
			))
		})?;
		let mut out = Vec::new();
		for row in rows {
			let (
				id_s,
				created_at_ms,
				profile_json,
				turn_count,
				last_preview,
				user_turn_count,
				first_turn_preview,
			) = row?;
			let scenario = serde_json::from_str::<LearnerProfile>(&profile_json)
				.map(|p| p.scenario)
				.unwrap_or_else(|_| "English Practice".to_string());
			out.push(SessionSummary {
				session_id: SessionId::parse(&id_s)?,
				created_at_ms,
				scenario,
				turn_count: turn_count.max(0) as usize,
				last_preview,
				user_turn_count: user_turn_count.max(0) as usize,
				first_turn_preview,
			});
		}
		Ok(out)
	}

	pub fn delete_session(&self, session_id: SessionId) -> Result<bool, StorageError> {
		let sid = session_id.as_str();
		self.conn.execute(
			"DELETE FROM review_items WHERE session_id = ?1",
			params![&sid],
		)?;
		let affected = self
			.conn
			.execute("DELETE FROM sessions WHERE id = ?1", params![&sid])?;
		Ok(affected > 0)
	}

	pub fn delete_other_sessions(
		&self,
		keep_session_id: SessionId,
	) -> Result<Vec<SessionId>, StorageError> {
		let keep_sid = keep_session_id.as_str();
		let deleted = {
			let mut stmt = self
				.conn
				.prepare("SELECT id FROM sessions WHERE id != ?1")?;
			let rows = stmt.query_map(params![&keep_sid], |r| r.get::<_, String>(0))?;
			let mut ids = Vec::new();
			for row in rows {
				ids.push(SessionId::parse(&row?)?);
			}
			ids
		};
		self.conn.execute(
			"DELETE FROM review_items WHERE session_id IS NULL OR session_id != ?1",
			params![&keep_sid],
		)?;
		self.conn
			.execute("DELETE FROM sessions WHERE id != ?1", params![&keep_sid])?;
		Ok(deleted)
	}

	pub fn delete_empty_sessions(&self) -> Result<usize, StorageError> {
		let affected = self.conn.execute(
			"DELETE FROM sessions
			 WHERE NOT EXISTS (SELECT 1 FROM turns t WHERE t.session_id = sessions.id)
			   AND NOT EXISTS (SELECT 1 FROM review_items r WHERE r.session_id = sessions.id)",
			[],
		)?;
		Ok(affected)
	}

	pub fn insert_turn(&self, turn: &TurnRecord) -> Result<(), StorageError> {
		let role = match turn.role {
			TurnRole::User => "user",
			TurnRole::Assistant => "assistant",
		};
		self.conn.execute(
			"INSERT INTO turns (id, session_id, seq, role, fast_transcript, audio_rel_path, duration_ms, created_at_ms)
			 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
			params![
				turn.turn_id.as_str(),
				turn.session_id.as_str(),
				turn.seq,
				role,
				turn.fast_transcript,
				turn.audio_rel_path,
				turn.duration_ms.0,
				turn.created_at_epoch_ms
			],
		)?;
		Ok(())
	}

	pub fn list_turns(&self, session_id: SessionId) -> Result<Vec<TurnRecord>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT id, session_id, seq, role, fast_transcript, audio_rel_path, duration_ms, created_at_ms
			 FROM turns WHERE session_id = ?1 ORDER BY seq ASC",
		)?;
		let rows = stmt.query_map(params![session_id.as_str()], |r| {
			Ok((
				r.get::<_, String>(0)?,
				r.get::<_, String>(1)?,
				r.get::<_, u32>(2)?,
				r.get::<_, String>(3)?,
				r.get::<_, String>(4)?,
				r.get::<_, Option<String>>(5)?,
				r.get::<_, u32>(6)?,
				r.get::<_, i64>(7)?,
			))
		})?;
		let mut turns = Vec::new();
		for row in rows {
			let (id_s, sid_s, seq, role_s, text, audio_rel_path, dur, ts) = row?;
			turns.push(TurnRecord {
				turn_id: TurnId::parse(&id_s)?,
				session_id: SessionId::parse(&sid_s)?,
				seq,
				role: if role_s == "user" {
					TurnRole::User
				} else {
					TurnRole::Assistant
				},
				fast_transcript: text,
				audio_rel_path,
				duration_ms: Millis(dur),
				created_at_epoch_ms: ts,
			});
		}
		Ok(turns)
	}

	pub fn upsert_turn_analysis(
		&self,
		diagnosis: &CoachDiagnosis,
		updated_at_ms: i64,
	) -> Result<(), StorageError> {
		let status = match diagnosis.status {
			AnalysisStatus::Pending => "pending",
			AnalysisStatus::Running => "running",
			AnalysisStatus::Completed => "completed",
			AnalysisStatus::Failed => "failed",
		};
		let words_json = serde_json::to_string(&diagnosis.words)?;
		let prosody_json = diagnosis
			.prosody
			.as_ref()
			.map(serde_json::to_string)
			.transpose()?;
		let diagnosis_json = serde_json::to_string(diagnosis)?;

		self.conn.execute(
			"INSERT INTO turn_analyses (turn_id, status, verbatim_text, words_json, prosody_json, diagnosis_json, error_message, updated_at_ms)
			 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
			 ON CONFLICT(turn_id) DO UPDATE SET
			   status = excluded.status,
			   verbatim_text = excluded.verbatim_text,
			   words_json = excluded.words_json,
			   prosody_json = excluded.prosody_json,
			   diagnosis_json = excluded.diagnosis_json,
			   error_message = excluded.error_message,
			   updated_at_ms = excluded.updated_at_ms",
			params![
				diagnosis.turn_id.as_str(),
				status,
				diagnosis.verbatim_text,
				words_json,
				prosody_json,
				diagnosis_json,
				diagnosis.error_message,
				updated_at_ms
			],
		)?;
		Ok(())
	}

	pub fn list_turn_analyses(
		&self,
		session_id: SessionId,
	) -> Result<Vec<CoachDiagnosis>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT a.diagnosis_json
			 FROM turn_analyses a
			 INNER JOIN turns t ON t.id = a.turn_id
			 WHERE t.session_id = ?1
			 ORDER BY t.seq ASC",
		)?;
		let rows = stmt.query_map(params![session_id.as_str()], |r| r.get::<_, String>(0))?;
		let mut cards = Vec::new();
		for row in rows {
			let json = row?;
			cards.push(serde_json::from_str(&json)?);
		}
		Ok(cards)
	}

	pub fn upsert_review_item(&self, item: &ReviewItem) -> Result<(), StorageError> {
		let session_id = item.session_id.map(|id| id.as_str());
		let kind = serde_json::to_string(&item.kind)?;
		let state = serde_json::to_string(&item.state)?;
		let examples_json = serde_json::to_string(&item.examples)?;
		let focus_words_json = serde_json::to_string(&item.focus_words)?;
		self.conn.execute(
			"INSERT INTO review_items (id, session_id, kind, key, prompt_hint, examples_json, focus_words_json, stability, difficulty, reps, lapses, state, due_at_ms, last_reviewed_at_ms)
			 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
			 ON CONFLICT(key) DO UPDATE SET
			   session_id = COALESCE(excluded.session_id, review_items.session_id),
			   prompt_hint = excluded.prompt_hint,
			   examples_json = excluded.examples_json,
			   focus_words_json = excluded.focus_words_json,
			   stability = excluded.stability,
			   difficulty = excluded.difficulty,
			   reps = excluded.reps,
			   lapses = excluded.lapses,
			   state = excluded.state,
			   due_at_ms = excluded.due_at_ms,
			   last_reviewed_at_ms = excluded.last_reviewed_at_ms",
			params![
				item.id.as_str(),
				session_id,
				kind,
				item.key,
				item.prompt_hint,
				examples_json,
				focus_words_json,
				item.stability,
				item.difficulty,
				item.reps,
				item.lapses,
				state,
				item.due_at_ms,
				item.last_reviewed_at_ms
			],
		)?;
		Ok(())
	}

	pub fn get_review_item_by_id(
		&self,
		id: ReviewItemId,
	) -> Result<Option<ReviewItem>, StorageError> {
		let row = self
			.conn
			.query_row(
				"SELECT id, session_id, kind, key, prompt_hint, examples_json, focus_words_json, stability, difficulty, reps, lapses, state, due_at_ms, last_reviewed_at_ms
				 FROM review_items WHERE id = ?1",
				params![id.as_str()],
				extract_review_item_row,
			)
			.optional()?;
		row.map(parse_review_item_row).transpose()
	}

	pub fn get_review_item_by_key(
		&self,
		key: &str,
	) -> Result<Option<ReviewItem>, StorageError> {
		let row = self
			.conn
			.query_row(
				"SELECT id, session_id, kind, key, prompt_hint, examples_json, focus_words_json, stability, difficulty, reps, lapses, state, due_at_ms, last_reviewed_at_ms
				 FROM review_items WHERE key = ?1",
				params![key],
				extract_review_item_row,
			)
			.optional()?;
		row.map(parse_review_item_row).transpose()
	}

	pub fn count_due_review_items(&self, now_ms: i64) -> Result<usize, StorageError> {
		let cnt: i64 = self.conn.query_row(
			"SELECT COUNT(*) FROM review_items WHERE due_at_ms <= ?1",
			params![now_ms],
			|r| r.get(0),
		)?;
		Ok(cnt.max(0) as usize)
	}

	pub fn count_due_review_items_for_session(
		&self,
		session_id: SessionId,
		now_ms: i64,
	) -> Result<usize, StorageError> {
		let cnt: i64 = self.conn.query_row(
			"SELECT COUNT(*) FROM review_items WHERE session_id = ?1 AND due_at_ms <= ?2",
			params![session_id.as_str(), now_ms],
			|r| r.get(0),
		)?;
		Ok(cnt.max(0) as usize)
	}

	pub fn list_due_review_items(
		&self,
		now_ms: i64,
		limit: usize,
	) -> Result<Vec<ReviewItem>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT id, session_id, kind, key, prompt_hint, examples_json, focus_words_json, stability, difficulty, reps, lapses, state, due_at_ms, last_reviewed_at_ms
			 FROM review_items
			 WHERE due_at_ms <= ?1
			 ORDER BY due_at_ms ASC, lapses DESC
			 LIMIT ?2",
		)?;
		let rows = stmt.query_map(params![now_ms, limit as i64], extract_review_item_row)?;
		let mut items = Vec::new();
		for row in rows {
			items.push(parse_review_item_row(row?)?);
		}
		Ok(items)
	}

	pub fn list_due_review_items_for_session(
		&self,
		session_id: SessionId,
		now_ms: i64,
		limit: usize,
	) -> Result<Vec<ReviewItem>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT id, session_id, kind, key, prompt_hint, examples_json, focus_words_json, stability, difficulty, reps, lapses, state, due_at_ms, last_reviewed_at_ms
			 FROM review_items
			 WHERE session_id = ?1 AND due_at_ms <= ?2
			 ORDER BY due_at_ms ASC, lapses DESC
			 LIMIT ?3",
		)?;
		let rows = stmt.query_map(
			params![session_id.as_str(), now_ms, limit as i64],
			extract_review_item_row,
		)?;
		let mut items = Vec::new();
		for row in rows {
			items.push(parse_review_item_row(row?)?);
		}
		Ok(items)
	}

	pub fn delete_review_item(&self, id: ReviewItemId) -> Result<bool, StorageError> {
		let affected = self.conn.execute(
			"DELETE FROM review_items WHERE id = ?1",
			params![id.as_str()],
		)?;
		Ok(affected > 0)
	}

	pub fn clear_review_items_for_session(
		&self,
		session_id: SessionId,
	) -> Result<usize, StorageError> {
		let affected = self.conn.execute(
			"DELETE FROM review_items WHERE session_id = ?1",
			params![session_id.as_str()],
		)?;
		Ok(affected)
	}

	pub fn clear_all_review_items(&self) -> Result<usize, StorageError> {
		let affected = self.conn.execute("DELETE FROM review_items", [])?;
		Ok(affected)
	}

	pub fn insert_material(&self, card: &MaterialCard) -> Result<(), StorageError> {
		let source_type = serde_json::to_string(&card.source_type)?;
		let collocations_json = serde_json::to_string(&card.collocations)?;
		self.conn.execute(
			"INSERT INTO materials (id, source_ref, source_type, title, summary_zh, collocations_json, discussion_prompt, clip_audio_rel_path, clip_transcript, created_at_ms)
			 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
			params![
				card.id.as_str(),
				card.source_ref,
				source_type,
				card.title,
				card.summary_zh,
				collocations_json,
				card.discussion_prompt,
				card.clip_audio_rel_path,
				card.clip_transcript,
				card.created_at_ms
			],
		)?;
		Ok(())
	}

	pub fn list_materials(&self) -> Result<Vec<MaterialCard>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT id, source_ref, source_type, title, summary_zh, collocations_json, discussion_prompt, clip_audio_rel_path, clip_transcript, created_at_ms
			 FROM materials ORDER BY created_at_ms DESC",
		)?;
		let rows = stmt.query_map([], |r| {
			Ok((
				r.get::<_, String>(0)?,
				r.get::<_, String>(1)?,
				r.get::<_, String>(2)?,
				r.get::<_, String>(3)?,
				r.get::<_, String>(4)?,
				r.get::<_, String>(5)?,
				r.get::<_, String>(6)?,
				r.get::<_, Option<String>>(7)?,
				r.get::<_, Option<String>>(8)?,
				r.get::<_, i64>(9)?,
			))
		})?;
		let mut out = Vec::new();
		for row in rows {
			let (id_s, source_ref, st_s, title, summary_zh, col_s, discussion_prompt, clip_audio_rel_path, clip_transcript, created_at_ms) = row?;
			out.push(MaterialCard {
				id: MaterialId::parse(&id_s)?,
				source_ref,
				source_type: serde_json::from_str::<MaterialSourceType>(&st_s)?,
				title,
				summary_zh,
				collocations: serde_json::from_str(&col_s)?,
				discussion_prompt,
				clip_audio_rel_path,
				clip_transcript,
				created_at_ms,
			});
		}
		Ok(out)
	}

	pub fn load_user_settings(&self) -> Result<Option<UserSettings>, StorageError> {
		let row = self
			.conn
			.query_row(
				"SELECT value_json FROM app_settings WHERE key = ?1",
				params!["user_settings"],
				|r| r.get::<_, String>(0),
			)
			.optional()?;
		match row {
			Some(json) => Ok(Some(serde_json::from_str(&json)?)),
			None => Ok(None),
		}
	}

	pub fn save_user_settings(
		&self,
		settings: &UserSettings,
		updated_at_ms: i64,
	) -> Result<(), StorageError> {
		let value_json = serde_json::to_string(settings)?;
		self.conn.execute(
			"INSERT INTO app_settings (key, value_json, updated_at_ms)
			 VALUES (?1, ?2, ?3)
			 ON CONFLICT(key) DO UPDATE SET
			   value_json = excluded.value_json,
			   updated_at_ms = excluded.updated_at_ms",
			params!["user_settings", value_json, updated_at_ms],
		)?;
		Ok(())
	}

	pub fn upsert_learner_memory(&self, item: &LearnerMemoryItem) -> Result<(), StorageError> {
		self.conn.execute(
			"INSERT INTO learner_memory (key, kind, summary, updated_at_ms)
			 VALUES (?1, ?2, ?3, ?4)
			 ON CONFLICT(key) DO UPDATE SET
			   kind = excluded.kind,
			   summary = excluded.summary,
			   updated_at_ms = excluded.updated_at_ms",
			params![item.key, item.kind, item.summary, item.updated_at_ms],
		)?;
		Ok(())
	}

	pub fn list_recent_learner_memories(
		&self,
		limit: usize,
	) -> Result<Vec<LearnerMemoryItem>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT key, kind, summary, updated_at_ms
			 FROM learner_memory
			 ORDER BY updated_at_ms DESC
			 LIMIT ?1",
		)?;
		let rows = stmt.query_map(params![limit as i64], |r| {
			Ok(LearnerMemoryItem {
				key: r.get(0)?,
				kind: r.get(1)?,
				summary: r.get(2)?,
				updated_at_ms: r.get(3)?,
			})
		})?;
		let mut out = Vec::new();
		for row in rows {
			out.push(row?);
		}
		Ok(out)
	}

	pub fn upsert_course_drill_progress(
		&self,
		drill_id: &str,
		accent: TargetAccent,
		unit_id: &str,
		score: f32,
		passed: bool,
		now_ms: i64,
	) -> Result<CourseDrillProgress, StorageError> {
		let progress = self.conn.query_row(
			"INSERT INTO course_progress (
				drill_id, accent, unit_id, best_score, attempts, passed, last_practiced_at_ms
			 )
			 VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6)
			 ON CONFLICT(drill_id) DO UPDATE SET
				accent = excluded.accent,
				unit_id = excluded.unit_id,
				best_score = MAX(course_progress.best_score, excluded.best_score),
				attempts = course_progress.attempts + 1,
				passed = CASE WHEN course_progress.passed != 0 OR excluded.passed != 0 THEN 1 ELSE 0 END,
				last_practiced_at_ms = excluded.last_practiced_at_ms
			 RETURNING drill_id, accent, unit_id, best_score, attempts, passed, last_practiced_at_ms",
			params![
				drill_id,
				accent_to_str(accent),
				unit_id,
				f64::from(score),
				i64::from(passed),
				now_ms
			],
			extract_course_progress_row,
		)?;
		Ok(progress)
	}

	pub fn list_course_progress(&self) -> Result<Vec<CourseDrillProgress>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT drill_id, accent, unit_id, best_score, attempts, passed, last_practiced_at_ms
			 FROM course_progress
			 ORDER BY drill_id ASC",
		)?;
		let rows = stmt.query_map([], extract_course_progress_row)?;
		let mut out = Vec::new();
		for row in rows {
			out.push(row?);
		}
		Ok(out)
	}

	pub fn list_course_progress_for_accent(
		&self,
		accent: TargetAccent,
	) -> Result<Vec<CourseDrillProgress>, StorageError> {
		let mut stmt = self.conn.prepare(
			"SELECT drill_id, accent, unit_id, best_score, attempts, passed, last_practiced_at_ms
			 FROM course_progress
			 WHERE accent = ?1
			 ORDER BY drill_id ASC",
		)?;
		let rows = stmt.query_map(params![accent_to_str(accent)], extract_course_progress_row)?;
		let mut out = Vec::new();
		for row in rows {
			out.push(row?);
		}
		Ok(out)
	}

	pub fn reset_course_progress_for_accent(
		&self,
		accent: TargetAccent,
	) -> Result<usize, StorageError> {
		let affected = self.conn.execute(
			"DELETE FROM course_progress WHERE accent = ?1",
			params![accent_to_str(accent)],
		)?;
		Ok(affected)
	}
}

fn accent_to_str(accent: TargetAccent) -> &'static str {
	match accent {
		TargetAccent::GeneralAmerican => "general_american",
		TargetAccent::BritishRp => "british_rp",
	}
}

fn accent_from_str(value: &str) -> Result<TargetAccent, rusqlite::Error> {
	match value {
		"general_american" => Ok(TargetAccent::GeneralAmerican),
		"british_rp" => Ok(TargetAccent::BritishRp),
		other => Err(rusqlite::Error::FromSqlConversionFailure(
			1,
			rusqlite::types::Type::Text,
			Box::new(std::io::Error::new(
				std::io::ErrorKind::InvalidData,
				format!("unknown target accent: {other}"),
			)),
		)),
	}
}

fn extract_course_progress_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<CourseDrillProgress> {
	let accent_raw: String = r.get(1)?;
	let best_score: f64 = r.get(3)?;
	let passed: i64 = r.get(5)?;
	Ok(CourseDrillProgress {
		drill_id: r.get(0)?,
		accent: accent_from_str(&accent_raw)?,
		unit_id: r.get(2)?,
		best_score: best_score as f32,
		attempts: r.get(4)?,
		passed: passed != 0,
		last_practiced_at_ms: r.get(6)?,
	})
}

struct RawReviewItemRow {
	id: String,
	session_id: Option<String>,
	kind: String,
	key: String,
	prompt_hint: String,
	examples: String,
	focus_words: String,
	stability: f64,
	difficulty: f64,
	reps: u32,
	lapses: u32,
	state: String,
	due_at_ms: i64,
	last_reviewed_at_ms: Option<i64>,
}

fn extract_review_item_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RawReviewItemRow> {
	Ok(RawReviewItemRow {
		id: r.get(0)?,
		session_id: r.get(1)?,
		kind: r.get(2)?,
		key: r.get(3)?,
		prompt_hint: r.get(4)?,
		examples: r.get(5)?,
		focus_words: r.get(6)?,
		stability: r.get(7)?,
		difficulty: r.get(8)?,
		reps: r.get(9)?,
		lapses: r.get(10)?,
		state: r.get(11)?,
		due_at_ms: r.get(12)?,
		last_reviewed_at_ms: r.get(13)?,
	})
}

fn parse_review_item_row(row: RawReviewItemRow) -> Result<ReviewItem, StorageError> {
	Ok(ReviewItem {
		id: ReviewItemId::parse(&row.id)?,
		session_id: row
			.session_id
			.as_deref()
			.map(SessionId::parse)
			.transpose()?,
		kind: serde_json::from_str::<ReviewItemKind>(&row.kind)?,
		key: row.key,
		prompt_hint: row.prompt_hint,
		examples: serde_json::from_str(&row.examples)?,
		focus_words: serde_json::from_str(&row.focus_words)?,
		stability: row.stability,
		difficulty: row.difficulty,
		reps: row.reps,
		lapses: row.lapses,
		state: serde_json::from_str::<FsrsState>(&row.state)?,
		due_at_ms: row.due_at_ms,
		last_reviewed_at_ms: row.last_reviewed_at_ms,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use roarel_domain::models::{AnalysisStatus, CoachDiagnosis, LearnerProfile};

	#[test]
	fn opens_file_db_in_wal_mode_with_all_nine_tables() {
		let temp = std::env::temp_dir().join(format!("coach_test_{}.db", uuid::Uuid::now_v7()));
		let store = CoachStore::open(&temp).expect("open temp db");
		assert_eq!(store.journal_mode().unwrap().to_lowercase(), "wal");

		let tables = store.table_names().unwrap();
		for required in [
			"app_settings",
			"course_progress",
			"learner_memory",
			"materials",
			"retry_drills",
			"review_items",
			"sessions",
			"turn_analyses",
			"turns",
		] {
			assert!(
				tables.contains(&required.to_string()),
				"missing table {required}"
			);
		}
		drop(store);
		let _ = std::fs::remove_file(&temp);
		let _ = std::fs::remove_file(temp.with_extension("db-wal"));
		let _ = std::fs::remove_file(temp.with_extension("db-shm"));
	}

	#[test]
	fn persists_turns_and_independent_turn_analyses_roundtrip() {
		let store = CoachStore::open_in_memory().unwrap();
		let sid = SessionId::new_v7();
		store
			.create_session(sid, &LearnerProfile::default(), &[], 1_000)
			.unwrap();

		let tid = TurnId::new_v7();
		let turn = TurnRecord {
			turn_id: tid,
			session_id: sid,
			seq: 1,
			role: TurnRole::User,
			fast_transcript: "I think I very like this movie.".into(),
			audio_rel_path: Some("audio/s/t.wav".into()),
			duration_ms: Millis(2400),
			created_at_epoch_ms: 1_100,
		};
		store.insert_turn(&turn).unwrap();

		let pending = CoachDiagnosis::pending(tid, turn.fast_transcript);
		store.upsert_turn_analysis(&pending, 1_150).unwrap();

		let mut completed = pending;
		completed.status = AnalysisStatus::Completed;
		completed.grammar_corrected = "I really like this movie.".into();
		store.upsert_turn_analysis(&completed, 1_500).unwrap();

		let turns = store.list_turns(sid).unwrap();
		assert_eq!(turns.len(), 1);
		assert_eq!(turns[0].fast_transcript, "I think I very like this movie.");

		let cards = store.list_turn_analyses(sid).unwrap();
		assert_eq!(cards.len(), 1);
		assert_eq!(cards[0].status, AnalysisStatus::Completed);
		assert_eq!(cards[0].grammar_corrected, "I really like this movie.");
	}

	#[test]
	fn persists_and_overwrites_user_settings_roundtrip() {
		use roarel_domain::config::{TargetAccent, TurnModeConfig, UiLocale};

		let store = CoachStore::open_in_memory().unwrap();
		assert_eq!(store.load_user_settings().unwrap(), None);

		let initial = UserSettings {
			ui_locale: UiLocale::ZhTw,
			target_accent: TargetAccent::GeneralAmerican,
			voice_id: Some("af_heart".into()),
			proficiency_level: "B1-B2".into(),
			speech_rate: 1.0,
			turn_mode: TurnModeConfig::PushToTalk,
			silence_grace_ms: 1800,
			mission_target_turns: 5,
			guided_uptake: true,
			auto_check_updates: true,
		};
		store.save_user_settings(&initial, 1_000).unwrap();
		assert_eq!(store.load_user_settings().unwrap(), Some(initial));

		let updated = UserSettings {
			ui_locale: UiLocale::En,
			target_accent: TargetAccent::BritishRp,
			voice_id: Some("bf_emma".into()),
			proficiency_level: "C1".into(),
			speech_rate: 1.15,
			turn_mode: TurnModeConfig::HandsFree,
			silence_grace_ms: 1200,
			mission_target_turns: 8,
			guided_uptake: false,
			auto_check_updates: false,
		};
		store.save_user_settings(&updated, 2_000).unwrap();
		assert_eq!(store.load_user_settings().unwrap(), Some(updated));
	}

	#[test]
	fn delete_session_cascades_turns_and_analyses() {
		let store = CoachStore::open_in_memory().unwrap();
		let s1 = SessionId::new_v7();
		let s2 = SessionId::new_v7();
		store
			.create_session(s1, &LearnerProfile::default(), &[], 1_000)
			.unwrap();
		store
			.create_session(s2, &LearnerProfile::default(), &[], 2_000)
			.unwrap();

		let t1 = TurnId::new_v7();
		let t2 = TurnId::new_v7();
		store
			.insert_turn(&TurnRecord {
				turn_id: t1,
				session_id: s1,
				seq: 1,
				role: TurnRole::User,
				fast_transcript: "Session one turn".into(),
				audio_rel_path: None,
				duration_ms: Millis(1200),
				created_at_epoch_ms: 1_100,
			})
			.unwrap();
		store
			.insert_turn(&TurnRecord {
				turn_id: t2,
				session_id: s2,
				seq: 1,
				role: TurnRole::User,
				fast_transcript: "Session two turn".into(),
				audio_rel_path: None,
				duration_ms: Millis(1500),
				created_at_epoch_ms: 2_100,
			})
			.unwrap();
		store
			.upsert_turn_analysis(&CoachDiagnosis::pending(t1, "Session one turn".into()), 1_200)
			.unwrap();
		store
			.upsert_turn_analysis(&CoachDiagnosis::pending(t2, "Session two turn".into()), 2_200)
			.unwrap();

		assert!(store.delete_session(s1).unwrap());
		assert!(!store.delete_session(s1).unwrap());

		assert!(store.get_session_profile(s1).unwrap().is_none());
		assert!(store.list_turns(s1).unwrap().is_empty());
		assert!(store.list_turn_analyses(s1).unwrap().is_empty());

		let remaining_analyses: i64 = store
			.conn
			.query_row("SELECT COUNT(*) FROM turn_analyses", [], |r| r.get(0))
			.unwrap();
		assert_eq!(remaining_analyses, 1);

		assert!(store.get_session_profile(s2).unwrap().is_some());
		assert_eq!(store.list_turns(s2).unwrap().len(), 1);
		assert_eq!(store.list_turn_analyses(s2).unwrap().len(), 1);
	}

	#[test]
	fn delete_other_sessions_keeps_only_active_session() {
		let store = CoachStore::open_in_memory().unwrap();
		let old1 = SessionId::new_v7();
		let old2 = SessionId::new_v7();
		let active = SessionId::new_v7();
		store
			.create_session(old1, &LearnerProfile::default(), &[], 1_000)
			.unwrap();
		store
			.create_session(old2, &LearnerProfile::default(), &[], 2_000)
			.unwrap();
		store
			.create_session(active, &LearnerProfile::default(), &[], 3_000)
			.unwrap();

		let deleted = store.delete_other_sessions(active).unwrap();
		assert_eq!(deleted.len(), 2);
		assert!(deleted.contains(&old1));
		assert!(deleted.contains(&old2));
		assert!(!deleted.contains(&active));

		let remaining = store.list_sessions(10).unwrap();
		assert_eq!(remaining.len(), 1);
		assert_eq!(remaining[0].session_id, active);

		assert!(store.delete_other_sessions(active).unwrap().is_empty());
	}

	fn make_review_item(
		session_id: Option<SessionId>,
		key: &str,
		due_at_ms: i64,
		focus_words: &[&str],
	) -> ReviewItem {
		ReviewItem {
			id: ReviewItemId::new_v7(),
			session_id,
			kind: ReviewItemKind::Phoneme,
			key: key.to_string(),
			prompt_hint: format!("Hint for {key}"),
			examples: vec![format!("Sentence covering {key}.")],
			focus_words: focus_words.iter().map(|w| w.to_string()).collect(),
			stability: 1.0,
			difficulty: 5.0,
			reps: 0,
			lapses: 0,
			state: FsrsState::New,
			due_at_ms,
			last_reviewed_at_ms: None,
		}
	}

	#[test]
	fn review_items_scope_to_session_and_cascade_on_session_cleanup() {
		let store = CoachStore::open_in_memory().unwrap();
		let s1 = SessionId::new_v7();
		let s2 = SessionId::new_v7();
		let s3 = SessionId::new_v7();
		for (sid, ts) in [(s1, 1_000), (s2, 2_000), (s3, 3_000)] {
			store
				.create_session(sid, &LearnerProfile::default(), &[], ts)
				.unwrap();
		}

		let item_s1_due = make_review_item(Some(s1), "sentence:s1-due", 1_000, &["tech", "startup"]);
		let item_s1_future = make_review_item(Some(s1), "sentence:s1-future", 9_000, &["future"]);
		let item_s2_due = make_review_item(Some(s2), "sentence:s2-due", 1_500, &["circle back"]);
		let item_s3_due = make_review_item(Some(s3), "sentence:s3-due", 2_000, &["wind down"]);
		let item_orphan = make_review_item(None, "word:legacy-orphan", 500, &[]);

		for item in [
			&item_s1_due,
			&item_s1_future,
			&item_s2_due,
			&item_s3_due,
			&item_orphan,
		] {
			store.upsert_review_item(item).unwrap();
		}

		let loaded = store.get_review_item_by_id(item_s1_due.id).unwrap().unwrap();
		assert_eq!(loaded.session_id, Some(s1));
		assert_eq!(loaded.focus_words, vec!["tech", "startup"]);

		assert_eq!(store.count_due_review_items_for_session(s1, 5_000).unwrap(), 1);
		let s1_due = store.list_due_review_items_for_session(s1, 5_000, 10).unwrap();
		assert_eq!(s1_due.len(), 1);
		assert_eq!(s1_due[0].id, item_s1_due.id);

		assert_eq!(store.count_due_review_items_for_session(s2, 5_000).unwrap(), 1);
		assert_eq!(store.count_due_review_items_for_session(s3, 5_000).unwrap(), 1);

		assert!(store.delete_session(s1).unwrap());
		assert_eq!(store.count_due_review_items_for_session(s1, 10_000).unwrap(), 0);
		assert!(store.get_review_item_by_id(item_s1_due.id).unwrap().is_none());
		assert!(store.get_review_item_by_id(item_s1_future.id).unwrap().is_none());
		assert!(store.get_review_item_by_id(item_s2_due.id).unwrap().is_some());
		assert!(store.get_review_item_by_id(item_s3_due.id).unwrap().is_some());
		assert!(store.get_review_item_by_id(item_orphan.id).unwrap().is_some());

		let deleted = store.delete_other_sessions(s3).unwrap();
		assert_eq!(deleted, vec![s2]);
		assert!(store.get_review_item_by_id(item_s2_due.id).unwrap().is_none());
		assert!(store.get_review_item_by_id(item_orphan.id).unwrap().is_none());
		let remaining_s3 = store.list_due_review_items_for_session(s3, 5_000, 10).unwrap();
		assert_eq!(remaining_s3.len(), 1);
		assert_eq!(remaining_s3[0].id, item_s3_due.id);
		assert_eq!(store.count_due_review_items(10_000).unwrap(), 1);
	}

	#[test]
	fn delete_and_clear_review_items_work() {
		let store = CoachStore::open_in_memory().unwrap();
		let s1 = SessionId::new_v7();
		let s2 = SessionId::new_v7();
		store
			.create_session(s1, &LearnerProfile::default(), &[], 1_000)
			.unwrap();
		store
			.create_session(s2, &LearnerProfile::default(), &[], 2_000)
			.unwrap();

		let i1 = make_review_item(Some(s1), "sentence:one", 100, &["one"]);
		let i2 = make_review_item(Some(s1), "sentence:two", 200, &["two"]);
		let i3 = make_review_item(Some(s1), "sentence:three", 300, &["three"]);
		let i4 = make_review_item(Some(s2), "sentence:four", 400, &["four"]);
		let i5 = make_review_item(None, "sentence:five", 500, &["five"]);

		for item in [&i1, &i2, &i3, &i4, &i5] {
			store.upsert_review_item(item).unwrap();
		}

		assert!(store.delete_review_item(i1.id).unwrap());
		assert!(!store.delete_review_item(i1.id).unwrap());
		assert!(store.get_review_item_by_id(i1.id).unwrap().is_none());
		assert_eq!(store.count_due_review_items_for_session(s1, 1_000).unwrap(), 2);

		let cleared_s1 = store.clear_review_items_for_session(s1).unwrap();
		assert_eq!(cleared_s1, 2);
		assert_eq!(store.count_due_review_items_for_session(s1, 1_000).unwrap(), 0);
		assert_eq!(store.count_due_review_items_for_session(s2, 1_000).unwrap(), 1);
		assert_eq!(store.count_due_review_items(1_000).unwrap(), 2);

		let cleared_all = store.clear_all_review_items().unwrap();
		assert_eq!(cleared_all, 2);
		assert_eq!(store.count_due_review_items(1_000).unwrap(), 0);
	}

	#[test]
	fn migrates_legacy_review_items_table_adding_session_and_focus_columns() {
		let temp = std::env::temp_dir().join(format!(
			"coach_legacy_migration_{}.db",
			uuid::Uuid::now_v7()
		));
		let legacy_id = ReviewItemId::new_v7();
		{
			let raw_conn = Connection::open(&temp).unwrap();
			raw_conn
				.execute_batch(
					"
					CREATE TABLE review_items (
						id TEXT PRIMARY KEY,
						kind TEXT NOT NULL,
						key TEXT NOT NULL UNIQUE,
						prompt_hint TEXT NOT NULL,
						examples_json TEXT NOT NULL DEFAULT '[]',
						stability REAL NOT NULL,
						difficulty REAL NOT NULL,
						reps INTEGER NOT NULL,
						lapses INTEGER NOT NULL,
						state TEXT NOT NULL,
						due_at_ms INTEGER NOT NULL,
						last_reviewed_at_ms INTEGER
					);
					",
				)
				.unwrap();
			raw_conn
				.execute(
					"INSERT INTO review_items (id, kind, key, prompt_hint, examples_json, stability, difficulty, reps, lapses, state, due_at_ms, last_reviewed_at_ms)
					 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
					params![
						legacy_id.as_str(),
						"\"phoneme\"",
						"word:tech",
						"Practice tech",
						"[\"legacy example\"]",
						1.0_f64,
						5.0_f64,
						1_u32,
						0_u32,
						"\"review\"",
						1_000_i64,
						Option::<i64>::None
					],
				)
				.unwrap();
		}

		let store = CoachStore::open(&temp).expect("migrate legacy db");
		let legacy = store
			.get_review_item_by_key("word:tech")
			.unwrap()
			.expect("legacy item readable");
		assert_eq!(legacy.id, legacy_id);
		assert_eq!(legacy.session_id, None);
		assert!(legacy.focus_words.is_empty());

		let sid = SessionId::new_v7();
		store
			.create_session(sid, &LearnerProfile::default(), &[], 2_000)
			.unwrap();
		let scoped = make_review_item(
			Some(sid),
			"sentence:migrated-session",
			2_500,
			&["tech", "startup"],
		);
		store.upsert_review_item(&scoped).unwrap();

		let fetched = store
			.list_due_review_items_for_session(sid, 3_000, 10)
			.unwrap();
		assert_eq!(fetched.len(), 1);
		assert_eq!(fetched[0].id, scoped.id);
		assert_eq!(fetched[0].session_id, Some(sid));
		assert_eq!(fetched[0].focus_words, vec!["tech", "startup"]);

		drop(store);
		let _ = std::fs::remove_file(&temp);
		let _ = std::fs::remove_file(temp.with_extension("db-wal"));
		let _ = std::fs::remove_file(temp.with_extension("db-shm"));
	}

	#[test]
	fn list_sessions_populates_user_turn_count_and_first_turn_preview() {
		let store = CoachStore::open_in_memory().unwrap();
		let s_mixed = SessionId::new_v7();
		let s_assistant_only = SessionId::new_v7();
		let s_empty = SessionId::new_v7();
		store
			.create_session(s_mixed, &LearnerProfile::default(), &[], 3_000)
			.unwrap();
		store
			.create_session(s_assistant_only, &LearnerProfile::default(), &[], 2_000)
			.unwrap();
		store
			.create_session(s_empty, &LearnerProfile::default(), &[], 1_000)
			.unwrap();

		for (sid, seq, role, text, ts) in [
			(s_mixed, 1, TurnRole::Assistant, "How was your weekend?", 3_100),
			(s_mixed, 2, TurnRole::User, "I tried a new cafe downtown.", 3_200),
			(s_mixed, 3, TurnRole::Assistant, "Nice! What did you order?", 3_300),
			(s_mixed, 4, TurnRole::User, "An iced oat latte.", 3_400),
			(
				s_assistant_only,
				1,
				TurnRole::Assistant,
				"Tell me about your recent project.",
				2_100,
			),
		] {
			store
				.insert_turn(&TurnRecord {
					turn_id: TurnId::new_v7(),
					session_id: sid,
					seq,
					role,
					fast_transcript: text.into(),
					audio_rel_path: None,
					duration_ms: Millis(1_000),
					created_at_epoch_ms: ts,
				})
				.unwrap();
		}

		let sessions = store.list_sessions(10).unwrap();
		assert_eq!(sessions.len(), 3);

		assert_eq!(sessions[0].session_id, s_mixed);
		assert_eq!(sessions[0].turn_count, 4);
		assert_eq!(sessions[0].user_turn_count, 2);
		assert_eq!(
			sessions[0].first_turn_preview,
			"I tried a new cafe downtown."
		);
		assert_eq!(sessions[0].last_preview, "An iced oat latte.");

		assert_eq!(sessions[1].session_id, s_assistant_only);
		assert_eq!(sessions[1].turn_count, 1);
		assert_eq!(sessions[1].user_turn_count, 0);
		assert_eq!(
			sessions[1].first_turn_preview,
			"Tell me about your recent project."
		);
		assert_eq!(
			sessions[1].last_preview,
			"Tell me about your recent project."
		);

		assert_eq!(sessions[2].session_id, s_empty);
		assert_eq!(sessions[2].turn_count, 0);
		assert_eq!(sessions[2].user_turn_count, 0);
		assert_eq!(sessions[2].first_turn_preview, "");
		assert_eq!(sessions[2].last_preview, "");
	}

	#[test]
	fn update_session_profile_persists_updated_profile() {
		let store = CoachStore::open_in_memory().unwrap();
		let sid = SessionId::new_v7();
		let mut profile = LearnerProfile::default();
		store.create_session(sid, &profile, &[], 1_000).unwrap();

		profile.scenario = "Job interview and behavioral storytelling".to_string();
		profile.proficiency_level = "C1".to_string();
		store.update_session_profile(sid, &profile).unwrap();

		let loaded = store.get_session_profile(sid).unwrap().unwrap();
		assert_eq!(loaded, profile);

		let listed = store.list_sessions(5).unwrap();
		assert_eq!(listed.len(), 1);
		assert_eq!(listed[0].scenario, profile.scenario);
	}

	#[test]
	fn learner_memory_upserts_and_lists_recent() {
		let store = CoachStore::open_in_memory().unwrap();
		store
			.upsert_learner_memory(&LearnerMemoryItem {
				key: "fact:role".into(),
				kind: "fact".into(),
				summary: "Works as a backend engineer".into(),
				updated_at_ms: 1_000,
			})
			.unwrap();
		store
			.upsert_learner_memory(&LearnerMemoryItem {
				key: "island:intro".into(),
				kind: "island".into(),
				summary: "Self intro: remote-first, cross-functional".into(),
				updated_at_ms: 2_000,
			})
			.unwrap();
		store
			.upsert_learner_memory(&LearnerMemoryItem {
				key: "fact:role".into(),
				kind: "fact".into(),
				summary: "Works as a systems engineer".into(),
				updated_at_ms: 3_000,
			})
			.unwrap();

		let recent = store.list_recent_learner_memories(4).unwrap();
		assert_eq!(recent.len(), 2);
		assert_eq!(recent[0].key, "fact:role");
		assert_eq!(recent[0].summary, "Works as a systems engineer");
		assert_eq!(recent[1].key, "island:intro");
	}

	#[test]
	fn ensure_session_exists_is_idempotent() {
		let store = CoachStore::open_in_memory().unwrap();
		let sid = SessionId::new_v7();
		let first_profile = LearnerProfile {
			scenario: "First scenario".to_string(),
			..Default::default()
		};
		let second_profile = LearnerProfile {
			scenario: "Second scenario".to_string(),
			..Default::default()
		};

		store
			.ensure_session_exists(sid, &first_profile, 1_000)
			.unwrap();
		store
			.ensure_session_exists(sid, &second_profile, 2_000)
			.unwrap();

		let loaded = store.get_session_profile(sid).unwrap().unwrap();
		assert_eq!(loaded.scenario, "First scenario");
		assert_eq!(store.list_sessions(10).unwrap().len(), 1);
	}

	#[test]
	fn delete_empty_sessions_preserves_sessions_with_turns_or_review_items() {
		let store = CoachStore::open_in_memory().unwrap();
		let s_empty = SessionId::new_v7();
		let s_with_turn = SessionId::new_v7();
		let s_with_review = SessionId::new_v7();
		for (sid, ts) in [
			(s_empty, 1_000),
			(s_with_turn, 2_000),
			(s_with_review, 3_000),
		] {
			store
				.create_session(sid, &LearnerProfile::default(), &[], ts)
				.unwrap();
		}

		store
			.insert_turn(&TurnRecord {
				turn_id: TurnId::new_v7(),
				session_id: s_with_turn,
				seq: 1,
				role: TurnRole::User,
				fast_transcript: "Hello coach".into(),
				audio_rel_path: None,
				duration_ms: Millis(1_000),
				created_at_epoch_ms: 2_100,
			})
			.unwrap();

		let review = make_review_item(Some(s_with_review), "island:intro", 3_100, &["intro"]);
		store.upsert_review_item(&review).unwrap();

		let deleted = store.delete_empty_sessions().unwrap();
		assert_eq!(deleted, 1);
		assert!(store.get_session_profile(s_empty).unwrap().is_none());
		assert!(store.get_session_profile(s_with_turn).unwrap().is_some());
		assert!(store.get_session_profile(s_with_review).unwrap().is_some());
		assert_eq!(store.delete_empty_sessions().unwrap(), 0);
	}

	#[test]
	fn list_non_empty_sessions_excludes_zero_turn_sessions() {
		let store = CoachStore::open_in_memory().unwrap();
		let s_empty = SessionId::new_v7();
		let s_review_only = SessionId::new_v7();
		let s_with_turn = SessionId::new_v7();
		for (sid, ts) in [
			(s_empty, 1_000),
			(s_review_only, 2_000),
			(s_with_turn, 3_000),
		] {
			store
				.create_session(sid, &LearnerProfile::default(), &[], ts)
				.unwrap();
		}

		let review = make_review_item(Some(s_review_only), "island:only", 2_100, &["only"]);
		store.upsert_review_item(&review).unwrap();

		store
			.insert_turn(&TurnRecord {
				turn_id: TurnId::new_v7(),
				session_id: s_with_turn,
				seq: 1,
				role: TurnRole::User,
				fast_transcript: "Real conversation turn".into(),
				audio_rel_path: None,
				duration_ms: Millis(1_200),
				created_at_epoch_ms: 3_100,
			})
			.unwrap();

		assert_eq!(store.list_sessions(10).unwrap().len(), 3);
		let non_empty = store.list_non_empty_sessions(10).unwrap();
		assert_eq!(non_empty.len(), 1);
		assert_eq!(non_empty[0].session_id, s_with_turn);
		assert_eq!(non_empty[0].turn_count, 1);
		assert_eq!(non_empty[0].user_turn_count, 1);
		assert_eq!(non_empty[0].first_turn_preview, "Real conversation turn");
	}

	#[test]
	fn upsert_course_drill_progress_accumulates_attempts_best_score_and_passed() {
		let store = CoachStore::open_in_memory().unwrap();

		let first = store
			.upsert_course_drill_progress(
				"us_u0_d1",
				TargetAccent::GeneralAmerican,
				"us_u0",
				0.64,
				false,
				1_000,
			)
			.unwrap();
		assert_eq!(first.drill_id, "us_u0_d1");
		assert_eq!(first.accent, TargetAccent::GeneralAmerican);
		assert_eq!(first.unit_id, "us_u0");
		assert!((first.best_score - 0.64).abs() < 1e-6);
		assert_eq!(first.attempts, 1);
		assert!(!first.passed);
		assert_eq!(first.last_practiced_at_ms, 1_000);

		let second = store
			.upsert_course_drill_progress(
				"us_u0_d1",
				TargetAccent::GeneralAmerican,
				"us_u0",
				0.86,
				true,
				2_000,
			)
			.unwrap();
		assert!((second.best_score - 0.86).abs() < 1e-6);
		assert_eq!(second.attempts, 2);
		assert!(second.passed);
		assert_eq!(second.last_practiced_at_ms, 2_000);

		let third = store
			.upsert_course_drill_progress(
				"us_u0_d1",
				TargetAccent::GeneralAmerican,
				"us_u0",
				0.55,
				false,
				3_000,
			)
			.unwrap();
		assert!((third.best_score - 0.86).abs() < 1e-6);
		assert_eq!(third.attempts, 3);
		assert!(third.passed);
		assert_eq!(third.last_practiced_at_ms, 3_000);

		let listed = store.list_course_progress().unwrap();
		assert_eq!(listed, vec![third]);
	}

	#[test]
	fn course_progress_listing_and_reset_isolate_accents() {
		let store = CoachStore::open_in_memory().unwrap();

		store
			.upsert_course_drill_progress(
				"us_u1_d2",
				TargetAccent::GeneralAmerican,
				"us_u1",
				0.81,
				true,
				1_000,
			)
			.unwrap();
		store
			.upsert_course_drill_progress(
				"uk_u0_d2",
				TargetAccent::BritishRp,
				"uk_u0",
				0.74,
				true,
				1_100,
			)
			.unwrap();
		store
			.upsert_course_drill_progress(
				"us_u0_d1",
				TargetAccent::GeneralAmerican,
				"us_u0",
				0.68,
				false,
				1_200,
			)
			.unwrap();
		store
			.upsert_course_drill_progress(
				"uk_u0_d1",
				TargetAccent::BritishRp,
				"uk_u0",
				0.90,
				true,
				1_300,
			)
			.unwrap();

		let all_ids: Vec<String> = store
			.list_course_progress()
			.unwrap()
			.into_iter()
			.map(|p| p.drill_id)
			.collect();
		assert_eq!(all_ids, vec!["uk_u0_d1", "uk_u0_d2", "us_u0_d1", "us_u1_d2"]);

		let us_ids: Vec<String> = store
			.list_course_progress_for_accent(TargetAccent::GeneralAmerican)
			.unwrap()
			.into_iter()
			.map(|p| p.drill_id)
			.collect();
		assert_eq!(us_ids, vec!["us_u0_d1", "us_u1_d2"]);

		let uk_ids: Vec<String> = store
			.list_course_progress_for_accent(TargetAccent::BritishRp)
			.unwrap()
			.into_iter()
			.map(|p| p.drill_id)
			.collect();
		assert_eq!(uk_ids, vec!["uk_u0_d1", "uk_u0_d2"]);

		let deleted_us = store
			.reset_course_progress_for_accent(TargetAccent::GeneralAmerican)
			.unwrap();
		assert_eq!(deleted_us, 2);
		assert!(store
			.list_course_progress_for_accent(TargetAccent::GeneralAmerican)
			.unwrap()
			.is_empty());
		assert_eq!(
			store
				.reset_course_progress_for_accent(TargetAccent::GeneralAmerican)
				.unwrap(),
			0
		);

		let remaining_uk: Vec<String> = store
			.list_course_progress_for_accent(TargetAccent::BritishRp)
			.unwrap()
			.into_iter()
			.map(|p| p.drill_id)
			.collect();
		assert_eq!(remaining_uk, vec!["uk_u0_d1", "uk_u0_d2"]);

		let remaining_all: Vec<String> = store
			.list_course_progress()
			.unwrap()
			.into_iter()
			.map(|p| p.drill_id)
			.collect();
		assert_eq!(remaining_all, vec!["uk_u0_d1", "uk_u0_d2"]);
	}
}
