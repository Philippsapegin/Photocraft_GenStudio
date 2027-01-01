"""Wire the Qwen generation workspace into the pinned native editor."""
from pathlib import Path
import shutil
import re

ROOT=Path(__file__).resolve().parents[1]


def preferences_dialog_hooks(text):
    """Keep GenGate validation while retaining the editor's live preference merge."""
    modern = 'fn committed_values(' in text
    if modern:
        old = '&& committed_values(app, fields) != Value::Object(preference_values(app.session.prefs()))'
        new = '&& (committed_values(app, fields) != Value::Object(preference_values(app.session.prefs())) || fields.get("__genstudioView").is_some_and(|v| *v != crate::genstudio_ui::preferences_view(app)))'
        confirm = '''            let values = committed_values(app, f);
            app.run("prefs.set", json!({"path": "", "value": values}))'''
        hooked = '''            let mut fields = f.clone();
            fields.insert("values".into(), committed_values(app, f));
            crate::genstudio_ui::confirm_preferences(app, &fields)'''
    else:
        old = 'is_preferences(fields) && fields.get("values").and_then(Value::as_object).is_some_and(|values| *values != preference_values(app.session.prefs()))'
        new = 'is_preferences(fields) && (fields.get("values").and_then(Value::as_object).is_some_and(|values| *values != preference_values(app.session.prefs())) || fields.get("__genstudioView").is_some_and(|v| *v != crate::genstudio_ui::preferences_view(app)))'
        confirm = '''            let values = f.get("values").cloned().unwrap_or(Value::Null);
            app.run("prefs.set", json!({"path": "", "value": values}))'''
        hooked = '            crate::genstudio_ui::confirm_preferences(app,f)'
    for before, after in ((old, new), (confirm, hooked)):
        if re.sub(r'\s+', '', after) not in re.sub(r'\s+', '', text):
            if text.count(before) != 1:
                raise ValueError('PhotoCraft preferences hook changed: ' + before.splitlines()[0])
            text = text.replace(before, after, 1)
    return text


def studio_enabled(text, commands):
    """Rebuild only our generated true arms after a partial/ repeated prepare."""
    ids=['genstudio.studio.'+name for name in commands]+['genstudio.settings.open']+['genstudio.loras.'+name for name in ('open','configure','settings','metadata.save','append')]
    quoted='(?:'+'|'.join(re.escape('"'+name+'"') for name in ids)+')'
    start=text.index('pub fn is_enabled')
    head,tail=text[:start],text[start:]
    tail=re.sub(r'(?m)^        '+quoted+r'(?:\s*\|\s*'+quoted+r')*\s*=> true,\r?\n','',tail)
    tail=re.sub(r'(    match id \{\n)(?:[ \t]*\n)*',r'\1',tail,count=1)
    arms=''.join('        "'+name+'" => true,\n' for name in ids)
    return head+tail.replace('    match id {\n','    match id {\n'+arms+'\n',1)


