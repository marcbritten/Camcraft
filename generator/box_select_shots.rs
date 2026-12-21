
/// #7559 evidence: a plain left drag over the plate in the Fusion mapping,
/// pictured while the button is still down (a box after, an orbit before).
#[test]
#[ignore = "evidence generator: opt-in with CAMCRAFT_7559_SHOTS_OUT"]
fn render_plain_drag_evidence_7559() {
    let _gpu = crate::headless_gpu::gpu_guard();
    let Some(out) = std::env::var_os("CAMCRAFT_7559_SHOTS_OUT").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&out);
    let tag = std::env::var("CAMCRAFT_7559_TAG").unwrap_or_default();
    let mut harness = plate_harness();
    harness.state_mut().state.mouse_mapping = Some("fusion".into());
    harness.run();
    let r = screen_box(harness.state(), [X0 + 15.0, 15.0], [X0 + 45.0, 45.0]);
    let (a, b) = (r.left_top(), r.right_bottom());
    move_to(&mut harness, a, Modifiers::NONE);
    press(&mut harness, a, true, Modifiers::NONE);
    move_to(&mut harness, a + (b - a) * 0.5, Modifiers::NONE);
    move_to(&mut harness, b, Modifiers::NONE);
    harness.render().expect("render").save(out.join(format!("{tag}-fusion-plain-drag.png"))).expect("save image");
    press(&mut harness, b, false, Modifiers::NONE);
    harness.run_steps(2);
    harness.render().expect("render").save(out.join(format!("{tag}-fusion-plain-drag-released.png"))).expect("save image");
}
