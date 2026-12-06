pub(super) fn debug_ui_stage(stage: &str) {
    if std::env::var("OPENSTORY_DEBUG_NETWORK").as_deref() == Ok("1") {
        let message = format!("OpenStory UI: {stage}");
        eprintln!("{message}");
    }
}
