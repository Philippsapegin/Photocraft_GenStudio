"""Migrate existing assertions onto the hosted dialog and key command APIs."""
import re
import shutil
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]


def prepare(ui):
    base=ui/'prefs/prefs_ui'
    (base/'dialogs').mkdir(exist_ok=True)
    shutil.copyfile(ROOT/'photocraft/gengate_prefs_test_support.rs',base/'dialogs/gengate_test_support.rs')
    path=base/'dialogs.rs';text=path.read_text('utf-8')
    if 'mod gengate_test_support;' not in text:
        text+='''
#[cfg(test)]
mod gengate_test_support;
#[cfg(test)]
pub(crate) use gengate_test_support::{gengate_test_fields,gengate_test_fields_for,gengate_test_draft,gengate_test_changed,gengate_test_cancel};
'''
    path.write_text(text,encoding='utf-8')
    path=ui/'prefs/prefs_ui.rs';text=path.read_text('utf-8')
    if 'gengate_test_changed' not in text:
        text+='''
#[cfg(test)]
pub(crate) use dialogs::{gengate_test_fields,gengate_test_fields_for,gengate_test_draft,gengate_test_changed,gengate_test_cancel};
'''
    path.write_text(text,encoding='utf-8')
    for path in [*ui.glob('genstudio*.rs'),*ui.glob('gengate*.rs')]:
        if path.name in ('genstudio_combo.rs','genstudio_files.rs','genstudio_widgets.rs'):continue
        text=path.read_text('utf-8')
        text=re.sub(r'\|ui,\s*app:\s*&mut PhotocraftApp\|', '|ui: &mut egui::Ui, app: &mut Box<PhotocraftApp>|', text)
        text=text.replace('app: &mut PhotocraftApp|','app: &mut Box<PhotocraftApp>|')
        text=re.sub(r'->\s*PhotocraftApp\s*\{', '-> Box<PhotocraftApp> {', text)
        text=text.replace("Harness<'static, PhotocraftApp>","Harness<'static, Box<PhotocraftApp>>")
        text=text.replace('Harness<PhotocraftApp>', 'Harness<Box<PhotocraftApp>>')
        text=re.sub(r'\bapp\s*:\s*PhotocraftApp\s*,', 'app: Box<PhotocraftApp>,', text)
        text=re.sub(r'(let mut app\s*=\s*)\*PhotocraftApp::new\(',r'\1PhotocraftApp::new(',text)
        text=text.replace('crate::theme::Tokens::for_kind(theme)', 'theme.tokens()')
        if path.name == 'genstudio_canvas.rs':
            text = text.replace('Role::Button,"GenGate drag fixture"', 'Role::TreeItem,"GenGate drag fixture"')
            text = text.replace('Role::Button, "GenGate drag fixture"', 'Role::TreeItem, "GenGate drag fixture"')
        if path.name == 'genstudio_ui.rs':
            text = text.replace('"Sample All Layers", "Create a new layer"', '"Sample all layers", "Create new layer"')
            text = text.replace(
                'assert!(app.remove_pending.is_empty());',
                'assert_eq!(app.remove_pending.len(), 1, "an unavailable engine keeps the brushed area available to retry");',
            )
        context='fixture.app.ctx().clone()' if path.name=='genstudio_lora_ui.rs' else 'app.ctx().clone()'
        text=re.sub(r'(?<!with_context\(app.ctx\(\).clone\(\)\))(?<!with_context\(fixture.app.ctx\(\).clone\(\)\))\.build_ui_state\(',f'.with_context({context}).build_ui_state(',text)
        if path.name == 'genstudio_canvas.rs':
            text = re.sub(
                r'PhotocraftApp::new\(session,\s*crate::Services::default\(\)\)',
                'PhotocraftApp::with_context(cc.egui_ctx.clone(), session, crate::Services::default())',
                text,
            )
        text=re.sub(r'(finish_(?:stroke|object_selection)\([^;]+?)egui::Modifiers::NONE', r'\1craft::keymap::Mods::NONE', text)
        text=text.replace('use crate::file_dialog::{self, FileDialogAnswer, FileDialogRequest};',
                          'use crate::genstudio_files::{self as file_dialog, Answer as FileDialogAnswer, Request as FileDialogRequest};')
        text=text.replace('file_dialog: Some(service)', 'files: Some(service)').replace('file_dialog: Some(dialog)', 'files: Some(dialog)')
        text=text.replace('app.poll_file_dialog(&ctx, None);','app.poll_file_dialog();')
        text=text.replace('crate::prefs_ui::open_preferences(&mut app, "genStudio")','crate::prefs_ui::open_gengate_preferences(&mut app)')
        text=re.sub(r'app\.ui\.dialog_mut\((id|dialog)\)',r'crate::prefs_ui::gengate_test_draft(&mut app,&\1)',text)
        text=re.sub(r'h\.state_mut\(\)\.ui\.dialog_mut\((id|dialog)\)',r'crate::prefs_ui::gengate_test_draft(h.state_mut(),&\1)',text)
        for owner,app in (('app','&app'),('h.state()','h.state()')):
            prefix=re.escape(owner)+r'\.ui\.dialogs\.iter\(\)\.find\(\|d\| d\.id == (id|dialog)\)\.unwrap\(\)\.fields'
            text=re.sub(prefix,lambda m:f'crate::prefs_ui::gengate_test_fields_for({app},&{m[1]}).unwrap()',text)
        text=text.replace('app.ui.dialogs.iter().find(|d| crate::prefs_ui::is_preferences(&d.fields)).unwrap().fields',
                          'crate::prefs_ui::gengate_test_fields(&app).unwrap()')
        text=text.replace('app.ui.dialogs.iter().any(|d| d.fields["section"] == "genStudio")',
                          'crate::prefs_ui::gengate_test_fields(&app).is_some_and(|f|f["section"]=="genStudio")')
        text=text.replace('h.state_mut().ui.dialogs.clear();','crate::prefs_ui::gengate_test_cancel(h.state_mut());')
        text=text.replace('let draft = crate::prefs_ui::gengate_test_draft(', 'let mut draft = crate::prefs_ui::gengate_test_draft(')
        text=text.replace('crate::prefs_ui::apply(&mut app, id)','crate::prefs_ui::apply_window(&mut app)')
        text=text.replace('crate::prefs_ui::apply(h.state_mut(), id)','crate::prefs_ui::apply_window(h.state_mut())')
        text=text.replace('crate::prefs_ui::preferences_changed(', 'crate::prefs_ui::gengate_test_changed(')
        text=text.replace('crate::dialogs::show(app, ui.ctx());','crate::dialogs::run(app, ui);')
        text=text.replace('crate::menus::menu_items(', 'crate::genstudio_widgets::menu_items(')
        text=text.replace('app.ui.panels.properties &&', 'crate::panel_docking::is_front(&app,"properties") &&')
        text=text.replace('crate::icons::exists("folder")','{crate::icons::register();craft::ui::primitives::has_icon(&craft::behavior::IconId::new("folder"))}')
        text=text.replace('for theme in crate::theme::AppTheme::all() {','for theme in crate::theme::AppTheme::all() {\n            let visual_theme=theme.clone();')
        text=text.replace('PhotocraftApp::setup_context(ui.ctx(), theme);','PhotocraftApp::setup_context(ui.ctx(), visual_theme.clone());')
        path.write_text(text,encoding='utf-8')
    path=ui/'genstudio_ai_ui.rs';text=path.read_text('utf-8')
    focused_test = text.index('    fn floating_prompt_keeps_repeated_delete_keys_and_empty_field_edits_off_the_canvas()')
    harness = text.index('        let mut h', focused_test)
    field = text.index('        let field', harness)
    text = text[:harness] + '        let mut h = crate::shortcut_dispatch::tests::app_harness(app);\n' + text[field:]
    focused_end = text.index('    #[test]', focused_test)
    focused = text[focused_test:focused_end]
    focused = re.sub(
        r'(?m)^        let document\s*=',
        '        let _ = crate::shortcut_dispatch::take_log(&h.ctx);\n        let document =',
        focused,
    )
    focused = re.sub(
        r'h\.key_press\(egui::Key::Backspace\);\s*h\.run_steps\(2\);',
        'crate::shortcut_dispatch::tests::tap(&mut h,egui::Key::Backspace,egui::Modifiers::NONE);',
        focused,
    )
    text = text[:focused_test] + focused + text[focused_end:]
    start=text.index('    #[test]\n    fn canvas_backspace_coalesces_autorepeat_but_keeps_separate_presses()')
    end=text.index('    #[test]',start+12)
    text=text[:start]+'''    #[test]
    fn canvas_backspace_ignores_autorepeat_but_keeps_separate_presses() {
        use craft::ui::runtime::commands::{CommandRef,Fired,FirePhase,FireSource};
        let mut app=app();
        app.run("layer.new.layer",json!({"name":"Backspace fixture"})).unwrap();
        selected(&mut app);
        let ctx=egui::Context::default();
        crate::shortcut_dispatch::set_dry_run(&ctx,true);
        for (phase,count) in [(FirePhase::Repeat,0),(FirePhase::Press,8)] {
            let command=CommandRef::new("edit.clear");
            let fired:Vec<_>=(0..8).map(|n|Fired::new(command.clone(),FireSource::Key,phase,f64::from(n))).collect();
            crate::shortcut_dispatch::run_fired(&mut app,&ctx,&fired);
            let log=crate::shortcut_dispatch::take_log(&ctx);
            assert_eq!(log.iter().filter(|(id,_)|id=="edit.clear").count(),count);
        }
    }
'''+text[end:]
    path.write_text(text,encoding='utf-8')
