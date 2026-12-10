//! Tests edit and inspect the real hosted Preferences document.
use super::*;

pub(crate) fn gengate_test_fields(app:&PhotocraftApp)->Option<serde_json::Map<String,Value>> {
    let dialog=app.framework.dialogs.get::<PrefsDialog>()?;
    let mut fields=dialog.json_fields()?.as_object()?.clone();
    if let Ok(settings)=serde_json::from_value::<photocraft_engine::genstudio::Settings>(fields["values"]["genStudio"].clone())
        && let Ok(value)=serde_json::to_value(settings) {fields["values"]["genStudio"]=value;}
    fields.insert("section".into(),json!(dialog.state.selected));
    fields.insert("__genstudioView".into(),fields["values"]["__genstudioView"].clone());
    Some(fields)
}
pub(crate) fn gengate_test_fields_for(app:&PhotocraftApp,id:&str)->Option<serde_json::Map<String,Value>> {
    let dialog=app.framework.dialogs.get::<PrefsDialog>()?;
    assert_eq!(dialog.id().value().to_string(),id);
    gengate_test_fields(app)
}
pub(crate) struct Draft<'a> {app:&'a mut PhotocraftApp,pub fields:serde_json::Map<String,Value>}
impl Drop for Draft<'_> {
    fn drop(&mut self) {
        let mut values=self.fields["values"].clone();
        values["__genstudioView"]=self.fields["__genstudioView"].clone();
        crate::genstudio_ui::strip_nulls(&mut values);
        let result=self.app.framework.dialogs.get_mut::<PrefsDialog>().and_then(|d|d.doc.as_mut())
            .ok_or("Preferences was closed".to_string()).and_then(|doc|doc.draft_mut().replace(&values).map_err(|e|e.to_string()));
        assert!(result.is_ok(),"Invalid hosted Preferences draft: {result:?}");
    }
}
pub(crate) fn gengate_test_draft<'a>(app:&'a mut PhotocraftApp,id:&str)->Option<Draft<'a>> {
    let fields=gengate_test_fields_for(app,id)?;
    Some(Draft {app,fields})
}
pub(crate) fn gengate_test_changed(app:&PhotocraftApp,_fields:&serde_json::Map<String,Value>)->bool {
    app.framework.dialogs.get::<PrefsDialog>().and_then(|d|d.doc.as_ref()).is_some_and(PreferencesDraft::differs)
}
pub(crate) fn gengate_test_cancel(app:&mut PhotocraftApp) {
    if let Some(id)=app.framework.dialogs.get::<PrefsDialog>().map(StackDialog::id) {
        let ctx=app.ctx().clone();
        let result=crate::dialogs::cancel(app,&ctx,id);
        assert!(result.is_ok(),"Cannot cancel Preferences: {result:?}");
    }
}
