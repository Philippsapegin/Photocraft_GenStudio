"""Adapters for PhotoCraft 0.24's hosted preferences and file services."""
from pathlib import Path
import shutil
import re

ROOT = Path(__file__).resolve().parents[1]


def edit(path, old, new):
    text = path.read_text('utf-8')
    compact = re.sub(r'\s+', '', text)
    addition = re.sub(r'\s+', '', new.replace(old, '', 1)) if old in new else ''
    if re.sub(r'\s+', '', new) in compact or addition and addition in compact:
        return
    if text.count(old) != 1:
        raise ValueError(f'PhotoCraft 0.24 UI hook changed: {path.name}: {old[:90]}')
    path.write_text(text.replace(old, new), encoding='utf-8')


def prepare(source):
    ui = source / 'crates/ui-egui/src'
    menu_dispatch(ui)
    selection_task_bar(ui)
    editing_tools(ui)
    edit(source/'crates/ui-egui/Cargo.toml','[dev-dependencies]','[dev-dependencies]\nimage = { workspace = true }')
    for path in (ui/'lib.rs',ui/'canvas.rs',ui/'prefs/prefs_ui.rs'):
        rows=[]; seen=set()
        for line in path.read_text('utf-8').splitlines(keepends=True):
            key=re.sub(r'\s+','',line)
            own=(key.startswith(('pubmodgenstudio_','pubusecrate::genstudio_geometry::','pub(crate)usedialogs::{gengate_draft')))
            if own and key in seen: continue
            if own: seen.add(key)
            rows.append(line)
        path.write_text(''.join(rows),encoding='utf-8')
    for name in ('genstudio_geometry', 'genstudio_files', 'genstudio_widgets', 'genstudio_capture', 'genstudio_combo'):
        shutil.copyfile(ROOT / 'photocraft' / (name + '.rs'), ui / (name + '.rs'))
        edit(ui / 'lib.rs', 'pub mod genstudio_ui;', 'pub mod genstudio_ui;\npub mod ' + name + ';')
    tests=ui/'genstudio_combo/tests.rs';tests.parent.mkdir(exist_ok=True)
    shutil.copyfile(ROOT/'photocraft/genstudio_combo_tests.rs',tests)
    shutil.copytree(ROOT/'photocraft/licenses/craft-ui-combo',source/'licenses/gengate-combo',dirs_exist_ok=True)
    attribution=source/'ATTRIBUTION.md'
    text=attribution.read_text('utf-8')
    if 'GenGate growing dropdown' not in text:
        attribution.write_text(text+'\n\n## GenGate growing dropdown\n\n`crates/ui-egui/src/genstudio_combo.rs` and its tests retain the craft-ui component from storytold/craft-libs at `6e03f65bf45181db77ba6229716e6624db9eb25b`. Copyright the craft-libs contributors, MIT OR Apache-2.0. Original licenses and source metadata: `licenses/gengate-combo`.\n',encoding='utf-8')
    edit(ui / 'canvas.rs', 'use crate::PhotocraftApp;', 'pub use crate::genstudio_geometry::ViewXform;\nuse crate::PhotocraftApp;')
    for path in list(ui.glob('genstudio*.rs')) + list(ui.glob('gengate*.rs')):
        text = path.read_text('utf-8')
        text = text.replace('crate::widgets::', 'crate::genstudio_widgets::')
        if path.name != 'genstudio_combo.rs':
            text = text.replace('craft_ui::ComboBox::', 'crate::genstudio_combo::ComboBox::').replace('egui::ComboBox::', 'crate::genstudio_combo::ComboBox::')
        text = text.replace('crate::file_dialog::FileDialogRequest', 'crate::genstudio_files::Request')
        text = text.replace('crate::file_dialog::FileDialogAnswer', 'crate::genstudio_files::Answer')
        if path.name != 'genstudio_files.rs':
            text = text.replace('.ask_file(', '.ask_gengate_file(')
        text = text.replace('craft_ui::capture::', 'crate::genstudio_capture::')
        text = text.replace('crate::control::save_screenshot(app, &image, None)', 'crate::genstudio_capture::encode(&image)')
        text = text.replace('let files=ctx.input(|i|i.raw.dropped_files.clone());', 'let files=crate::genstudio_files::os_files(ctx.input(|i|i.raw.dropped_files.clone()));')
        text = text.replace('let at=app.services.cursor_pos.as_mut().and_then(|f|f(ctx));', 'let at=ctx.pointer_latest_pos();')
        text = text.replace('app.open_dropped(ctx,files,None)', 'app.open_dropped(ctx,files,crate::file_open::DropTo::Window)')
        text = text.replace('crate::titlebar::resize_zones(ui)', 'crate::genstudio_widgets::resize_zones(ui)')
        text = text.replace('crate::menus::modal_allows(', 'crate::genstudio_widgets::modal_allows(')
        text = text.replace('crate::icons::paint(', 'crate::genstudio_widgets::paint_icon(')
        text = text.replace('app.drag.is_some()', 'crate::canvas::tools::gengate_gesture_active(app)')
        text = text.replace('app.ui.panels.properties=true;', 'let _=crate::panel_docking::show_panel(app,"properties",Some(true));')
        text = text.replace('Tokens::cursor_outline()', '[egui::Color32::BLACK,egui::Color32::WHITE]')
        text = text.replace('crate::theme::ThemeKind::Studio', 'crate::theme::AppTheme::studio()')
        text = text.replace('crate::theme::ThemeKind::ALL', 'crate::theme::AppTheme::all()')
        text = text.replace('false, None);', 'crate::notices::Tone::Neutral, None);') if path.name == 'genstudio_ui.rs' else text
        text = text.replace('app.ui.panels.properties = true;\n            app.ui.dock.collapsed.retain(|group| *group != crate::dock::Group::Properties);',
                            'let _=crate::panel_docking::show_panel(app,"properties",Some(true));')
        path.write_text(text, encoding='utf-8')
    edit(ui/'genstudio_ui.rs', 'pub struct State {', 'pub struct State {\n    #[serde(skip)]\n    pub photocraft_update_notified: Option<String>,')
    # Native OS drops now reach one host service for docked and floating windows.
    path = ui / 'genstudio_canvas.rs'
    text = path.read_text('utf-8').replace('egui::DroppedFileHandle', 'craft::ui::runtime::drag::OsFile')
    text = text.replace('file.path().file_name().map_or("Reference".into(), |n| n.to_string_lossy().into_owned())',
                        'file.name.clone()')
    text = text.replace('read(file.path())', 'read(file.path.as_deref().ok_or("The dropped file has no local path")?)')
    path.write_text(text, encoding='utf-8')
    edit(ui / 'file_open.rs', '        // Files dragged in from another app',
         '        if crate::genstudio_canvas::dropped(self, ctx, &files, ctx.pointer_latest_pos()) { return; }\n        // Files dragged in from another app')
    # Native tool options retain their current controls and gain our two flags.
    heal = ui / 'tools/retouch_ui/bar/heal.rs'
    remove_start = heal.read_text("utf-8").replace(
        '    check(ui, "Ai Fill", bind_tracked!(app.ui.tool_options => remove_ai_fill), true, None);\n', ""
    )
    heal.write_text(remove_start, encoding="utf-8")
    remove_end = '    check(ui, tl!("Create new layer"), new_layer, composite, Some(tl!("Create new layer with results")));'
    if 'fn generative_mode(' in remove_start:
        edit(heal, '    let mut picked = app.ui.tool_options.remove_generative;', '''    let mut picked = app.ui.tool_options.remove_generative;
    if app.ui.tool_options.remove_ai_fill && picked.mode == GenerativeMode::Off { picked.mode = GenerativeMode::On; }
    let initial = picked;''')
        edit(heal, 'Radio::new(GenerativeMode::On).label(tl!("Generative AI on").to_owned()).enabled(false).tooltip(why).show(ui);',
             'Radio::new(GenerativeMode::On).label(tl!("Generative AI on").to_owned()).tooltip(tl!("Use the GenGate engine assigned to AI Remove Brush.").to_owned()).show(ui);')
        edit(heal, '    if picked != app.ui.tool_options.remove_generative {', '''    if picked.mode != initial.mode {
        app.ui.tool_options.remove_ai_fill = picked.mode == GenerativeMode::On;
    }
    if picked != app.ui.tool_options.remove_generative {''')
        edit(heal, '    let off = picked.mode == GenerativeMode::Off;', '    let off = true; // GenGate uses the configured tool engine instead of the native Cloud/Device selector.')
        routing = ui / 'tools/retouch_ui.rs'
        remove_on = 'o.remove_ai_fill || o.remove_generative.mode == crate::state::GenerativeMode::On'
        edit(routing, 'if tool == Tool::Remove && o.remove_ai_fill {', f'if tool == Tool::Remove && ({remove_on}) {{')
        edit(routing, '"useAiFill": o.remove_ai_fill}', f'"useAiFill": ({remove_on})}}')
        remove_mode_tests(ui)
    else:
        edit(heal, remove_end, remove_end + '\n    check(ui, "Ai Fill", bind_tracked!(app.ui.tool_options => remove_ai_fill), true, None);')
    select = ui / 'tools/retouch_ui/bar/select.rs'
    edit(select, 'pub(super) fn object_selection(ui: &mut egui::Ui, app: &mut PhotocraftApp) -> Option<RangeAlert> {',
         '''pub(super) fn object_selection(ui: &mut egui::Ui, app: &mut PhotocraftApp) -> Option<RangeAlert> {
    let enabled = app.session.prefs().gen_studio.segmentation.enabled;
    check(ui, "Ai Select", bind_tracked!(app.ui.tool_options => object_ai_select), enabled, None);''')
    path = ui / 'tools/retouch_ui.rs'
    text = path.read_text('utf-8')
    # AI selection needs a rectangle. Preserve native Object Finder clicks
    # when the user switches AI selection off.
    click = '    if (w < OBJECT_SELECTION_MIN_RECT_SIDE || h < OBJECT_SELECTION_MIN_RECT_SIDE) && app.ui.tool_options.object_finder {'
    if click in text and 'if ai_select && (w < OBJECT_SELECTION_MIN_RECT_SIDE' not in text:
        text = text.replace(click, '''    if ai_select && (w < OBJECT_SELECTION_MIN_RECT_SIDE || h < OBJECT_SELECTION_MIN_RECT_SIDE) {
        return;
    }
''' + click, 1)
    text = text.replace('"hardEdge": hard_edge, "recordEmptyArea": true}', '"hardEdge": hard_edge, "recordEmptyArea": true, "aiSelect": ai_select}')
    path.write_text(text, encoding='utf-8')
    reset = ui / 'tools/tool_reset.rs'
    text=reset.read_text('utf-8').replace('            o.object_ai_select = d.object_ai_select;\n','')
    reset.write_text(text,encoding='utf-8')
    edit(reset, 'Tool::ObjectSelection => {\n            reset!(', 'Tool::ObjectSelection => {\n            reset!(\n                object_ai_select,')
    tools = ui/'canvas/tools/mod.rs'
    text=tools.read_text('utf-8')
    if 'fn gengate_gesture_active(' not in text:
        tools.write_text(text+'\npub(crate) fn gengate_gesture_active(app: &PhotocraftApp) -> bool { app.canvas_tools.gesture_on.is_some() }\n',encoding='utf-8')
    shortcuts = ui / 'input/shortcuts.rs'
    text = shortcuts.read_text('utf-8')
    text = re.sub(
        r'(    if crate::genstudio_ai_ui::prompt_delete_frame\(app, ctx\)\s*\{\s*return;\s*\}\n)'
        r'(    let fired = std::mem::take\(&mut app.framework.fired\);\n)',
        r'\2\1',
        text,
    )
    shortcuts.write_text(text, encoding='utf-8')
    prefs(ui)
    updates(source, ui)
    from prepare_photocraft_024_tests import prepare as prepare_tests
    prepare_tests(ui)


