//! A file opened again (what a later launch hands to the running program) is shown, not opened twice.

#[test]
fn the_same_file_opened_three_times_is_one_document() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/sbs/3d_gradient.sbs");
    let file = waraq_single_instance::normalize(&file).to_string_lossy().into_owned();
    let mut session = materialwaraq_engine::new_session();
    materialwaraq_engine::file_cmds::open_file(&mut session, &file).expect("the sample opens");
    let open = session.open_packages().len();
    for _ in 0..2 {
        materialwaraq_engine::file_cmds::open_file(&mut session, &file).expect("it opens again");
    }
    assert_eq!(session.open_packages().len(), open);
}
