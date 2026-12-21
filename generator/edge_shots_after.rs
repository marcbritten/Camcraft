
/// #7559 evidence: a click on one rim edge, then Shift+click on another.
#[test]
#[ignore = "evidence generator: opt-in with CAMCRAFT_7559_SHOTS_OUT"]
fn render_selection_gestures_evidence_7559() {
    let _gpu = crate::headless_gpu::gpu_guard();
    let Some(out) = std::env::var_os("CAMCRAFT_7559_SHOTS_OUT").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&out);
    let tag = std::env::var("CAMCRAFT_7559_TAG").unwrap_or_default();
    let (mut h, _name) = harness_for(None);
    let ab = side(h.state(), 0);
    click(&mut h, ab, Modifiers::NONE);
    h.render().expect("render").save(out.join(format!("{tag}-edge-1-click.png"))).expect("save image");
    let ed = side(h.state(), 3);
    click(&mut h, ed, Modifiers::SHIFT);
    h.render().expect("render").save(out.join(format!("{tag}-edge-2-shift-click.png"))).expect("save image");
    click(&mut h, ab, Modifiers::NONE);
    double_click(&mut h, ed);
    h.render().expect("render").save(out.join(format!("{tag}-edge-3-double-click.png"))).expect("save image");
}