def menu_dispatch(ui):
    # 0.25 routes the menu, shortcuts and automation through the typed
    # dispatcher. Only the legacy wrapper still calls invoke_unguarded.
    path = ui / 'menus/invoke.rs'
    if not path.is_file():
        return
    text = path.read_text('utf-8')
    if 'fn invoke_unguarded_typed(' not in text:
        return
    hook = 'if let Some(result) = crate::genstudio_ui::menu(app, id, &params)'
    if text.count(hook) != 1:
        raise ValueError('Expected a single GenGate command dispatcher')
    before, typed = text.split('fn invoke_unguarded_typed(', 1)
    if hook in typed:
        return
    before, count = re.subn(re.escape(hook) + r'\s*\{\s*return result;\s*\}', '', before)
    anchor = '    if let Some(result) = before_save(app, id, &params) {'
    if count != 1 or typed.count(anchor) != 1:
        raise ValueError('PhotoCraft typed command dispatcher changed')
    typed = typed.replace(anchor, '    ' + hook + ' {\n        return result.map_err(EngineError::Other);\n    }\n' + anchor)
    path.write_text(before + 'fn invoke_unguarded_typed(' + typed, encoding='utf-8')


def selection_task_bar(ui):
    display = ui / 'canvas/document_display.rs'
    text = display.read_text('utf-8')
    text = text.replace('crate::genstudio_ai_ui::show_bar(app, ui, &xf, host.idx);',
                        'if app.session.active_index() == Some(host.idx) { app.ai_layers.bar_info = serde_json::Value::Null; }')
    display.write_text(text, encoding='utf-8')
    if (ui / 'tools/selection_task_bar.rs').exists():
        # 0.25 adds its own selection bar. Preserve crop/transform priority
        # and fall back to the stock bar when GenGate is hidden or ineligible.
        native = 'crate::tools::selection_task_bar::show(app, ui, bar_area)'
        edit(display, '    drawn |= ' + native + ';', '''    if !drawn {
        drawn = (crate::tools::selection_task_bar::eligible(app)
            && !crate::view_cmds::chrome_hiding_in(app, ui)
            && crate::genstudio_ai_ui::selection_task_bar(app, ui, bar_area))
            || ''' + native + ''';
    }''')
    else:
        edit(display, '        if !drawn {\n            crate::tools::place_action_bar::draw(app, ui, bar_area);',
             '        if !drawn && !crate::genstudio_ai_ui::selection_task_bar(app, ui, bar_area) {\n            crate::tools::place_action_bar::draw(app, ui, bar_area);')
    path = ui / 'genstudio_ai_ui.rs'
    if (ui / 'tools/selection_task_bar.rs').exists():
        edit(path, '    let mut place = app.ui.panels.task_bar;', '''    app.ui.enter_task_bar_context(crate::state::TaskBarContext::Selection {
        doc: doc.0, bounds: [selection.x0, selection.y0, selection.x1, selection.y1],
    });
    let mut place = app.ui.panels.task_bar;''')
    text = path.read_text('utf-8').replace('pub fn show_bar(', '#[cfg(test)]\npub fn show_bar(')
    text = text.replace('use crate::{PhotocraftApp,canvas::ViewXform,theme::Tokens};',
                        'use crate::PhotocraftApp;\n#[cfg(test)]\nuse crate::{canvas::ViewXform,theme::Tokens};')
    text = text.replace('use egui::{TextureHandle,TextureOptions,pos2,vec2};',
                        'use egui::{TextureHandle,TextureOptions,vec2};\n#[cfg(test)]\nuse egui::pos2;')
    path.write_text(text, encoding='utf-8')


