"""Keep the 0.24 engine split: core owns state, paint captures Remove strokes."""
from pathlib import Path
import re


def before(source):
    core = source / 'crates/engine-core/src'
    if not core.is_dir():
        return
    commands = core / 'genstudio_commands.rs'
    if not commands.exists():
        commands.write_text('''use crate::commands::CommandSpec;
pub fn specs() -> Vec<CommandSpec> {
    let mut v = Vec::new();
    // Integration anchor; native plug-in commands keep their own table.
    // v.extend(crate::plugin_cmds::specs());
    v
}
''', encoding='utf-8')
    path = core / 'lib.rs'
    text = path.read_text('utf-8')
    if 'mod genstudio_commands;' not in text:
        path.write_text(text + '\nmod genstudio_commands;\n', encoding='utf-8')
    path = core / 'install.rs'
    text = path.read_text('utf-8')
    row = '    ("gengate", crate::genstudio_commands::specs),'
    if row not in text:
        text = text.replace('const TABLES: &[Table] = &[', 'const TABLES: &[Table] = &[\n' + row)
        path.write_text(text, encoding='utf-8')


def after(source):
    core = source / 'crates/engine-core/src'
    if not core.is_dir():
        return
    from prepare_cloud_connectors import prepare as prepare_cloud
    prepare_cloud(source)
    paint = source / 'crates/engine-paint/src'
    # The transport is shared by core's selection fill and paint's brush fill.
    path = core / 'lib.rs'
    text = re.sub(r'(?m)^(?:pub )*mod genstudio_edit;', 'pub mod genstudio_edit;', path.read_text('utf-8'))
    path.write_text(text, encoding='utf-8')
    path = core / 'genstudio_edit.rs'
    path.write_text(path.read_text('utf-8').replace('pub(crate)', 'pub'), encoding='utf-8')
    # Tests in each crate install that crate's tables before creating documents.
    for path in core.glob('genstudio*.rs'):
        text = path.read_text('utf-8').replace('Session::new()', 'crate::session()').replace('photocraft_cms::', 'craft_cms::')
        text = text.replace('s.documents().iter().find(|st| id.as_u64() == Some(st.doc.id.0))', 's.documents().iter().find(|st| id.as_u64() == Some(st.doc.id.0)).map(std::ops::Deref::deref)')
        text = text.replace('source.layers = vec![layer.clone()];', 'source.layers = vec![layer.clone()].into();')
        text = text.replace('source.layers = vec![layer];', 'source.layers = vec![layer].into();')
        text = text.replace('s.active_mut().unwrap().doc=Arc::new(native);', '*s.active_mut().unwrap().doc_mut()=Arc::new(native);')
        text = re.sub(r'(transform\.convert_f32\([^;]+\));', r'\1.map_err(error)?;', text)
        path.write_text(text, encoding='utf-8')
    path = core / 'gengate_segmentation.rs'
    text=path.read_text('utf-8').replace('photocraft_cms::', 'craft_cms::').replace('Session::new()', 'crate::session()')
    path.write_text(re.sub(r'(transform\.convert_f32\([^;]+\));', r'\1.map_err(error)?;', text), encoding='utf-8')
    path = core / 'gengate_updates.rs'
    path.write_text(path.read_text('utf-8').replace('Session::new()', 'crate::session()'), encoding='utf-8')
    for path in core.glob('genstudio*.rs'):
        text=path.read_text('utf-8')
        if ('load_prefs_json(' in text or 'prefs_to_json(' in text) and 'use crate::prefs::SavedPrefsExt;' not in text:
            at=text.index('\nuse ')
            path.write_text(text[:at]+'\n#[cfg(test)]\nuse crate::prefs::SavedPrefsExt;'+text[at:],encoding='utf-8')
    queue = core / 'genstudio_queue.rs'
    text = queue.read_text('utf-8')
    tests_at = text.index('#[cfg(test)]\nmod tests {')
    tests = text[tests_at:]
    text = text[:tests_at]
    text = text.replace('Remove(crate::retouch_cmds::AiRequest)', 'Remove(Box<dyn RemoveRequest>)')
    text = text.replace('Selection(crate::genstudio_ai::Request)', 'Selection(Box<crate::genstudio_ai::Request>)')
    text = text.replace('Request::Selection(crate::genstudio_ai::capture(s,params)?)', 'Request::Selection(Box::new(crate::genstudio_ai::capture(s,params)?))')
    text = text.replace('crate::genstudio_ai::run(s,r)', 'crate::genstudio_ai::run(s,*r)')
    text = text.replace('crate::genstudio_ai::run_with(s,r,', 'crate::genstudio_ai::run_with(s,*r,')
    text = text.replace('Self::Remove(r)=>r.doc,', 'Self::Remove(r)=>r.doc(),')
    text = text.replace('Self::Remove(r)=>&r.mask,', 'Self::Remove(r)=>r.mask(),')
    text = text.replace('Request::Remove(crate::retouch_cmds::capture_ai(s,&crate::channel_cmds::inject_target(s,command,params.clone()))?)',
                        'Request::Remove(capture_remove(s,&crate::channel_cmds::inject_target(s,command,params.clone()))?)')
    text = text.replace('Request::Remove(r)=>crate::retouch_cmds::run_ai_with(s,r,move |settings,image,mask,ctx|exchange(settings,image,mask,ctx))',
                        'Request::Remove(r)=>r.run(s,Some(exchange))')
    text = text.replace('Request::Remove(r)=>crate::retouch_cmds::run_ai(s,r)', 'Request::Remove(r)=>r.run(s,None)')
    text = text.replace('#[cfg(test)]\n    exchange: Option<TestExchange>', '#[cfg(any(test, feature="failpoints"))]\n    pub exchange: Option<TestExchange>')
    text = text.replace('#[cfg(test)]\ntype TestExchange', 'pub type TestExchange')
    text = text.replace('    #[cfg(test)]\n    if let Some(exchange)', '    #[cfg(any(test, feature="failpoints"))]\n    if let Some(exchange)')
    text += '''
/// A captured brush footprint; the paint crate owns its plan and execution.
pub trait RemoveRequest: Send {
    fn doc(&self) -> DocId;
    fn mask(&self) -> &Arc<FillMask>;
    fn target(&self) -> Option<LayerId>;
    fn set_anchor(&mut self, anchor: Option<LayerId>);
    fn run(self: Box<Self>, s: &mut Session, exchange: Option<TestExchange>) -> Result<Value>;
}
type CaptureRemove = fn(&Session, &Value) -> Result<Box<dyn RemoveRequest>>;
static CAPTURE_REMOVE: std::sync::OnceLock<CaptureRemove> = std::sync::OnceLock::new();
pub fn register_remove(capture: CaptureRemove) { let _ = CAPTURE_REMOVE.set(capture); }
fn capture_remove(s: &Session, p: &Value) -> Result<Box<dyn RemoveRequest>> {
    CAPTURE_REMOVE.get().ok_or_else(|| failure("The Remove tool is not installed"))?(s,p)
}
'''
    queue.write_text(text, encoding='utf-8')
    # Move the existing cross-tool queue tests with the paint implementation;
    # retain every assertion, including frozen masks, channels and cancellation.
    tests = tests.replace('use super::*;', '''use crate::{Session, Result, EngineError};
    use photocraft_engine_core::genstudio_queue::*;
    use photocraft_doc::LayerId;
    use serde_json::json;
    use std::sync::Arc;
    const LIMIT: usize = 32;
    fn failure(message: impl Into<String>) -> EngineError { EngineError::Other(message.into()) }''')
    tests = tests.replace('crate::genstudio_ai::', 'photocraft_engine_core::genstudio_ai::')
    (paint / 'genstudio_queue_tests.rs').write_text(tests, encoding='utf-8')
    path = paint / 'lib.rs'
    text = path.read_text('utf-8')
    text=text.replace('use photocraft_engine_core::{genstudio, genstudio_ai, genstudio_edit, genstudio_queue};',
                      'use photocraft_engine_core::{genstudio, genstudio_edit, genstudio_queue};')
    imports = 'use photocraft_engine_core::{genstudio, genstudio_edit, genstudio_queue};'
    if imports not in text:
        text += '\n' + imports + '\n#[cfg(test)]\nmod genstudio_queue_tests;\n'
    path.write_text(text, encoding='utf-8')
    path = paint / 'install.rs'
    text = path.read_text('utf-8')
    line = '    crate::genstudio_queue::register_remove(crate::retouch_cmds::capture_queued_ai);'
    if line not in text:
        text = text.replace('pub fn register(install: &mut Install) {', 'pub fn register(install: &mut Install) {\n' + line)
    path.write_text(text, encoding='utf-8')
    path = paint / 'cmd/retouch_cmds.rs'
    text = path.read_text('utf-8')
    text=text.replace('pub(crate) use remove::qwen::{AiRequest, capture_ai, run_ai};','pub(crate) use remove::qwen::capture_ai;')
    text=re.sub(r'#\[cfg\(test\)\]\s*pub\(crate\) use remove::qwen::run_ai_with;\s*','',text)
    text += '''
pub(crate) fn capture_queued_ai(s: &Session, p: &Value) -> Result<Box<dyn crate::genstudio_queue::RemoveRequest>> {
    Ok(Box::new(capture_ai(s,p)?))
}
'''
    # Repeated prepare must converge.
    start = text.find('\npub(crate) fn capture_queued_ai')
    text = text[:start] + text[text.rfind('\npub(crate) fn capture_queued_ai'):]
    path.write_text(text, encoding='utf-8')
    path = paint / 'cmd/retouch_cmds/remove/qwen.rs'
    text = path.read_text('utf-8')
    text += '''
impl crate::genstudio_queue::RemoveRequest for AiRequest {
    fn doc(&self) -> photocraft_doc::DocId { self.doc }
    fn mask(&self) -> &std::sync::Arc<crate::genstudio_queue::FillMask> { &self.mask }
    fn target(&self) -> Option<LayerId> { self.target() }
    fn set_anchor(&mut self, anchor: Option<LayerId>) { self.set_anchor(anchor); }
    fn run(self: Box<Self>, s: &mut Session, exchange: Option<crate::genstudio_queue::TestExchange>) -> Result<Value> {
        #[cfg(test)]
        if let Some(exchange) = exchange { return run_ai_with(s,*self,move |settings,image,mask,ctx| exchange(settings,image,mask,ctx)); }
        #[cfg(not(test))]
        let _ = exchange;
        run_ai(s,*self)
    }
}
'''
    text=re.sub(r'(t\.convert_f32\([^;]+\));', r'\1.map_err(other)?;', text)
    path.write_text(text.replace('Session::new()', 'crate::session()').replace('photocraft_cms::', 'craft_cms::'), encoding='utf-8')
    # Paint now consumes codecs directly rather than through the old monolith.
    manifest = paint.parent / 'Cargo.toml'
    text = manifest.read_text('utf-8')
    # In 0.25 the upstream entry is only a dev-dependency. Remove Brush
    # encodes both the source and mask in release builds too.
    import tomllib
    if 'photocraft-codecs' not in tomllib.loads(text)['dependencies']:
        text = text.replace('[dependencies]', '[dependencies]\nphotocraft-codecs = { workspace = true }')
    manifest.write_text(text, encoding='utf-8')
    from prepare_photocraft_024_ui import prepare as prepare_ui
    prepare_ui(source)
