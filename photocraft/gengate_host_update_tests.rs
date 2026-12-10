//! An offered host update replaces a pending native result and stays dismissed.
use super::*;
use craft::update::stack_dialogs::UpdateCheckDialog;
use craft::update::updater::Updater;

#[test]
fn gengate_offer_replaces_native_check_dialog_and_dismisses_once() {
    let mut app=crate::PhotocraftApp::new(photocraft_engine::Session::new(),crate::Services::default());
    let mut updater=Updater::new(&crate::UPDATE_APP,photocraft_engine::build_info::VERSION).with_checks_enabled(false);
    updater.offer(craft::update::Release {
        tag:"v99.0.0".into(),version:craft::update::parse_version("99.0.0"),
        name:"Synthetic host update".into(),html_url:"https://example.invalid/release".into(),..Default::default()
    });
    app.updates_rt.updater=Some(updater);
    let id=app.framework.dialogs.open_unless_open(UpdateCheckDialog::new(photocraft_engine::build_info::VERSION)).ok().unwrap();
    app.updates_rt.result_dialog=Some(id);
    let ctx=app.ctx().clone();
    let mut h=egui_kittest::Harness::builder().with_context(ctx).build_ui_state(
        |ui:&mut egui::Ui,app:&mut Box<crate::PhotocraftApp>|show(app,ui.ctx()),app);
    for _ in 0..100 {
        h.run_steps(1);
        if h.state().ui.gen_studio.photocraft_update_notified.is_some() {break;}
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(h.state().ui.gen_studio.photocraft_update_notified.as_deref(),Some("99.0.0"));
    assert!(h.state().updates_rt.result_dialog.is_none());
    assert!(h.state().framework.dialogs.get::<UpdateCheckDialog>().is_none());
    assert!(h.state().ui.updates_open);
    h.state_mut().ui.updates_open=false;
    h.run_steps(3);
    assert!(!h.state().ui.updates_open,"a dismissed compatibility notice must stay closed");
}