def editing_tools(ui):
    bar = ui / 'tools/crop_ui/bar.rs'
    text = bar.read_text('utf-8')
    if 'gengate-crop-output' in text:
        bar.write_text(text.replace('app.ui.gen_studio.selection_prompt', 'app.ui.gen_studio.crop_prompt'), encoding='utf-8')
    anchor = '    if out.settings_changed || out.ratio.is_some() || out.selection {'
    edit(bar, anchor, '''    egui::ComboBox::from_id_salt("gengate-crop-output")
        .selected_text(if app.ui.gen_studio.crop_expand { tl!("Generative Expand") } else { tl!("Crop") })
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut app.ui.gen_studio.crop_expand, false, tl!("Crop"));
            ui.selectable_value(&mut app.ui.gen_studio.crop_expand, true, tl!("Generative Expand"));
        });
    if app.ui.gen_studio.crop_expand {
        ui.add(egui::TextEdit::singleline(&mut app.ui.gen_studio.crop_prompt).desired_width(160.0)
            .hint_text(tl!("Prompt goes here…")));
    }
''' + anchor)
    crop = ui / 'tools/crop_ui.rs'
    text = crop.read_text('utf-8')
    if 'let command = if app.ui.gen_studio.crop_expand' in text:
        if 'let rect = commit.frame.rect;' not in text.split('let command = if app.ui.gen_studio.crop_expand', 1)[1]:
            text = text.replace('        params = json!({"x": rect.x0.round() as i64,',
                                '        let rect = commit.frame.rect;\n        params = json!({"x": rect.x0.round() as i64,')
        crop.write_text(text.replace('app.ui.gen_studio.selection_prompt', 'app.ui.gen_studio.crop_prompt'), encoding='utf-8')
    anchor = '    match app.run("image.crop", params) {'
    edit(crop, anchor, '''    let command = if app.ui.gen_studio.crop_expand {
        if commit.frame.angle != 0.0 || commit.target.is_some() {
            crate::notices::error(app, tl!("Generative Expand needs a straight crop with no resampling.").to_owned());
            return false;
        }
        let rect = commit.frame.rect;
        params = json!({"x": rect.x0.round() as i64, "y": rect.y0.round() as i64,
            "width": px(rect.width()), "height": px(rect.height()), "prompt": app.ui.gen_studio.crop_prompt});
        "genstudio.expand"
    } else { "image.crop" };
    match app.run(command, params) {''')
    image = ui / 'tools/place_action_bar.rs'
    harmonize_calls = image.read_text('utf-8').count('"genstudio.harmonize"')
    if harmonize_calls > 1:
        raise ValueError('Repeated Harmonize hooks in place_action_bar.rs. Prepare from a clean PhotoCraft source.')
    if harmonize_calls == 0:
        edit(image, '    cx.more_menu(ui);', '''    if app.session.active().is_some_and(|st| st.active_layer.is_some_and(|id| {
        !st.doc.is_background(id) && st.doc.layer(id).is_some_and(|layer| layer.visible && layer.surface().is_some())
    })) && Button::new(tl!("Harmonize")).show(ui).clicked() {
        if let Err(message) = app.run("genstudio.harmonize", json!({})) { crate::notices::error(app, message); }
    }
    cx.more_menu(ui);''')


