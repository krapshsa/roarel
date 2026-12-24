fn main() {
	if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
		println!("cargo:rerun-if-changed=../../assets/roarel.rc");
		println!("cargo:rerun-if-changed=../../assets/icon.ico");
		embed_resource::compile_for(
			"../../assets/roarel.rc",
			["roarel"],
			embed_resource::NONE,
		)
		.manifest_required()
		.expect("failed to embed Windows app icon");
	}
}