def prepare(source,replace):
    engine=source/"crates/engine/src"
    ui=source/"crates/ui-egui/src"
    shutil.copyfile(ROOT/"photocraft/genstudio_generate.rs",engine/"genstudio_generate.rs")
    shutil.copyfile(ROOT/"photocraft/genstudio_workflow.rs",engine/"genstudio_workflow.rs")
    shutil.copyfile(ROOT/"photocraft/genstudio_canvas.rs",ui/"genstudio_canvas.rs")
    shutil.copyfile(ROOT/"photocraft/genstudio_lora.rs",engine/"genstudio_lora.rs")
    shutil.copyfile(ROOT/"photocraft/genstudio_lora_ui.rs",ui/"genstudio_lora_ui.rs")
    for crate in ("engine","ui-egui"):
        manifest=source/"crates"/crate/"Cargo.toml"
        text=manifest.read_text(encoding="utf-8")
        if "base64 =" not in text:
            manifest.write_text(text.replace("[dependencies]","[dependencies]\nbase64 = \"0.22\"",1),encoding="utf-8")
    # base64 is already pinned for the UI in the upstream lockfile. Keep the
    # engine's dependency list in sync so a fresh checkout builds with --locked.
    lock=source/"Cargo.lock"
    text=lock.read_text(encoding="utf-8")
    engine_name = 'photocraft-engine-core' if (source/'crates/engine-core/Cargo.toml').is_file() else 'photocraft-engine'
    start=text.index('name = "'+engine_name+'"')
    end=text.find("\n[[package]]",start)
    if end<0:end=len(text)
    package=text[start:end]
    if not re.search(r'\n "base64(?: 0\.22\.1)?",',package):
        base64_name='base64 0.22.1' if text.count('name = "base64"')>1 else 'base64'
        package=package.replace('dependencies = [\n',f'dependencies = [\n "{base64_name}",\n',1)
        lock.write_text(text[:start]+package+text[end:],encoding="utf-8")
    def module(path,anchor,addition):
        text=path.read_text(encoding="utf-8")
        seen=False;lines=[]
        for line in text.splitlines(keepends=True):
            if line.strip()==addition:
                if seen:continue
                seen=True
            lines.append(line)
        path.write_text("".join(lines),encoding="utf-8")
        if not seen:replace(path,anchor,anchor+"\n"+addition)
    module(engine/"lib.rs","pub mod genstudio;","pub mod genstudio_generate;")
    module(engine/"lib.rs","pub mod genstudio;","pub mod genstudio_workflow;")
    module(engine/"lib.rs","pub mod genstudio;","pub mod genstudio_lora;")
    if 'v.extend(crate::genstudio_lora::specs());' not in (engine/"commands.rs").read_text(encoding="utf-8"):
        replace(engine/"commands.rs","v.extend(crate::genstudio::specs());","v.extend(crate::genstudio::specs());\n    v.extend(crate::genstudio_lora::specs());")
    replace(engine/"prefs.rs", '        section!("edit.preferences.plugIns", "Plug-ins\u2026"),', '        section!("edit.preferences.plugIns", "Plug-ins\u2026"),\n        section!("edit.preferences.genStudio", "Gen Studio\u2026"),')
    replace(ui/"menu_catalog.rs", '    (&["Edit", "Preferences"], "Plug-ins\u2026", None, "edit.preferences.plugIns"),', '    (&["Edit", "Preferences"], "Plug-ins\u2026", None, "edit.preferences.plugIns"),\n    (&["Edit", "Preferences"], "Gen Studio\u2026", None, "edit.preferences.genStudio"),')
    if 'v.extend(crate::genstudio_generate::specs());' not in (engine/"commands.rs").read_text(encoding="utf-8"):
        replace(engine/"commands.rs","v.extend(crate::genstudio::specs());","v.extend(crate::genstudio::specs());\n    v.extend(crate::genstudio_generate::specs());")
    module(ui/"lib.rs","pub mod genstudio_ui;","pub mod genstudio_canvas;")
    module(ui/"lib.rs","pub mod genstudio_ui;","pub mod genstudio_lora_ui;")
    replace(ui/"lib.rs","pub(crate) ai_layers: crate::genstudio_ai_ui::Cache,","pub(crate) ai_layers: crate::genstudio_ai_ui::Cache,\n    pub(crate) studio: crate::genstudio_canvas::Cache,")
    replace(ui/"lib.rs","ai_layers: Default::default(),","ai_layers: Default::default(),\n            studio: Default::default(),")
    if not (ui/'file_open.rs').read_text(encoding='utf-8').find('Vec<OsFile>') >= 0:
        # Clean the duplicate hook left by the early pre-format preparer.
        path=ui/"lib.rs"
        text=path.read_text(encoding="utf-8")
        condition='!crate::genstudio_canvas::dropped(self, ctx, &dropped, at)'
        double=f'            if {condition} {{\n                if {condition} {{\n                    self.open_dropped(ctx, dropped, at);\n                }}\n            }}'
        single=f'            if {condition} {{\n                self.open_dropped(ctx, dropped, at);\n            }}'
        if double in text:path.write_text(text.replace(double,single),encoding="utf-8")
        if "genstudio_canvas::dropped" not in (ui/"lib.rs").read_text(encoding="utf-8"):
            replace(ui/"lib.rs","            self.open_dropped(ctx, dropped, at);","            if !crate::genstudio_canvas::dropped(self,ctx,&dropped,at) { self.open_dropped(ctx, dropped, at); }")
    if '"genstudio.studio."' not in (engine/"jobs.rs").read_text(encoding="utf-8"):
        replace(engine/"jobs.rs",'const PREFIXES: &[&str] = &["jobs.",','const PREFIXES: &[&str] = &["genstudio.studio.", "genstudio.reference.", "jobs.",')
    if 'j.command.starts_with("genstudio.studio.")' not in (ui/"jobs_ui.rs").read_text(encoding="utf-8"):
        replace(ui/"jobs_ui.rs",'j.command.starts_with("genstudio.fill.")','(j.command.starts_with("genstudio.fill.") || j.command.starts_with("genstudio.studio.") || j.command.starts_with("genstudio.reference."))')
    jobs_ui=ui/'jobs_ui.rs'
    if 'j.command.starts_with("genstudio.loras.")' not in jobs_ui.read_text(encoding='utf-8'):
        replace(jobs_ui,'j.command.starts_with("genstudio.reference.")','j.command.starts_with("genstudio.reference.") || j.command.starts_with("genstudio.loras.")')
    commands=("inspect","configure","submit","reference.browse","reference.set","reference.remove","reference.selection","layer.restore","workflow.browse","workflow.set")
    # These hidden automation actions still participate in PhotoCraft's command
    # catalog. Reuse the editor's translated action words beside the suite name.
    words=("Properties","Settings","Generate","Open","Add","Remove","Selection","Open","Open","Settings")
    for catalog in (ui/"i18n").glob("*.tsv"):
        text=catalog.read_text(encoding="utf-8")
        plain={cells[1]:cells[2] for line in text.splitlines() if len(cells:=line.split("\t"))==3 and not cells[0]}
        for name,word in zip(commands,words):
            label=f"Gen Studio {name}"
            if label not in plain:text+=f"\n\t{label}\tGen Studio · {plain.get(word,word)}\n"
        catalog.write_text(text,encoding="utf-8")
    menu=ui/"menus.rs"
    text=menu.read_text(encoding="utf-8")
    plugin_label='Plug-ins'
    anchor=f'    ("genstudio.open", "Gen Studio…", &["Filter", "{plugin_label}"], None),'
    if '"genstudio.studio.inspect"' not in text:
        entries="\n".join(f'    ("genstudio.studio.{name}", "Gen Studio {name}", &[], None),' for name in commands)
        text=text.replace(anchor,anchor+"\n"+entries)
        target='    match id {'
        # UI command enabled checks are in is_enabled (rather than dispatch).
        pos=text.index('pub fn is_enabled')
        head,tail=text[:pos],text[pos:]
        insert='        '+" | ".join('"genstudio.studio.'+name+'"' for name in commands)+' => true,\n'
        tail=tail.replace(target,target+"\n"+insert,1)
        text=head+tail
        menu.write_text(text,encoding="utf-8")
    for name in commands:
        text=menu.read_text(encoding='utf-8')
        command='genstudio.studio.'+name
        if '"'+command+'",' not in text:
            text=text.replace(anchor,anchor+'\n    ("'+command+'", "Gen Studio '+name+'", &[], None),')
            pos=text.index('pub fn is_enabled')
            text=text[:pos]+text[pos:].replace('    match id {','    match id {\n        "'+command+'" => true,',1)
            menu.write_text(text,encoding='utf-8')

    text=menu.read_text(encoding="utf-8")
    if '"genstudio.settings.open",' not in text:
        text=text.replace(anchor,anchor+'\n    ("genstudio.settings.open", "Gen Studio Settings", &[], None),')
        pos=text.index('pub fn is_enabled')
        text=text[:pos]+text[pos:].replace('    match id {','    match id {\n        "genstudio.settings.open" => true,',1)
        menu.write_text(text,encoding="utf-8")
    for catalog in (ui/"i18n").glob("*.tsv"):
        text=catalog.read_text(encoding="utf-8")
        plain={cells[1]:cells[2] for line in text.splitlines() if len(cells:=line.split("\t"))==3 and not cells[0]}
        line="\tGen Studio Settings\tGen Studio "+plain.get("Settings","Settings")
        if "\tGen Studio Settings\t" in text:
            text="\n".join(line if row.startswith("\tGen Studio Settings\t") else row for row in text.split("\n"))
        else:text+="\n"+line+"\n"
        catalog.write_text(text,encoding="utf-8")

    text=menu.read_text(encoding="utf-8")
    for plugin_label in ('Plug-ins', 'Plugins'):
        text=text.replace(f'"Gen Studio Settings", &["Filter", "{plugin_label}"]','"Gen Studio Settings", &[]')
    menu.write_text(text,encoding="utf-8")
    if not (ui/'prefs/prefs_ui/custom_rows.rs').is_file():
        path=ui/"prefs_ui.rs"
        text=path.read_text(encoding="utf-8")
        text=text.replace('prefs_body(ui, f, system);','prefs_body(app, ui, f, system);')
        text=text.replace('fn prefs_body(ui: &mut egui::Ui,','fn prefs_body(app: &mut PhotocraftApp, ui: &mut egui::Ui,')
        if '__genstudioView' not in text:
            text=text.replace('    let mut values = f.get("values").cloned().unwrap_or(Value::Null);','    let mut studio_view=f.get("__genstudioView").cloned().unwrap_or_else(||crate::genstudio_ui::preferences_view(app));\n    let mut values = f.get("values").cloned().unwrap_or(Value::Null);',1)
            text=text.replace('                    section_fields(ui, &section, obj, &order, lang, system, filter);','                    if section == "genStudio" {crate::genstudio_ui::preferences(app,ui,obj,&mut studio_view);} else {section_fields(ui, &section, obj, &order, lang, system, filter);}')
            text=text.replace('    f.insert("values".into(), values);','    f.insert("__genstudioView".into(),studio_view);\n    f.insert("values".into(), values);',1)
        text=preferences_dialog_hooks(text)
        path.write_text(text,encoding="utf-8")
        text=path.read_text(encoding="utf-8")
        if '// genstudio: reset view defaults.' not in text:
            text=text.replace('                    values[&section] = def;', '                    // genstudio: reset view defaults.\n                    if section == "genStudio" {studio_view=serde_json::json!({"progress":true,"bar":true});}\n                    values[&section] = def;')
            path.write_text(text,encoding="utf-8")
    for catalog in (ui/"i18n").glob("*.tsv"):
        text=catalog.read_text(encoding="utf-8")
        if "\tGen Studio\t" not in text:text+="\n\tGen Studio\tGen Studio\n"
        catalog.write_text(text,encoding="utf-8")

    for catalog in (ui/"i18n").glob("*.tsv"):
        text=catalog.read_text(encoding="utf-8")
        # This suite intentionally uses English labels in every editor locale.
        # Include the serialized preference names in the catalog as well: native
        # Preferences search and its coverage check inspect those names.
        for label in ("Generation prompt","Generated reference","Model","Engine",
                      "Text encoder","Vae","Comfy startup","Direct startup",
                      "Comfy url","Comfy dir","Comfy python","Direct python",
                      "Models dir","Runtime root","Comfy","Direct","Off",
                      "App start","First request"):
            if "\t"+label+"\t" not in text:text+="\n\t"+label+"\t"+label+"\n"
        catalog.write_text(text,encoding="utf-8")
    # A panel drag reaches the document area before floating windows draw.
    # Consume a GenGate drop first so it cannot copy/reorder the document layer.
    transfer=ui/"layer_transfer.rs"
    if transfer.exists() and 'fn panel_transfer(' in transfer.read_text(encoding='utf-8'):
        anchor = '    if let Some((dest_doc, drop_target)) = t.prepared_target {'
        if 'finish_gengate_drop(app, ctx, &t)' not in transfer.read_text(encoding='utf-8'):
            replace(transfer, anchor, '    if finish_gengate_drop(app, ctx, &t) { return; }\n' + anchor)
    elif transfer.exists() and 'genstudio_canvas::layer_drop' not in transfer.read_text(encoding='utf-8'):
        replace(transfer,'    if let Some((dest, at)) = target {',
            '    if let Some(layer) = t.layers.first()\n        && crate::genstudio_canvas::layer_drop(app,ctx,t.source.0,*layer) {\n        clear(ctx);\n        ctx.data_mut(|d|d.remove::<u64>(egui::Id::new("layer-drag")));\n        return;\n    }\n    if let Some((dest, at)) = target {')
    for action in ('open','configure','settings','metadata.save','append'):
        menu_text=menu.read_text(encoding='utf-8')
        command='genstudio.loras.'+action
        if '"'+command+'",' not in menu_text:
            menu_text=menu_text.replace(anchor,anchor+'\n    ("'+command+'", "LoRAs '+action+'", &[], None),')
            pos=menu_text.index('pub fn is_enabled')
            menu_text=menu_text[:pos]+menu_text[pos:].replace('    match id {','    match id {\n        "'+command+'" => true,',1)
            menu.write_text(menu_text,encoding='utf-8')
    for catalog in (ui/'i18n').glob('*.tsv'):
        text=catalog.read_text(encoding='utf-8')
        for label in ('LoRA folder','Layer to GenGate','LoRAs open','LoRAs configure','LoRAs settings','LoRAs metadata.save','LoRAs append','Loras'):
            if '\t'+label+'\t' not in text:text+='\n\t'+label+'\t'+label+'\n'
        catalog.write_text(text,encoding='utf-8')
    menu.write_text(studio_enabled(menu.read_text(encoding='utf-8'),commands),encoding='utf-8')
