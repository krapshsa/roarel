use roarel_domain::models::TurnId;
use roarel_domain::turn_fsm::TurnState;
use gpui::{Image, ImageFormat};
use std::sync::{Arc, LazyLock};

const TEACHER_WAITING_PNG: &[u8] = include_bytes!("../../../assets/teacher_waiting.png");
const TEACHER_SPEAKING_PNG: &[u8] = include_bytes!("../../../assets/teacher_speaking.png");
const STUDENT_WAITING_PNG: &[u8] = include_bytes!("../../../assets/student_waiting.png");
const STUDENT_SPEAKING_PNG: &[u8] = include_bytes!("../../../assets/student_speaking.png");

static TEACHER_WAITING_IMG: LazyLock<Arc<Image>> =
	LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Png, TEACHER_WAITING_PNG.to_vec())));
static TEACHER_SPEAKING_IMG: LazyLock<Arc<Image>> = LazyLock::new(|| {
	Arc::new(Image::from_bytes(
		ImageFormat::Png,
		TEACHER_SPEAKING_PNG.to_vec(),
	))
});
static STUDENT_WAITING_IMG: LazyLock<Arc<Image>> =
	LazyLock::new(|| Arc::new(Image::from_bytes(ImageFormat::Png, STUDENT_WAITING_PNG.to_vec())));