def remove_mode_tests(ui):
    path = ui / 'tools/remove_generative_mode_tests.rs'
    text = path.read_text('utf-8')
    text = text.replace('fn auto_and_on_are_greyed_and_say_why()', 'fn auto_stays_disabled_and_on_selects_gen_gate()')
    text = text.replace('for label in [AUTO, ON] {', 'for label in [AUTO] {')
    text = text.replace('assert_eq!(h.state().ui.tool_options.remove_generative.mode, GenerativeMode::Off, "a greyed choice takes no pick");',
                        'assert_eq!(h.state().ui.tool_options.remove_generative.mode, GenerativeMode::On);\n'
                        '    assert!(h.state().ui.tool_options.remove_ai_fill, "On selects the configured GenGate engine");')
    text = text.replace('assert!(!disabled(&radio(&h, CLOUD)) && !disabled(&radio(&h, DEVICE)), "Cloud and Device live while On");',
                        'assert!(disabled(&radio(&h, CLOUD)) && disabled(&radio(&h, DEVICE)), "GenGate uses the configured engine");')
    text = text.replace('fn every_mode_keeps_todays_remove_params_and_fill()', 'fn off_and_auto_use_native_remove_while_on_routes_to_gen_gate()')
    text = text.replace('assert_eq!(off, json!({"sampleAllLayers": false, "newLayer": false}));',
                        'assert_eq!(off, json!({"sampleAllLayers": false, "newLayer": false, "useAiFill": false}));')
    text = text.replace('for mode in [GenerativeMode::Auto, GenerativeMode::On] {\n        o.remove_generative.mode = mode;\n        assert_eq!(super::remove_params(&o, true, false), off, "{mode:?} sends the params Off sends");\n    }',
                        'o.remove_generative.mode = GenerativeMode::Auto;\n'
                        '    assert_eq!(super::remove_params(&o, true, false), off);\n'
                        '    o.remove_generative.mode = GenerativeMode::On;\n'
                        '    assert_eq!(super::remove_params(&o, true, false)["useAiFill"], true);')
    text = text.replace('    assert_eq!(fill(GenerativeMode::On), today, "On fills as Off does");\n', '')
    path.write_text(text, encoding='utf-8')


