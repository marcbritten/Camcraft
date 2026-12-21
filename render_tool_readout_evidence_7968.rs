// #7968 evidence generator. It is not part of the PR. To render, append this
// test to crates/ui/src/egui_app/tests/playback_card/readout.rs and run:
//   CAMCRAFT_7968_SHOTS_OUT=<folder> cargo test -p camcraft-ui --lib \
//     render_tool_readout_evidence_7968 -- --ignored
// The same file renders "before" on upstream/main and "after" on the PR head.

/// A two-tool job: the seeded Contour1 on EM-0600-4FL, Contour2 on EM-0300-2FL,
/// then Contour1 again, one second of cut each.
#[test]
#[ignore = "evidence generator: opt-in with CAMCRAFT_7968_SHOTS_OUT"]
fn render_tool_readout_evidence_7968() {
    let _gpu = crate::headless_gpu::gpu_guard();
    let Some(out) = std::env::var_os("CAMCRAFT_7968_SHOTS_OUT").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(&out);
    let mut sh = ShellUi::seeded();
    {
        let st = &mut sh.state;
        rack(st, &["EM-0300-2FL"]);
        let contour = camcraft_app::operation::ALL_LABELS.iter().position(|s| *s == "2D Contour").expect("a 2D Contour kind");
        st.pending.push_back(CommandKind::CreateOperation {
            name: "Contour2".into(),
            tool: "EM-0300-2FL".into(),
            src: camcraft_app::operation::SrcRef::Stock,
            params: crate::operations::quick_params(contour),
        });
        st.drain_actions();
    }
    let seg = |op: usize| camcraft_app::sim::Seg {
        from: Point3::new(0.0, 0.0, 5.0),
        to: Point3::new(0.0, 0.0, -5.0),
        arc: None,
        secs: 1.0,
        dwell: 0.0,
        feed: Some(300.0),
        op,
        abc: ([0.0; 3], [0.0; 3]),
        pl: 1.0,
        rl: 0.0,
        rot: None,
        work: None,
    };
    let mut sc = Script { ops: vec!["Contour1".into(), "Contour2".into(), "Contour1".into()], ..Default::default() };
    sc.segs = vec![seg(0), seg(1), seg(2)];
    sc.cum = vec![1.0, 2.0, 3.0];
    sc.total = 3.0;
    sh.state.sim = Some(Sim { t: 1.5, playing: false, speed: 4.0 });
    sh.state.sim_script_cache = Some((sh.state.doc_version, std::sync::Arc::new(sc)));
    let mut h = Harness::builder().with_size(Vec2::new(1000.0, 200.0)).build_ui_state(
        move |ui, sh: &mut ShellUi| {
            crate::egui_app::theme::apply(ui.ctx());
            let card = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), Vec2::new(980.0, 90.0));
            let sc = crate::egui_app::shell::cached_script(&mut sh.state);
            let _ = playback_card::draw(ui, &mut sh.state, card, &sc);
        },
        sh,
    );
    h.run_steps(4);
    h.render().expect("render").save(out.join("card-in-contour2.png")).expect("save image");
    h.get_by_role_and_label(Role::Button, "Contour2").hover();
    h.run_steps(4);
    h.render().expect("render").save(out.join("tip-contour2.png")).expect("save image");
    if let Some(mark) = h.query_by_label("Tool change to T2 EM-0300-2FL") {
        mark.hover();
        h.run_steps(4);
        h.render().expect("render").save(out.join("tip-tool-change.png")).expect("save image");
    }
}