static STUDENT_SPEAKING_IMG: LazyLock<Arc<Image>> = LazyLock::new(|| {
	Arc::new(Image::from_bytes(
		ImageFormat::Png,
		STUDENT_SPEAKING_PNG.to_vec(),
	))
});

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarRole {
	Teacher,
	Student,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarPose {
	Waiting,
	Speaking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioPlaybackOwner {
	None,
	TeacherReply(TurnId),
	TeacherDemo,
	StudentReplay(TurnId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakingTarget {
	None,
	TeacherStreaming,
	TeacherTurn(TurnId),
	StudentLive,
	StudentTurn(TurnId),
}

pub fn avatar_image(role: AvatarRole, pose: AvatarPose) -> Arc<Image> {
	let img = match (role, pose) {
		(AvatarRole::Teacher, AvatarPose::Waiting) => &TEACHER_WAITING_IMG,
		(AvatarRole::Teacher, AvatarPose::Speaking) => &TEACHER_SPEAKING_IMG,
		(AvatarRole::Student, AvatarPose::Waiting) => &STUDENT_WAITING_IMG,
		(AvatarRole::Student, AvatarPose::Speaking) => &STUDENT_SPEAKING_IMG,
	};
	Arc::clone(img)
}

pub fn resolve_speaking_target(
	turn_state: TurnState,
	has_streaming_assistant: bool,
	practice_dock_turn: Option<TurnId>,
	audio_owner: AudioPlaybackOwner,
	is_audio_playing: bool,
	latest_teacher_turn_id: Option<TurnId>,
) -> SpeakingTarget {
	if turn_state == TurnState::Listening {
		practice_dock_turn.map_or(SpeakingTarget::StudentLive, SpeakingTarget::StudentTurn)
	} else if turn_state == TurnState::AssistantSpeaking {
		if has_streaming_assistant {
			SpeakingTarget::TeacherStreaming
		} else if let Some(id) = latest_teacher_turn_id {
			SpeakingTarget::TeacherTurn(id)
		} else {
			SpeakingTarget::None
		}
	} else if is_audio_playing {
		match audio_owner {
			AudioPlaybackOwner::TeacherReply(id) => SpeakingTarget::TeacherTurn(id),
			AudioPlaybackOwner::TeacherDemo => {
				latest_teacher_turn_id.map_or(SpeakingTarget::None, SpeakingTarget::TeacherTurn)
			}
			AudioPlaybackOwner::StudentReplay(id) => SpeakingTarget::StudentTurn(id),
			AudioPlaybackOwner::None => SpeakingTarget::None,
		}
	} else {
		SpeakingTarget::None
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvatarAnimator {
	active: bool,
	elapsed_ms: u32,
	pose: AvatarPose,
}

impl Default for AvatarAnimator {
	fn default() -> Self {
		Self::new()
	}
}

impl AvatarAnimator {
	pub const SPEAKING_FRAME_MS: u32 = 180;

	pub fn new() -> Self {
		Self {
			active: false,
			elapsed_ms: 0,
			pose: AvatarPose::Waiting,
		}
	}

	pub fn tick(&mut self, dt_ms: u32, is_speaking: bool) -> bool {
		if !is_speaking {
			if self.active || self.pose != AvatarPose::Waiting {
				self.active = false;
				self.elapsed_ms = 0;
				self.pose = AvatarPose::Waiting;
				return true;
			}
			return false;
		}

		if !self.active {
			self.active = true;
			self.elapsed_ms = 0;
			self.pose = AvatarPose::Speaking;
			return true;
		}

		self.elapsed_ms = self.elapsed_ms.saturating_add(dt_ms);
		let mut toggled = false;
		while self.elapsed_ms >= Self::SPEAKING_FRAME_MS {
			self.elapsed_ms -= Self::SPEAKING_FRAME_MS;
			self.pose = match self.pose {
				AvatarPose::Waiting => AvatarPose::Speaking,
				AvatarPose::Speaking => AvatarPose::Waiting,
			};
			toggled = true;
		}
		toggled
	}

	pub fn pose_for(&self, is_target: bool) -> AvatarPose {
		if is_target {
			self.pose
		} else {
			AvatarPose::Waiting
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

	fn sample_turn_id() -> TurnId {
		TurnId::new_v7()
	}

	#[test]
	fn embedded_avatar_pngs_are_valid_and_compact() {
		let assets = [
			("teacher_waiting", TEACHER_WAITING_PNG),
			("teacher_speaking", TEACHER_SPEAKING_PNG),
			("student_waiting", STUDENT_WAITING_PNG),
			("student_speaking", STUDENT_SPEAKING_PNG),
		];

		for (name, bytes) in assets {
			assert!(!bytes.is_empty(), "{name} should be non-empty");
			assert!(
				bytes.starts_with(PNG_SIGNATURE),
				"{name} should start with valid PNG signature"
			);
			assert!(
				bytes.len() < 100_000,
				"{name} should be compact (< 100_000 bytes), got {}",
				bytes.len()
			);
		}

		for role in [AvatarRole::Teacher, AvatarRole::Student] {
			for pose in [AvatarPose::Waiting, AvatarPose::Speaking] {
				let image = avatar_image(role, pose);
				assert!(!image.bytes().is_empty());
			}
		}
	}

	#[test]
	fn resolve_speaking_target_covers_all_states() {
		let teacher_id = sample_turn_id();
		let older_teacher_id = sample_turn_id();
		let student_id = sample_turn_id();
		let dock_turn_id = sample_turn_id();

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::None,
				false,
				Some(teacher_id),
			),
			SpeakingTarget::None
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Listening,
				false,
				None,
				AudioPlaybackOwner::None,
				false,
				Some(teacher_id),
			),
			SpeakingTarget::StudentLive
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Listening,
				false,
				Some(dock_turn_id),
				AudioPlaybackOwner::None,
				false,
				Some(teacher_id),
			),
			SpeakingTarget::StudentTurn(dock_turn_id)
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::AssistantSpeaking,
				true,
				None,
				AudioPlaybackOwner::TeacherReply(teacher_id),
				true,
				Some(older_teacher_id),
			),
			SpeakingTarget::TeacherStreaming
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::AssistantSpeaking,
				false,
				None,
				AudioPlaybackOwner::TeacherReply(teacher_id),
				true,
				Some(teacher_id),
			),
			SpeakingTarget::TeacherTurn(teacher_id)
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::AssistantSpeaking,
				false,
				None,
				AudioPlaybackOwner::None,
				true,
				None,
			),
			SpeakingTarget::None
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::TeacherReply(teacher_id),
				true,
				Some(older_teacher_id),
			),
			SpeakingTarget::TeacherTurn(teacher_id)
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::TeacherDemo,
				true,
				Some(teacher_id),
			),
			SpeakingTarget::TeacherTurn(teacher_id)
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::TeacherDemo,
				true,
				None,
			),
			SpeakingTarget::None
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::StudentReplay(student_id),
				true,
				Some(teacher_id),
			),
			SpeakingTarget::StudentTurn(student_id)
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::None,
				true,
				Some(teacher_id),
			),
			SpeakingTarget::None
		);

		assert_eq!(
			resolve_speaking_target(
				TurnState::Idle,
				false,
				None,
				AudioPlaybackOwner::StudentReplay(student_id),
				false,
				Some(teacher_id),
			),
			SpeakingTarget::None
		);
	}

	#[test]
	fn avatar_animator_alternates_frames_and_snaps_to_waiting() {
		let mut anim = AvatarAnimator::new();

		assert!(!anim.tick(33, false));
		assert_eq!(anim.pose_for(true), AvatarPose::Waiting);
		assert_eq!(anim.pose_for(false), AvatarPose::Waiting);

		assert!(anim.tick(33, true));
		assert_eq!(anim.pose_for(true), AvatarPose::Speaking);
		assert_eq!(anim.pose_for(false), AvatarPose::Waiting);

		assert!(!anim.tick(100, true));
		assert_eq!(anim.pose_for(true), AvatarPose::Speaking);
		assert!(!anim.tick(79, true));
		assert_eq!(anim.pose_for(true), AvatarPose::Speaking);

		assert!(anim.tick(1, true));
		assert_eq!(anim.pose_for(true), AvatarPose::Waiting);

		assert!(anim.tick(AvatarAnimator::SPEAKING_FRAME_MS, true));
		assert_eq!(anim.pose_for(true), AvatarPose::Speaking);

		assert!(anim.tick(33, false));
		assert_eq!(anim.pose_for(true), AvatarPose::Waiting);
		assert!(!anim.tick(33, false));
		assert_eq!(anim.pose_for(true), AvatarPose::Waiting);
	}
}