def prefs(ui):
    base = ui / 'prefs/prefs_ui'
    fields = base / 'fields.rs'
    text = fields.read_text('utf-8')
    text = text.replace('pub(super) gen_studio_view: Value,', 'pub(super) gen_studio_view: std::collections::BTreeMap<String, bool>,')
    text = re.sub(r'gen_studio_view: serde_json::json!\(\{"progress":true,"bar":true\}\),',
                  'gen_studio_view: std::collections::BTreeMap::from([("progress".into(), true), ("bar".into(), true)]),', text)
    fields.write_text(text, encoding='utf-8')
    edit(fields, 'pub(super) struct PrefPages {', '''pub(super) struct PrefPages {
    pub(super) gen_studio: GenGatePage,''')
    if 'pub(super) struct GenGatePage' not in fields.read_text('utf-8'):
        with fields.open('a', encoding='utf-8') as out:
            out.write('''
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct GenGatePage {
    #[serde(flatten)]
    pub settings: photocraft_engine::genstudio::Settings,
    #[serde(rename="uiView", default)]
    pub view: std::collections::BTreeMap<String, bool>,
}
''')
    edit(fields, '            general: GeneralPage {', '''            gen_studio: GenGatePage {
                settings: prefs.gen_studio.clone(),
                view: std::collections::BTreeMap::from([("progress".into(), true), ("bar".into(), true)]),
            },
            general: GeneralPage {''')
    custom = base / 'custom_rows.rs'
    edit(custom, 'pub(super) struct PrefsCustom {', '''pub(super) struct PrefsCustom {
    gengate: crate::genstudio_ui::PreferencesFacts,''')
    edit(custom, '        PrefsCustom {', '        PrefsCustom {\n            gengate: crate::genstudio_ui::PreferencesFacts::of(app),')
    edit(custom, '    fn nested_open(&self) -> bool {', '''    fn apply(&mut self, saved: &PrefPages) -> Result<(),String> {
        saved.gen_studio.settings.validate()?;
        let mut current=self.gengate.current.clone();
        current.segmentation=saved.gen_studio.settings.segmentation.clone();
        if self.gengate.busy && saved.gen_studio.settings != current {
            return Err("Wait for the current AI operation before changing engine settings".into());
        }
        Ok(())
    }
    fn nested_open(&self) -> bool {''')
    edit(custom, '    fn page(&mut self, ui: &mut egui::Ui, page: &str, draft: &mut SettingsDraft) -> bool {', '''    fn page(&mut self, ui: &mut egui::Ui, page: &str, draft: &mut SettingsDraft) -> bool {
        if page == "genStudio" {
            let mut values = draft.to::<Value>().unwrap_or_default();
            let mut obj = values["genStudio"].as_object().cloned().unwrap_or_default();
            let mut view = obj.remove("uiView").unwrap_or(Value::Null);
            if let Some(action) = crate::genstudio_ui::preferences_fields(&mut self.gengate, ui, &mut obj, &mut view) {
                ui.data_mut(|d| d.insert_temp(egui::Id::unique("gengate-prefs-action"),action));
            }
            ui.data_mut(|d| d.insert_temp(egui::Id::unique("gengate-prefs-advanced"),self.gengate.advanced_open));
            obj.insert("uiView".into(), view);
            values["genStudio"] = Value::Object(obj);
            crate::genstudio_ui::strip_nulls(&mut values);
            if let Err(error)=draft.replace(&values) {ui.label(format!("Could not keep these settings: {error}"));}
        }''')
    dialogs = base / 'dialogs.rs'
    text = dialogs.read_text('utf-8').replace(
        'pages.gen_studio_view = crate::genstudio_ui::preferences_view(app);',
        'pages.gen_studio_view = serde_json::from_value(crate::genstudio_ui::preferences_view(app)).unwrap_or_default();',
    )
    dialogs.write_text(text, encoding='utf-8')
    if 'fn preference_pages(' in text:
        edit(dialogs, '    pages.sort_by_key(|page| SECTIONS.iter()',
             '    pages.push(PageInfo::new("genStudio", "GenGate Settings"));\n    pages.sort_by_key(|page| SECTIONS.iter()')
    else:
        edit(dialogs, 'let pages: Vec<PageInfo> = StandardPage::ALL.into_iter().map(StandardPage::info).collect();',
             'let pages: Vec<PageInfo> = StandardPage::ALL.into_iter().map(StandardPage::info).chain([PageInfo::new("genStudio", "GenGate Settings")]).collect();')
    edit(dialogs, '.custom_page("cursors");', '.custom_page("cursors").custom_page("genStudio");')
    edit(dialogs, '    let doc = match SettingsDocument::new(PrefPages::of(app.session.prefs())) {', '''    let mut pages = PrefPages::of(app.session.prefs());
    pages.gen_studio.view = serde_json::from_value(crate::genstudio_ui::preferences_view(app)).unwrap_or_default();
    let doc = match SettingsDocument::new(pages) {''')
    write_edits = 'fn write_edits(app: &mut PhotocraftApp, (values, resets): Edits) -> Result<Value, String> {'
    text = dialogs.read_text('utf-8')
    if ('return crate::genstudio_ui::confirm_preferences(app, fields.as_object()' in text
            or 'edits.insert("genStudio".into(), current);' in text):
        start = text.index(write_edits) + len(write_edits)
        end = text.index('    let mut reply = json!({});', start)
        dialogs.write_text(text[:start] + '\n' + text[end:], encoding='utf-8')
    edit(dialogs, write_edits, write_edits + '''
    let gen_studio_key = |key: &str| key == "genStudio" || key.starts_with("genStudio.");
    let view_key = |key: &str| key == "genStudio.uiView" || key.starts_with("genStudio.uiView.");
    let mut edits = values.as_object().cloned().unwrap_or_default();
    if edits.keys().chain(resets.iter()).any(|key| gen_studio_key(key) || view_key(key)) {
        let mut current = serde_json::to_value(&app.session.prefs().gen_studio).map_err(|e| e.to_string())?;
        let mut view = crate::genstudio_ui::preferences_view(app);
        let defaults = photocraft_engine::prefs::Preferences::default().to_json();
        let mut studio_changed = false;
        let mut view_changed = false;
        for path in &resets {
            if view_key(path) {
                view_changed = true;
                view = json!({"progress":true,"bar":true});
                continue;
            }
            let keys: Vec<_> = path.split('.').collect();
            let value = keys.iter().fold(&defaults, |value, key| &value[*key]).clone();
            if gen_studio_key(path) {
                studio_changed = true;
                set_gengate_path(&mut current, &keys[1..], value);
            } else {
                edits.insert(path.clone(), value);
            }
        }
        let gengate_keys: Vec<_> = edits.keys().filter(|key| gen_studio_key(key) || view_key(key)).cloned().collect();
        for path in gengate_keys {
            let Some(value) = edits.remove(&path) else { continue };
            let keys: Vec<_> = path.split('.').collect();
            if view_key(&path) {
                view_changed = true;
                set_gengate_path(&mut view, &keys[2..], value);
            } else if path == "genStudio" {
                let mut value = value;
                if let Some(embedded) = value.as_object_mut().and_then(|object| object.remove("uiView")) {
                    view_changed = true;
                    view = embedded;
                }
                studio_changed = true;
                current = value;
            } else {
                studio_changed = true;
                set_gengate_path(&mut current, &keys[1..], value);
            }
        }
        let studio = studio_changed.then(|| serde_json::from_value(current.clone())).transpose().map_err(|e| e.to_string())?;
        if studio_changed && let Some(section) = current.as_object() {
            // Write each top-level setting directly. In particular, keep the
            // presets map intact: its keys are model ids, not preference paths.
            edits.extend(section.iter().map(|(key,value)|(format!("genStudio.{key}"),value.clone())));
        }
        if edits.is_empty() {
            // A view-only Apply still uses the normal preferences command gate.
            edits.insert("genStudio.engine".into(),current["engine"].clone());
        }
        return crate::genstudio_ui::apply_confirmed_preferences(app,studio,view_changed.then_some(&view),json!({"values":edits}));
    }''')
    # Feed/take keep the app outside the hosted dialog's borrow and locks.
    edit(dialogs, 'pub(crate) fn feed(app: &mut PhotocraftApp) {', '''pub(crate) fn feed(app: &mut PhotocraftApp) {
    if let Some(values)=gengate_draft(app) && let Ok(settings)=serde_json::from_value::<photocraft_engine::genstudio::Settings>(values) && settings.uses_presets() {
        photocraft_engine::genstudio::discover(&app.session,settings);
    }''')
    edit(dialogs, 'let saved = (rev != shown_rev).then(|| (rev, PrefPages::of(app.session.prefs())));', '''let saved = (rev != shown_rev).then(|| {
        let mut pages=PrefPages::of(app.session.prefs());
        pages.gen_studio.view=serde_json::from_value(crate::genstudio_ui::preferences_view(app)).unwrap_or_default();
        (rev,pages)
    });''')
    text = dialogs.read_text('utf-8')
    anchor = 'pub(crate) fn take(app: &mut PhotocraftApp, ctx: &egui::Context) {'
    if anchor not in text:
        # Current host names its post-pass function take, with no explicit ctx.
        anchor = 'pub(crate) fn take(app: &mut PhotocraftApp) {'
    edit(dialogs, anchor, anchor + '''
    let gengate_ctx=app.ctx().clone();
    if let Some(advanced)=gengate_ctx.data_mut(|d|d.remove_temp::<bool>(egui::Id::unique("gengate-prefs-advanced"))) { app.ui.gen_studio.advanced_open=advanced; }
    if let Some((id,p))=gengate_ctx.data_mut(|d|d.remove_temp::<(&'static str,Value)>(egui::Id::unique("gengate-prefs-action"))) {
        let result=if id=="gengate.update.check" {crate::gengate_updates_ui::check(app,&p)} else {crate::menus::invoke(app,&gengate_ctx,id,p)};
        if let Err(e)=result {crate::notices::error(app,e);}
    }''')
    text = dialogs.read_text('utf-8')
    if 'clear_cloud_key_fields' not in text:
        text, count = re.subn(r'(?m)^([ \t]*let gengate_ctx\s*=\s*app.ctx\(\).clone\(\);)\n',
                              r'\1\n    if gengate_draft(app).is_none() { crate::genstudio_ui::clear_cloud_key_fields(&gengate_ctx); }\n', text)
        if count != 1:
            raise RuntimeError('Missing Preferences pass for clearing the unsaved key fields')
    if 'fn set_gengate_path(' in text:
        text=text[:text.index('fn set_gengate_path(')]
    text += '''
fn set_gengate_path(value:&mut Value, keys:&[&str], replacement:Value) {
    if let Some((first,rest))=keys.split_first() {set_gengate_path(&mut value[*first],rest,replacement);} else {*value=replacement;}
}
pub(crate) fn gengate_draft(app:&PhotocraftApp)->Option<Value> {
    let mut value=app.framework.dialogs.get::<PrefsDialog>()?.doc.as_ref()?.draft().to::<Value>()?["genStudio"].clone();
    value.as_object_mut()?.remove("uiView");
    Some(value)
}
pub(crate) fn set_gengate_draft(app:&mut PhotocraftApp,mut value:Value)->Result<(),String> {
    let doc=app.framework.dialogs.get_mut::<PrefsDialog>().and_then(|d|d.doc.as_mut()).ok_or("Preferences was closed")?;
    let mut values=doc.draft().to::<Value>().ok_or("Preferences draft is missing")?;
    value["uiView"] = values["genStudio"]["uiView"].clone();
    values["genStudio"]=value;
    crate::genstudio_ui::strip_nulls(&mut values);
    doc.draft_mut().replace(&values).map_err(|e|e.to_string())
}
pub(crate) fn open_gengate_preferences(app:&mut PhotocraftApp)->String {
    open_preferences(app,"genStudio");
    app.framework.dialogs.get::<PrefsDialog>().map_or_else(String::new,|d|d.id().value().to_string())
}
'''
    dialogs.write_text(text, encoding='utf-8')
    path=ui/'prefs/prefs_ui.rs'
    text=path.read_text('utf-8')
    text=re.sub(r'(?m)^pub\(crate\) use dialogs::\{gengate_draft[^\n]*\};\n','',text)
    path.write_text(text,encoding='utf-8')
    edit(path, 'pub use crate::shortcuts::{', 'pub(crate) use dialogs::{gengate_draft,open_gengate_preferences,set_gengate_draft};\npub use crate::shortcuts::{')
    # The menu's file choices edit the same hosted draft, without applying it.
    path = ui / 'genstudio_ui.rs'
    text = path.read_text('utf-8')
    a = text.index('        let dialog = app\n'); b = text.index('        return Some(app.ask_gengate_file',a)
    text = text[:a] + '''        crate::prefs_ui::open_preferences(app,"genStudio");
        let initial_dir=crate::prefs_ui::gengate_draft(app).and_then(|v|v["modelsDir"].as_str().map(str::to_owned));
''' + text[b:]
    a=text.index('            let d = app.ui.dialog_mut(dialog)');b=text.index('        }));',a)
    text=text[:a]+'''            let mut value=crate::prefs_ui::gengate_draft(app).ok_or("Preferences was closed")?;
            value["modelsDir"]=json!(path);
            crate::prefs_ui::set_gengate_draft(app,value)?;
            Ok(json!({"modelsDir":path}))
'''+text[b:]
    a=text.index('        let Some(dialog) = app.ui.dialogs');b=text.index('        let preset =',a)
    text=text[:a]+'''        let values=crate::prefs_ui::gengate_draft(app).ok_or("Open GenGate Settings before choosing a component");
        let values=match values {Ok(value)=>value,Err(e)=>return Some(Err(e.into()))};
'''+text[b:]
    a=text.index('            let d = app.ui.dialog_mut(dialog)');b=text.index('            let original =',a)
    text=text[:a]+'''            let mut value=crate::prefs_ui::gengate_draft(app).ok_or("Preferences was closed")?;
            if workflow {value[&key]=json!(path);crate::prefs_ui::set_gengate_draft(app,value)?;return Ok(json!({"workflowSelected":key}));}
            let mut settings: Settings = serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;
'''+text[b:]
    text=text.replace('*value = serde_json::to_value(settings).map_err(|e| e.to_string())?;',
                      'crate::prefs_ui::set_gengate_draft(app,serde_json::to_value(settings).map_err(|e|e.to_string())?)?;')
    text=text.replace('let dialog = crate::prefs_ui::open_preferences(app, "genStudio");','let dialog=crate::prefs_ui::open_gengate_preferences(app);\n            if dialog.is_empty() {return Some(Err(app.ui.status.clone()));}')
    path.write_text(text, encoding='utf-8')


