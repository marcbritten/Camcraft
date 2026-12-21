# Evidence for #7968

Screenshots of the Simulate playback card for PR "the Simulate card names the tool that cuts and marks each tool change".

- `before/`: rendered on NeoTech/Camcraft `main` at be70ac568bbc3ed0dc0a9ae4444dd8b209911e7d.
- `after/`: rendered on the PR head 1a1ad21aef15c57146535a37010822d7f4140cf2.
- `render_tool_readout_evidence_7968.rs`: the opt-in harness test that rendered both. It is not part of the PR. Append it to `crates/ui/src/egui_app/tests/playback_card/readout.rs` and run it with `CAMCRAFT_7968_SHOTS_OUT=<folder> cargo test -p camcraft-ui --lib render_tool_readout_evidence_7968 -- --ignored`.

The job: the seeded Contour1 on EM-0600-4FL, Contour2 on EM-0300-2FL, then Contour1 again, with the playhead in Contour2.
