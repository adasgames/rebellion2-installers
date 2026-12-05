fn main() {
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "pick_bug_report_save",
            "submit_bug_report",
            "sign_in_for_bug_reports",
            "open_bug_report",
        ]),
    ))
    .expect("prepare launcher capabilities");
}