def updates(source, ui):
    desktop=source/'apps/photocraft/src'
    path=desktop/'main.rs'
    text=path.read_text('utf-8');seen=set();rows=[]
    for line in text.splitlines(keepends=True):
        key=re.sub(r'\s+','',line)
        own=key in ('modgengate_updates_transport;','app.session.gen_studio.updates.check=Some(gengate_updates_transport::service());')
        if own and key in seen:continue
        if own:seen.add(key)
        rows.append(line)
    path.write_text(''.join(rows),encoding='utf-8')
    shutil.copyfile(ROOT/'photocraft/gengate_updates_transport.rs',desktop/'gengate_updates_transport.rs')
    edit(desktop/'gengate_updates_transport.rs','const APP:', 'use craft::update as craft_update;\nconst APP:')
    edit(desktop/'main.rs','mod window_frame;','mod window_frame;\nmod gengate_updates_transport;')
    edit(desktop/'main.rs','            app.open_suite(&cc.egui_ctx',
         '            app.session.gen_studio.updates.check=Some(gengate_updates_transport::service());\n            app.open_suite(&cc.egui_ctx')
    if 'gengate-photocraft-update' not in (ui/'updates_ui.rs').read_text('utf-8'):
        edit(ui/'updates_ui.rs','    // An update starts, and a ready one asks', '''    if let Some(updater)=app.updates_rt.updater.as_mut() {updater.tick(ctx);}
        if let Some(version)=app.updates_rt.updater.as_ref().and_then(|u| u.available().map(|release|release.tag.trim_start_matches('v').to_owned())) {
            if let Some(id)=app.updates_rt.result_dialog.take() {app.framework.dialogs.cancel_by_id(ctx,id);}
            if app.ui.gen_studio.photocraft_update_notified.as_ref()!=Some(&version) {
                app.ui.gen_studio.photocraft_update_notified=Some(version.clone());
                app.ui.updates_open=true;
            }
            if app.ui.updates_open {
                let mut open=true;
                egui::Window::new("PhotoCraft Update").id(egui::Id::unique("gengate-photocraft-update")).open(&mut open).show(ctx,|ui| {
                    ui.label(format!("PhotoCraft {version} is available."));
                    crate::gengate_updates_ui::photocraft_notice(app,ui);
                    if ui.button("Update PhotoCraft").clicked() {crate::gengate_updates_ui::open_photocraft_update(app,&version);}
                });
                app.ui.updates_open=open;
            }
            return;
        }
        // An update starts, and a ready one asks''')
    path=ui/'updates_ui.rs'
    text=path.read_text('utf-8').replace('Some(updater) => {\n            updater.tick(ctx);\n', 'Some(updater) => {\n')
    # Upgrade an already prepared checkout too.
    needle='        if app.ui.gen_studio.photocraft_update_notified.as_ref()'
    before=text[:text.index(needle)]
    if 'result_dialog.take()' not in before[before.rfind('if let Some(version)'):]:
        text=text.replace(needle,'        if let Some(id)=app.updates_rt.result_dialog.take() {app.framework.dialogs.cancel_by_id(ctx,id);}\n'+needle,1)
    tests=ui/'updates_ui/gengate_host_update_tests.rs';tests.parent.mkdir(exist_ok=True)
    shutil.copyfile(ROOT/'photocraft/gengate_host_update_tests.rs',tests)
    if 'mod gengate_host_update_tests;' not in text:
        text+='\n#[cfg(all(test,not(target_arch="wasm32")))]\nmod gengate_host_update_tests;\n'
    path.write_text(text,encoding='utf-8')
