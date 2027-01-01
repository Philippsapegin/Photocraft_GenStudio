//! GenGate generation workspace. Native widgets, shared with the editor's theme.
use crate::PhotocraftApp;
use photocraft_engine::genstudio::{Engine, Settings, Startup};
use serde_json::{Value, json};

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct State {
    #[serde(skip)]
    pub crop_expand: bool,
    #[serde(skip)]
    pub crop_prompt: String,
    pub updates_open: bool,
    #[serde(skip)]
    pub updates_startup_checked: bool,
    #[serde(skip)]
    pub updates_notified: Option<String>,
    pub open: bool,
    pub palette_position: Option<[f32;2]>,
    pub palette_size: Option<[f32;2]>,
    #[serde(skip)]
    pub palette_live: bool,
    pub collapsed: bool,
    pub settings_open: bool,
    pub advanced_open: bool,
    #[serde(skip)]
    pub advanced_were_open: bool,
    pub workspace: crate::genstudio_canvas::Workspace,
    pub draft: Option<Settings>,
    pub hide_fill_progress: bool,
    pub hide_ai_bar: bool,
    pub selection_prompt: String,
    #[serde(skip)]
    pub last_probe: Option<std::time::Instant>,
    #[serde(skip)]
    pub initialized: bool,
    #[serde(skip)]
    pub window_position: Option<[f32; 2]>,
    #[serde(skip)]
    pub drag_offset: Option<[f32; 2]>,
    #[serde(skip)]
    pub was_pending: bool,
    #[serde(skip)]
    pub remove_start_notice: Option<u64>,
}

pub fn menu(app: &mut PhotocraftApp, id: &str, params: &Value) -> Option<Result<Value, String>> {
    if id == "genstudio.updates.check" { return Some(crate::gengate_updates_ui::check(app,params)); }
    if let Some(result) = crate::genstudio_canvas::menu(app, id, params) {
        return Some(result);
    }
    if id == "edit.aiFill" {
        return Some(app.run(id, params.clone()).inspect(|_| {
            app.ui.mask_target = false;
            app.ui.properties_layer = app.session.active().and_then(|st| st.active_layer).map(|id| id.0);
            app.ui.panels.properties = true;
            app.ui.dock.collapsed.retain(|group| *group != crate::dock::Group::Properties);
        }));
    }
    if id == "genstudio.ai.bar.set" {
        return Some(match params.get("enabled").and_then(Value::as_bool) {
            Some(enabled) => {
                app.ui.gen_studio.hide_ai_bar = !enabled;
                Ok(json!({"enabled":enabled}))
            }
            None => Err("AI prompt bar enabled must be a boolean".into()),
        });
    }
    if id == "genstudio.progress.set" {
        return Some(match params.get("enabled").and_then(Value::as_bool) {
            Some(enabled) => {
                app.ui.gen_studio.hide_fill_progress = !enabled;
                Ok(json!({"enabled":enabled}))
            }
            None => Err("Mask progress enabled must be a boolean".into()),
        });
    }
    if id == "genstudio.models.browse" {
        let dialog = app
            .ui
            .dialogs
            .iter()
            .rev()
            .find(|d| crate::prefs_ui::is_preferences(&d.fields))
            .map(|d| d.id)
            .unwrap_or_else(|| crate::prefs_ui::open_preferences(app, "genStudio"));
        let initial_dir = app.ui.dialogs.iter().find(|d| d.id == dialog).and_then(|d| d.fields["values"]["genStudio"]["modelsDir"].as_str()).map(str::to_owned);
        return Some(app.ask_file(crate::file_dialog::FileDialogRequest::Folder { initial_dir }, move |app, answer| {
            let crate::file_dialog::FileDialogAnswer::FolderTo(path) = answer else { return Err("Expected a models folder".into()) };
            let d = app.ui.dialog_mut(dialog).ok_or("Preferences was closed")?;
            let value = d.fields.get_mut("values").and_then(|v| v.get_mut("genStudio")).and_then(Value::as_object_mut).ok_or("Preferences draft is missing")?;
            value.insert("modelsDir".into(), json!(path));
            Ok(json!({"modelsFolderSelected":true}))
        }));
    }
    if id == "genstudio.component.browse" {
        let key = match params.get("component").and_then(Value::as_str) {
            Some(key @ ("modelFile" | "textEncoder" | "promptUpsampler" | "vae" | "constantLora" | "fillWorkflow" | "removeWorkflow" | "studioWorkflow")) => key.to_owned(),
            _ => return Some(Err("Choose a valid preset component".into())),
        };
        let Some(dialog) = app.ui.dialogs.iter().rev().find(|d| crate::prefs_ui::is_preferences(&d.fields)).map(|d| d.id) else {
            return Some(Err("Open GenGate Settings before choosing a component".into()));
        };
        let values = app.ui.dialogs.iter().find(|d| d.id == dialog).map(|d| d.fields["values"]["genStudio"].clone()).unwrap_or(Value::Null);
        let preset = values["model"].as_str().unwrap_or("qwen-image-2.1-turbo").to_owned();
        let workflow=matches!(key.as_str(),"fillWorkflow"|"removeWorkflow"|"studioWorkflow");
        let initial_dir = values["modelsDir"].as_str().map(str::to_owned);
        let request = crate::file_dialog::FileDialogRequest::Open {
            multiple: false,
            initial_dir,
            extensions: Some(if workflow {vec!["json".into()]}else{vec!["safetensors".into(), "pt".into(), "ckpt".into()]}),
        };
        return Some(app.ask_file(request, move |app, answer| {
            let crate::file_dialog::FileDialogAnswer::Paths(paths) = answer else { return Err("Choose a model component file on this computer".into()) };
            let path = paths.first().ok_or("No component file selected")?;
            let d = app.ui.dialog_mut(dialog).ok_or("Preferences was closed")?;
            let value = d.fields.get_mut("values").and_then(|v| v.get_mut("genStudio")).ok_or("Preferences draft is missing")?;
            if workflow {value[&key]=json!(path);return Ok(json!({"workflowSelected":key}));}
            let mut settings: Settings = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
            let original = settings.model.clone();
            settings.model = preset.clone();
            let parts = settings.components_mut();
            match key.as_str() {
                "modelFile" => parts.model_file = path.clone(),
                "textEncoder" => parts.text_encoder = path.clone(),
                "promptUpsampler" => parts.prompt_upsampler = path.clone(),
                "vae" => parts.vae = path.clone(),
                "constantLora" => parts.constant_lora = path.clone(),
                _ => return Err("Unknown component".into()),
            }
            settings.model = original;
            settings.validate()?;
            *value = serde_json::to_value(settings).map_err(|e| e.to_string())?;
            Ok(json!({"componentSelected":key,"preset":preset}))
        }));
    }
    if id != "genstudio.open" && id != "genstudio.settings.open" {
        return None;
    }
    if params.get("open").is_some_and(|value| !value.is_boolean()) {
        return Some(Err("GenGate open must be a boolean".into()));
    }
    let open = params.get("open").and_then(Value::as_bool).unwrap_or(true);
    if id == "genstudio.settings.open" {
        if open {
            let dialog = crate::prefs_ui::open_preferences(app, "genStudio");
            return Some(Ok(json!({"dialog":dialog,"section":"genStudio"})));
        }
        return Some(Ok(json!({"open":false})));
    }
    app.ui.gen_studio.open = open;
    app.ui.gen_studio.palette_live = false;
    if open {
        crate::genstudio_canvas::opened(app);
    }
    Some(Ok(json!({"window":if id == "genstudio.open" {"genStudio"} else {"genStudioSettings"},"open":open})))
}

fn text(ui: &mut egui::Ui, label: &str, value: &mut String) {
    let caption = ui.label(label);
    ui.add(egui::TextEdit::singleline(value).desired_width(350.0)).labelled_by(caption.id);
    ui.end_row();
}

pub(crate) struct FloatingHeader {
    pub drag: egui::Response,
    pub close: egui::Response,
    pub toggle: bool,
    pub band: egui::Rect,
}

/// Shared compact title strip for the GenGate floating windows.
pub(crate) fn floating_header(ui: &mut egui::Ui, key: &str, caption: &str, title: egui::text::LayoutJob, collapse: Option<bool>) -> FloatingHeader {
    let title = ui.fonts_mut(|f| f.layout_job(title));
    let button = ui.spacing().interact_size.y;
    let gap = ui.spacing().item_spacing.x;
    let collapsed = collapse == Some(true);
    let height = button.max(title.size().y);
    let width = if collapsed { (title.size().x + 2.0 * (button + gap)).min(ui.available_width()) } else { ui.available_width() };
    let (header, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let band = header.expand2(egui::vec2(8.0, 4.0));
    let mut corners = ui.visuals().window_corner_radius;
    if !collapsed { corners.sw = 0; corners.se = 0; }
    ui.painter().rect_filled(band, corners, ui.visuals().widgets.open.weak_bg_fill);
    if !collapsed { ui.painter().hline(band.x_range(), band.bottom() + 0.5, ui.visuals().window_stroke); }
    let mut title_left = header.left();
    let mut toggle = false;
    if let Some(collapsed) = collapse {
        let rect = egui::Rect::from_min_size(header.left_center() - egui::vec2(0.0, button / 2.0), egui::Vec2::splat(button));
        let label = format!("{} {caption}", if collapsed { "Expand" } else { "Collapse" });
        let response = ui.put(rect, egui::Button::new("").frame(false)).on_hover_text(&label);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
        let mut icon = response.clone();
        icon.rect = egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(ui.spacing().icon_width));
        egui::collapsing_header::paint_default_icon(ui, if collapsed { 0.0 } else { 1.0 }, &icon);
        title_left = rect.right() + gap;
        toggle = response.clicked();
    }
    let close_rect = egui::Rect::from_min_size(header.right_center() - egui::vec2(button, button / 2.0), egui::Vec2::splat(button));
    let close_label = format!("Close {caption}");
    let close = ui.interact(close_rect, ui.id().with((key, "close")), egui::Sense::click()).on_hover_text(&close_label);
    close.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &close_label));
    let visuals = ui.style().interact(&close);
    let cross = egui::Rect::from_center_size(close_rect.center(), egui::Vec2::splat(12.0)).expand(visuals.expansion);
    ui.painter().line_segment([cross.left_top(), cross.right_bottom()], visuals.fg_stroke);
    ui.painter().line_segment([cross.right_top(), cross.left_bottom()], visuals.fg_stroke);
    let title_rect = header.with_min_x(title_left).with_max_x(close_rect.left() - gap);
    let drag = ui.interact(title_rect, ui.id().with((key, "title-drag")), egui::Sense::click_and_drag());
    ui.scope_builder(egui::UiBuilder::new().max_rect(title_rect).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
        ui.add(egui::Label::new(title).truncate().selectable(false));
    });
    toggle |= collapse.is_some() && drag.double_clicked();
    FloatingHeader { drag, close, toggle, band }
}

pub(crate) fn floating_title(ui: &egui::Ui, text: &str) -> egui::text::LayoutJob {
    let mut title = egui::text::LayoutJob::default();
    title.append(text, 0.0, egui::TextFormat {
        font_id: crate::theme::semibold(egui::TextStyle::Heading.resolve(ui.style()).size),
        color: crate::theme::Tokens::get(ui.ctx()).text, ..Default::default()
    });
    title
}

pub(crate) fn palette_frame(ctx: &egui::Context, native: bool, collapsed: bool) -> egui::Frame {
    let style = ctx.global_style();
    let mut frame = egui::Frame::window(&style).inner_margin(egui::Margin::symmetric(8, 4));
    if native && cfg!(target_os = "windows") {
        // The OS region cuts out the corners. Fill all pixels inside it, including
        // those that would otherwise belong to the egui window shadow.
        frame = frame.stroke(egui::Stroke::NONE).corner_radius(egui::CornerRadius::ZERO)
            .shadow(egui::Shadow::NONE);
        if collapsed { frame = frame.fill(style.visuals.widgets.open.weak_bg_fill); }
    }
    frame
}

/// Absolute pointer offset keeps custom title-strip dragging smooth.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FloatingPosition {
    pub position: Option<[f32; 2]>,
    offset: Option<[f32; 2]>,
}
impl FloatingPosition {
    pub fn prepare<'a>(&mut self, ctx: &egui::Context, mut window: egui::Window<'a>) -> egui::Window<'a> {
        let (at, down) = ctx.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down()));
        if let (Some(at), Some([x, y])) = (at, self.offset) {
            self.position = Some([at.x - x, at.y - y]);
            if down { ctx.request_repaint(); }
        }
        if !down { self.offset = None; }
        if let Some([x, y]) = self.position.take() { window = window.current_pos(egui::pos2(x, y)); }
        window
    }
    pub fn finish(&mut self, ctx: &egui::Context, rect: egui::Rect, header: &FloatingHeader) {
        if ctx.input(|i| i.pointer.primary_down()) && header.drag.is_pointer_button_down_on() && self.offset.is_none()
            && let Some(origin) = ctx.input(|i| i.pointer.press_origin()) {
            self.offset = Some([origin.x - rect.min.x, origin.y - rect.min.y]);
        }
        if header.toggle { self.position = Some([rect.min.x, rect.min.y]); self.offset = None; ctx.request_repaint(); }
    }
}

fn workspace_header(ui: &mut egui::Ui, model: &str, collapsed: bool) -> FloatingHeader {
    let mut title = floating_title(ui, "GenGate");
    title.append(&format!(" | {model}"), 0.0, egui::TextFormat {
        font_id: egui::FontId::proportional(egui::TextStyle::Heading.resolve(ui.style()).size),
        color: crate::theme::Tokens::get(ui.ctx()).text, ..Default::default()
    });
    floating_header(ui, "gengate", "GenGate", title, Some(collapsed))
}

pub fn show(app: &mut PhotocraftApp, ctx: &egui::Context) {
    crate::gengate_updates_ui::show(app,ctx);
    crate::genstudio_palette::show(app,ctx);
}
pub(crate) fn show_in_viewport(app: &mut PhotocraftApp, ctx: &egui::Context, native: bool) {
    if let Some(job) = app.session.jobs().into_iter().find(|job| job.state == "running" && job.message.starts_with("Starting"))
        && ((job.command.starts_with("genstudio.fill.") || job.command == "genstudio.studio.generate")
            || job.label == "Remove · Ai Fill"
            || job.label == "Ai Fill")
        && job.message.starts_with("Starting")
        && app.ui.gen_studio.remove_start_notice != Some(job.id.0)
    {
        app.ui.gen_studio.remove_start_notice = Some(job.id.0);
        crate::notices::post(app, "GenGate", vec!["Starting the local AI engine. This may take a moment.".into()], false, None);
    }
    if !app.ui.gen_studio.initialized {
        app.ui.gen_studio.initialized = true;
        if app.session.prefs().gen_studio.startup() == Startup::AppStart
            && let Err(e) = app.run("genstudio.engine.ensure", json!({"event":"appStart"}))
        {
            crate::notices::error(app, e);
        }
    }
    crate::genstudio_canvas::tick(app, ctx);
    let state = photocraft_engine::genstudio::snapshot(&app.session);
    let pending = state.get("pending").and_then(Value::as_bool).unwrap_or(false);
    let activity = app.session.jobs().into_iter().find(|job| {
        job.state == "running"
            && ((job.command.starts_with("genstudio.fill.") || job.command == "genstudio.studio.generate")
                || job.label == "Remove · Ai Fill"
                || job.label == "Ai Fill")
    });
    let engine_busy = pending || activity.is_some() || photocraft_engine::genstudio_queue::has_pending(&app.session);
    let start_message = if pending && state["status"]["state"] == "starting" {
        Some("Starting the AI engine…".to_owned())
    } else {
        app.session
            .jobs()
            .iter()
            .find(|j| {
                j.state == "running"
                    && ((j.command.starts_with("genstudio.fill.") || j.command == "genstudio.studio.generate")
                        || j.label == "Remove · Ai Fill"
                        || j.label == "Ai Fill")
                    && j.message.starts_with("Starting")
            })
            .map(|_| "Starting the AI engine…".to_owned())
    };
    if pending && !app.ui.gen_studio.was_pending && state["status"]["message"].as_str().is_some_and(|s| s.starts_with("Starting")) {
        crate::notices::post(app, "GenGate", vec!["Starting the local AI engine. This may take a moment.".into()], false, None);
    }
    if pending {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    if app.ui.gen_studio.was_pending && !pending && state["status"]["state"] == "error" {
        let error = state["status"]["message"].as_str().unwrap_or("Engine command failed").to_owned();
        crate::notices::error(app, error);
    }
    app.ui.gen_studio.was_pending = pending;
    if !app.ui.gen_studio.open {
        app.ui.gen_studio.drag_offset = None;
        return;
    }
    if !engine_busy && activity.is_none() && app.ui.gen_studio.last_probe.is_none_or(|time| time.elapsed() > std::time::Duration::from_secs(2)) {
        app.ui.gen_studio.last_probe = Some(std::time::Instant::now());
        photocraft_engine::genstudio::probe(&app.session);
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(250));
    let mut open = true;
    let mut workspace_actions = Vec::new();
    if !app.ui.gen_studio.advanced_open {
        app.ui.gen_studio.advanced_were_open = false;
    }
    if app.ui.gen_studio.open {
        let settings=&app.session.prefs().gen_studio;
        let model = if let Some(provider)=settings.studio_cloud { settings.cloud_model(provider).to_owned() }
            else if settings.workflow_mode() && settings.studio_workflow_source == "active" {"Active ComfyUI workflow".to_owned()} else if settings.workflow_mode(){std::path::Path::new(&settings.studio_workflow).file_stem().and_then(|v|v.to_str()).unwrap_or("ComfyUI workflow").to_owned()}
            else{photocraft_engine::genstudio::model_spec(&settings.model).map_or("Choose model",|m|m.label).to_owned()};
        let caption = format!("GenGate | {model}");
        // The custom header owns collapse; migrate the old invisible native body.
        let mut expanded = egui::collapsing_header::CollapsingState::load_with_default_open(ctx, egui::Id::new("genstudio-workspace").with("collapsing"), true);
        expanded.set_open(true);
        expanded.store(ctx);
        let collapsed = app.ui.gen_studio.collapsed;
        let (pointer, down) = ctx.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down()));
        if !native && let (Some(at), Some([x, y])) = (pointer, app.ui.gen_studio.drag_offset) {
            // Apply the absolute grab position before drawing this frame. Reading
            // the previous Area rect inside the body dropped every other delta.
            app.ui.gen_studio.window_position = Some([at.x - x, at.y - y]);
            if down {
                ctx.request_repaint();
            }
        }
        if !down {
            app.ui.gen_studio.drag_offset = None;
        }
        let palette_frame = palette_frame(ctx, native, collapsed);
        let mut window = egui::Window::new(&caption)
            .title_bar(false)
            .movable(false)
            .id(egui::Id::new(if collapsed { "gengate-workspace-chip" } else { "genstudio-workspace" }))
            .default_pos(ctx.content_rect().center() - egui::vec2(470.0, 325.0))
            .default_size(egui::vec2(940.0, 650.0))
            .min_size(egui::vec2(680.0, 460.0))
            .max_height((ctx.content_rect().height() - 32.0).max(360.0))
            .frame(palette_frame)
            .resizable(true);
        if collapsed {
            window = window.auto_sized();
        }
        if native {
            window=window.order(egui::Order::Background).fixed_pos(egui::Pos2::ZERO).fixed_size(ctx.content_rect().size());
        }
        if !native && let Some([x, y]) = app.ui.gen_studio.window_position.take() {
            window = window.current_pos(egui::pos2(x, y));
        }
        let mut header = None;
        let response = window.show(ctx, |ui| {
            if native {ui.set_min_size(ui.available_size());}
            let title = workspace_header(ui, &model, collapsed);
            open = !title.close.clicked();
            header = Some(title);
            if collapsed {
                return;
            }
            egui::Frame::NONE.inner_margin(egui::Margin::symmetric(8, 12)).show(ui, |ui| {
                let body_height = (ui.available_height() - 38.0).max(340.0);
                ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), body_height), egui::Layout::top_down(egui::Align::Min), |ui| {
                    workspace_actions = crate::genstudio_canvas::workflow_controls(app,ui);
                    workspace_actions.extend(crate::genstudio_canvas::show(app, ui));
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if pending || activity.is_some() {
                        ui.add(egui::Spinner::new().size(12.0));
                    }
                    if !pending && activity.is_none()
                        && let Some(reason) = app.studio.info["controls"]["generateDisabledReason"].as_str() {
                        ui.add(egui::Label::new(egui::RichText::new(reason).size(11.0).color(crate::theme::Tokens::get(ui.ctx()).warning)).truncate());
                        ui.separator();
                    }
                    let message = start_message
                        .as_deref()
                        .or_else(|| activity.as_ref().map(|j| j.message.as_str()).filter(|s| !s.is_empty()))
                        .unwrap_or_else(|| idle_message(&state));
                    ui.add(egui::Label::new(egui::RichText::new(message).size(11.0).color(crate::theme::Tokens::get(ui.ctx()).text_dim)).truncate());
                });
            });
        });
        if let (Some(response), Some(header)) = (response, header) {
            let drag = &header.drag;
            let toggle = header.toggle;
            let rect = response.response.rect;
            crate::genstudio_canvas::set_window_rect(app,ctx,rect);
            if native && drag.drag_started() {ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);}
            if !native && down
                && drag.is_pointer_button_down_on()
                && app.ui.gen_studio.drag_offset.is_none()
                && let Some(origin) = ctx.input(|i| i.pointer.press_origin())
            {
                app.ui.gen_studio.drag_offset = Some([origin.x - rect.min.x, origin.y - rect.min.y]);
            }
            if toggle {
                app.ui.gen_studio.collapsed = !collapsed;
                app.ui.gen_studio.window_position = Some([rect.min.x, rect.min.y]);
                app.ui.gen_studio.drag_offset = None;
                ctx.request_repaint();
            }
            if let Some(info) = app.studio.info.as_object_mut() {
                info.insert("window".into(), json!({"collapsed":collapsed,"rect":[rect.min.x,rect.min.y,rect.width(),rect.height()],"titleRect":[drag.rect.min.x,drag.rect.min.y,drag.rect.width(),drag.rect.height()],"headerRect":[header.band.min.x,header.band.min.y,header.band.width(),header.band.height()],"closeRect":[header.close.rect.min.x,header.close.rect.min.y,header.close.rect.width(),header.close.rect.height()]}));
            }
        }
        app.ui.gen_studio.open = open;
    }
    for (id, params) in workspace_actions {
        if let Err(e) = crate::menus::invoke(app, ctx, id, params) {
            crate::notices::error(app, e);
        }
    }
    if !native || !app.ui.gen_studio.collapsed {crate::genstudio_lora_ui::show(app,ctx,native);}
}

fn component(ui: &mut egui::Ui, label: &str, value: &mut String, catalog: &Value, key: &str, default: &str, strength: Option<(&mut f64,&mut Option<u32>)>) -> bool {
    let caption = ui.label(label);
    let automatic = catalog[default]
        .as_str()
        .filter(|s| !s.is_empty())
        .map_or(if strength.is_some() { "None" } else { "Automatic" }.to_owned(), |name| format!("Automatic · {}", name.rsplit('/').next().unwrap_or(name)));
    let mut browse = false;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt(("genstudio-component", key))
            .width(if strength.is_some() { 164.0 } else { 302.0 })
            .truncate()
            .selected_text(if value.is_empty() { automatic.clone() } else { value.replace('\\', "/").rsplit('/').next().unwrap_or(value).to_owned() })
            .show_ui(ui, |ui| {
                ui.selectable_value(value, String::new(), automatic);
                if let Some(items) = catalog[key].as_array() {
                    for item in items {
                        if let Some(name) = item["value"].as_str() {
                            ui.selectable_value(value, name.to_owned(), name);
                        }
                    }
                }
            })
            .response
            .labelled_by(caption.id)
            .on_hover_text(value.as_str());
        if let Some((strength,steps)) = strength {
            ui.add_sized([60.0, 24.0], egui::DragValue::new(strength).speed(0.05).range(-20.0..=20.0).min_decimals(2).max_decimals(2))
                .accessible_name("Constant LoRA strength")
                .on_hover_text("LoRA strength — double-click to type");
            let steps_caption = ui.label("Steps");
            let mut count=steps.unwrap_or(0);
            if ui.add_sized([42.0,24.0],egui::DragValue::new(&mut count).range(0..=200).speed(0.1)
                .custom_formatter(|n,_|if n==0.0 {String::new()}else{format!("{n:.0}")})
                .custom_parser(|s|if s.trim().is_empty(){Some(0.0)}else{s.parse().ok()}))
                .labelled_by(steps_caption.id)
                .on_hover_text("Generation steps. Empty uses the preset default; ComfyUI workflows can use GenGate Edit Steps.").changed() {
                *steps=(count>0).then_some(count);
            }
        }
        browse = ui.button("Browse…").clicked();
    });
    ui.end_row();
    browse
}
fn engine_label(engine: Engine) -> &'static str {
    match engine { Engine::Direct => "Direct", Engine::ComfyPython => "ComfyUI", Engine::ComfyGate => "ComfyUI Gate" }
}
fn engine_help(engine: Engine) -> &'static str {
    match engine {
        Engine::Direct => "The built-in engine runs GenGate presets locally.",
        Engine::ComfyPython => "Run GenGate presets through your ComfyUI Python without starting a server.",
        Engine::ComfyGate => "In Active mode, Studio uses the workflow currently open in ComfyUI on every run. File mode uses the chosen workflow file. Set models and sampling in ComfyUI.",
    }
}
fn engine_tooltip(row: &egui::Response, help: &str) {
    row.describe_for_accessibility(help);
    if row.hovered() {
        egui::Tooltip::for_widget(row).show(|ui| {
            ui.set_max_width(ui.spacing().tooltip_width);
            ui.label(help);
        });
    }
}
fn tool_row(ui: &mut egui::Ui, label: &str, id: &str, engine: &mut Option<Engine>, default: Engine, path: &mut String, source: Option<&mut String>, mut cloud: Option<&mut Option<photocraft_engine::genstudio::CloudProvider>>) -> bool {
    let mut browse = false;
    let caption = ui.label(label);
    ui.horizontal(|ui| {
        let effective = engine.unwrap_or(default);
        let provider = cloud.as_deref().copied().flatten();
        let workflow_width = 410.0;
        ui.allocate_ui_with_layout(egui::vec2(workflow_width, 26.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_width(workflow_width);
            if provider.is_none() && effective == Engine::ComfyGate {
                let mut file = true;
                if let Some(source) = source {
                    egui::ComboBox::from_id_salt((id,"source")).width(64.0).selected_text(if source == "file" { "File" } else { "Active" }).show_ui(ui, |ui| {
                        ui.selectable_value(source, "active".into(), "Active");
                        ui.selectable_value(source, "file".into(), "File");
                    });
                    file = source == "file";
                }
                if file {
                    let width = (ui.available_width() - 84.0).max(60.0);
                    ui.add(egui::TextEdit::singleline(path).hint_text("workflow goes here").desired_width(width)).labelled_by(caption.id);
                    browse = ui.button("Browse\u{2026}").clicked();
                } else { ui.weak("Active ComfyUI workflow"); }
            }
        });
        egui::ComboBox::from_id_salt(("genstudio-tool-engine",id)).width(150.0)
            .selected_text(provider.map_or(engine_label(effective), |provider| provider.label()))
            .show_ui(ui, |ui| {
                for e in [Engine::Direct,Engine::ComfyPython,Engine::ComfyGate] {
                    let row = ui.selectable_label(provider.is_none() && effective == e, engine_label(e));
                    engine_tooltip(&row, engine_help(e));
                    if row.clicked() {
                        *engine = Some(e);
                        if let Some(cloud) = cloud.as_deref_mut() { *cloud = None; }
                    }
                }
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(cloud) = cloud {
                    use photocraft_engine::genstudio::CloudProvider;
                    for item in [CloudProvider::GptImage, CloudProvider::Google] {
                        let row = ui.selectable_value(cloud, Some(item), item.label());
                        engine_tooltip(&row, "Generate or edit through the cloud using your API key.");
                    }
                }
            }).response.labelled_by(caption.id);
    });
    ui.end_row();
    browse
}

#[cfg(not(target_arch = "wasm32"))]
fn cloud_connection(ui: &mut egui::Ui, provider: photocraft_engine::genstudio::CloudProvider, model: &mut String) {
    use std::sync::{Arc, Mutex};
    type Outcome = Arc<Mutex<Option<Result<(), String>>>>;
    let id = egui::Id::new(("gengate-cloud-credential", provider.label()));
    let mut field = ui.data_mut(|d| d.remove_temp::<String>(id).unwrap_or_default());
    let pending = ui.data(|d| d.get_temp::<Outcome>(id.with("pending")));
    if let Some(done) = pending.as_ref().and_then(|job|job.lock().ok()?.take()) {
        ui.data_mut(|d| {
            d.remove::<Outcome>(id.with("pending"));
            d.insert_temp(id.with("message"),done.err().unwrap_or_default());
            d.remove::<bool>(id.with("connected"));
        });
    }
    let connected = ui.data(|d|d.get_temp::<bool>(id.with("connected"))).unwrap_or_else(|| {
        let connected = photocraft_engine::genstudio_cloud::has_key(provider);
        ui.data_mut(|d|d.insert_temp(id.with("connected"),connected));
        connected
    });
    let caption = ui.label(provider.label());
    ui.horizontal(|ui| {
        ui.colored_label(if connected {egui::Color32::from_rgb(70, 180, 110)} else {ui.visuals().weak_text_color()}, "●")
            .on_hover_text(if connected {"API key verified"} else {"Disconnected"});
        ui.add(egui::TextEdit::singleline(&mut field).password(true).char_limit(4096).desired_width(140.0).hint_text("API key")).labelled_by(caption.id);
        ui.add(egui::TextEdit::singleline(model).desired_width(150.0).char_limit(100).hint_text(provider.default_model())).on_hover_text("Image model ID");
        let connect = ui.add_enabled(pending.is_none() && !field.trim().is_empty(), egui::Button::new("Connect")).clicked();
        let disconnect = ui.add_enabled(pending.is_none() && connected,egui::Button::new("Disconnect")).clicked();
        if connect || disconnect {
            let key = connect.then(||std::mem::take(&mut field));
            let result: Outcome = Arc::default();
            ui.data_mut(|d|d.insert_temp(id.with("pending"),Arc::clone(&result)));
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let response=photocraft_engine::genstudio_cloud::configure(provider,key);
                if let Ok(mut done)=result.lock() {*done=Some(response);}
                ctx.request_repaint();
            });
        }
        if pending.is_some() {ui.spinner();}
        if let Some(message)=ui.data(|d|d.get_temp::<String>(id.with("message"))).filter(|m|!m.is_empty()) {ui.small(message);}
    });
    ui.data_mut(|d|d.insert_temp(id,field));
    ui.end_row();
}

pub(crate) fn clear_cloud_key_fields(ctx: &egui::Context) {
    use photocraft_engine::genstudio::CloudProvider;
    ctx.data_mut(|d| {
        for provider in [CloudProvider::GptImage, CloudProvider::Google] {
            d.remove::<String>(egui::Id::new(("gengate-cloud-credential", provider.label())));
        }
    });
}
fn settings(facts: &mut PreferencesFacts, ui: &mut egui::Ui, draft: &mut Settings, state: &Value, busy: bool, view: &mut Value) -> Option<(&'static str, Value)> {
    let mut action = None;
    ui.add_enabled_ui(!busy, |ui| {
        let gate = draft.uses_engine(Engine::ComfyGate);
        egui::CollapsingHeader::new("Main Settings").default_open(true).show(ui, |ui| {
            egui::Grid::new("genstudio-connection").num_columns(2).spacing([16.0,8.0]).show(ui, |ui| {
                text(ui,"Server address",&mut draft.comfy_url);
                text(ui,"ComfyUI folder",&mut draft.comfy_dir);
                text(ui,"ComfyUI Python",&mut draft.comfy_python);
                if draft.uses_engine(Engine::Direct) {text(ui,"Direct Python",&mut draft.direct_python);}
                text(ui,"Runtime folder",&mut draft.runtime_root);
                let caption = ui.label("Models folder");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut draft.models_dir).desired_width(330.0)).labelled_by(caption.id);
                    if ui.button("Browse\u{2026}").clicked() { action = Some(("genstudio.models.browse",json!({}))); }
                });
                ui.end_row();
                #[cfg(not(target_arch = "wasm32"))]
                {
                    use photocraft_engine::genstudio::CloudProvider;
                    cloud_connection(ui, CloudProvider::GptImage, &mut draft.gpt_image_model);
                    cloud_connection(ui, CloudProvider::Google, &mut draft.google_image_model);
                }
            });
            if gate {
                let current = &facts.current;
                let applied = !draft.comfy_dir.trim().is_empty() && draft.comfy_dir == current.comfy_dir && draft.runtime_root == current.runtime_root;
                if ui.add_enabled(applied,egui::Button::new("Install / Update nodes")).on_hover_text("Install GenGate IN / OUT into this ComfyUI. Apply connection changes first; restart a running ComfyUI afterwards.").clicked() {action=Some(("genstudio.comfy.install",json!({})));}
            }
        });
        ui.strong("Tools");
        egui::Grid::new("genstudio-tool-workflows").num_columns(2).spacing([12.0,8.0]).show(ui, |ui| {
            let default = draft.engine;
            if tool_row(ui,"GenGate Studio","studioWorkflow",&mut draft.studio_engine,default,&mut draft.studio_workflow,Some(&mut draft.studio_workflow_source),Some(&mut draft.studio_cloud)) {
                action=Some(("genstudio.component.browse",json!({"component":"studioWorkflow"})));
            }
            for (label,id,engine,path) in [("Ai Fill","fillWorkflow",&mut draft.fill_engine,&mut draft.fill_workflow),("AI Remove Brush","removeWorkflow",&mut draft.remove_engine,&mut draft.remove_workflow)] {
                if tool_row(ui,label,id,engine,default,path,None,None) {action=Some(("genstudio.component.browse",json!({"component":id})));}
            }
        });
        egui::Grid::new("genstudio-model-engine").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            if draft.uses_presets() {
                let caption = ui.label("Preset");
                let selected = draft.user_presets.get(&draft.selected_preset).map(|p|p.name.as_str())
                    .or_else(||photocraft_engine::genstudio::model_spec(&draft.model).map(|m|m.label)).unwrap_or("Choose preset");
                egui::ComboBox::from_id_salt("genstudio-model").width(410.0)
                    .selected_text(selected.to_owned()).show_ui(ui, |ui| {
                        for model in photocraft_engine::genstudio::MODELS {
                            if ui.selectable_label(draft.selected_preset.is_empty() && draft.model==model.id,model.label).clicked() {
                                draft.model=model.id.into();draft.selected_preset.clear();
                            }
                        }
                        for (id, preset) in &draft.user_presets {
                            if ui.selectable_label(draft.selected_preset==*id,&preset.name).clicked() {
                                draft.model=preset.family.clone();draft.selected_preset=id.clone();
                            }
                        }
                    }).response.labelled_by(caption.id);
                ui.end_row();
                draft.components_mut();
            }
            for engine in [Engine::Direct, Engine::ComfyPython, Engine::ComfyGate] {
                if !draft.uses_engine(engine) { continue; }
                let caption = ui.label(format!("{} automatic start", engine_label(engine)));
                let policy = draft.startup_mut_for(engine);
                egui::ComboBox::from_id_salt(("genstudio-startup", engine_label(engine))).width(410.0).selected_text(match policy {
                    Startup::Off => "Off", Startup::AppStart => "When PhotoCraft starts", Startup::FirstRequest => "On first AI request",
                }).show_ui(ui, |ui| {
                    ui.selectable_value(policy,Startup::Off,"Off");
                    ui.selectable_value(policy,Startup::AppStart,"When PhotoCraft starts");
                    ui.selectable_value(policy,Startup::FirstRequest,"On first AI request");
                }).response.labelled_by(caption.id);
                ui.end_row();
            }
        });
        let response = egui::CollapsingHeader::new("Advanced").id_salt("genstudio-advanced-section").open(Some(facts.advanced_open)).show(ui, |ui| {
            if draft.uses_presets() {
                let catalog = &state["models"];
                let flux = draft.model == "flux-3-image-klein";
                let parts = draft.components_mut();
                egui::Grid::new("genstudio-components").num_columns(2).spacing([16.0,8.0]).show(ui, |ui| {
                    for (label,value,key,default,field) in [("Model",&mut parts.model_file,"diffusionModels","defaultModel","modelFile"),("Text encoder",&mut parts.text_encoder,"textEncoders","defaultTextEncoder","textEncoder")] {
                        if component(ui,label,value,catalog,key,default,None) {action=Some(("genstudio.component.browse",json!({"component":field})));}
                    }
                    if flux && component(ui,"Prompt upsampler",&mut parts.prompt_upsampler,catalog,"promptUpsamplers","defaultPromptUpsampler",None) {action=Some(("genstudio.component.browse",json!({"component":"promptUpsampler"})));}
                    if component(ui,"VAE",&mut parts.vae,catalog,"vaes","defaultVae",None) {action=Some(("genstudio.component.browse",json!({"component":"vae"})));}
                    if component(ui,"Constant LoRA",&mut parts.constant_lora,&Value::Null,"constantLora","",Some((&mut parts.constant_lora_strength,&mut parts.constant_lora_steps))) {action=Some(("genstudio.component.browse",json!({"component":"constantLora"})));}
                });
                ui.small("Preset components apply to Direct and ComfyUI. Constant LoRA applies to Ai Fill and Remove Brush on those engines.");
                let id = egui::Id::new("gengate-new-preset-name");
                let mut name = ui.data_mut(|d|d.remove_temp::<String>(id).unwrap_or_default());
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut name).hint_text("Preset name").desired_width(160.0).char_limit(96));
                    if ui.add_enabled(!name.trim().is_empty(),egui::Button::new("Save as Preset")).clicked() {
                        let error=draft.save_preset(&name).err().unwrap_or_default();
                        if error.is_empty() {name.clear();}
                        ui.data_mut(|d|d.insert_temp(id.with("error"),error));
                    }
                    if !draft.selected_preset.is_empty() && ui.button("Delete Preset").clicked() {
                        draft.user_presets.remove(&std::mem::take(&mut draft.selected_preset));
                    }
                });
                if let Some(error)=ui.data(|d|d.get_temp::<String>(id.with("error"))).filter(|v|!v.is_empty()) {ui.small(error);}
                ui.data_mut(|d|d.insert_temp(id,name));
                if catalog["pending"] == true {ui.small("Finding model components?");}
                if let Some(message) = catalog["message"].as_str() {ui.small(message);}
                ui.add_space(8.0);
            }
        });
        if response.header_response.clicked() {facts.advanced_open = !facts.advanced_open;}
    });
    crate::widgets::checkbox(ui, &mut draft.reduce_edit_resolution, "Reduce AI fill resolution (up to 2\u{00d7})")
        .on_hover_text("Keep crops up to 768 px at full resolution. Larger fills and Remove Tool crops reduce progressively, up to 2×. Off preserves the original pixel size.");
    let mut progress = view["progress"].as_bool().unwrap_or(!facts.hide_progress);
    if crate::widgets::checkbox(ui, &mut progress, "Show progress bars under masks").changed() {
        view["progress"] = json!(progress);
    }
    let mut bar = view["bar"].as_bool().unwrap_or(!facts.hide_bar);
    if crate::widgets::checkbox(ui, &mut bar, "Show floating AI prompt bar").changed() {
        view["bar"] = json!(bar);
    }
    let mut current = facts.current.clone();
    current.components_mut();
    let changed = *draft != current;
    ui.horizontal(|ui| {
        for (label, id, enabled) in
            [("Start", "genstudio.engine.start", !changed), ("Stop", "genstudio.engine.stop", !changed), ("Refresh", "genstudio.engine.refresh", !changed)]
        {
            if ui.add_enabled(!busy && enabled, egui::Button::new(label)).clicked() {
                action = Some((id, json!({})));
            }
        }
    });
    action
}

#[derive(Clone)]
pub struct PreferencesFacts {
    pub current: Settings,
    pub state: Value,
    pub busy: bool,
    pub advanced_open: bool,
    pub hide_progress: bool,
    pub hide_bar: bool,
    pub updates_available: bool,
}

/// JSON nulls represent absent optional fields in the hosted TOML document.
pub fn strip_nulls(value:&mut Value) {
    match value {
        Value::Object(object) => {object.retain(|_,value|!value.is_null());for value in object.values_mut() {strip_nulls(value);}}
        Value::Array(values) => {for value in values {strip_nulls(value);}}
        _ => {}
    }
}
impl PreferencesFacts {
    pub fn of(app: &PhotocraftApp) -> Self {
        let state = photocraft_engine::genstudio::snapshot(&app.session);
        let busy = state["pending"] == true || photocraft_engine::genstudio_queue::has_pending(&app.session)
            || app.session.jobs().iter().any(|j| j.state == "running" && j.command.starts_with("genstudio."));
        Self { current:app.session.prefs().gen_studio.clone(),state,busy,
            advanced_open:app.ui.gen_studio.advanced_open,hide_progress:app.ui.gen_studio.hide_fill_progress,
            hide_bar:app.ui.gen_studio.hide_ai_bar,updates_available:app.session.gen_studio.updates.check.is_some() }
    }
}
pub fn preferences(app: &mut PhotocraftApp, ui: &mut egui::Ui, obj: &mut serde_json::Map<String,Value>, view: &mut Value) {
    let draft = serde_json::from_value::<Settings>(Value::Object(obj.clone())).unwrap_or_else(|_| app.session.prefs().gen_studio.clone());
    if draft.uses_presets() { photocraft_engine::genstudio::discover(&app.session,draft); }
    let mut facts=PreferencesFacts::of(app);
    let action=preferences_fields(&mut facts,ui,obj,view);
    app.ui.gen_studio.advanced_open=facts.advanced_open;
    if let Some((id,p))=action {
        if id=="gengate.update.check" {let _=crate::gengate_updates_ui::check(app,&p);}
        else if let Err(e)=crate::menus::invoke(app,ui.ctx(),id,p) {crate::notices::error(app,e);}
    }
}
pub fn preferences_fields(facts: &mut PreferencesFacts, ui: &mut egui::Ui, obj: &mut serde_json::Map<String, Value>, view: &mut Value) -> Option<(&'static str, Value)> {
    let check_updates = ui.horizontal(|ui| {
        ui.small(format!("GenGate {}",photocraft_engine::gengate_updates::VERSION));
        ui.add_enabled(facts.updates_available,egui::Button::new("Check for updates\u{2026}")).clicked()
    }).inner;
    if check_updates { return Some(("gengate.update.check",json!({}))); }
    let mut draft = serde_json::from_value::<Settings>(Value::Object(obj.clone())).unwrap_or_else(|_| facts.current.clone());
    draft.studio_engine.get_or_insert(draft.engine);
    draft.fill_engine.get_or_insert(draft.engine);
    draft.remove_engine.get_or_insert(draft.engine);
    draft.components_mut();
    let state = facts.state.clone();
    let busy = facts.busy;
    if !view.is_object() { *view = json!({"progress":!facts.hide_progress,"bar":!facts.hide_bar}); }
    let action = settings(facts, ui, &mut draft, &state, busy, view);
    ui.add_space(12.0);
    ui.separator();
    ui.strong("Segmentation");
    ui.small("Independent Selection Engine");
    crate::widgets::checkbox(ui, &mut draft.segmentation.enabled, "Enable AI segmentation");
    ui.add_enabled_ui(draft.segmentation.enabled, |ui| {
        egui::Grid::new("gengate-segmentation-settings").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            let caption = ui.label("Detector");
            egui::ComboBox::from_id_salt("gengate-detector")
                .width(300.0)
                .selected_text(format!(
                    "YOLO-World v2 {}",
                    if draft.segmentation.detector == "yolov8m-worldv2" {
                        "M"
                    } else if draft.segmentation.detector == "yolov8l-worldv2" {
                        "L"
                    } else {
                        "S"
                    }
                ))
                .show_ui(ui, |ui| {
                    for (id, label) in [("yolov8s-worldv2", "YOLO-World v2 S"), ("yolov8m-worldv2", "YOLO-World v2 M"), ("yolov8l-worldv2", "YOLO-World v2 L")]
                    {
                        ui.selectable_value(&mut draft.segmentation.detector, id.into(), label);
                    }
                }).response.labelled_by(caption.id);
            ui.end_row();
            let caption = ui.label("Segmenter");
            egui::ComboBox::from_id_salt("gengate-segmenter").width(300.0).selected_text("SAM3").show_ui(ui, |ui| {
                ui.selectable_value(&mut draft.segmentation.segmenter, "sam3".into(), "SAM3");
            }).response.labelled_by(caption.id);
            ui.end_row();
            text(ui, "CUDA Python (optional)", &mut draft.segmentation.python);
        });
        ui.small("Defaults download automatically when enabled (about 3.5 GB). Existing files are reused.");
        ui.small("Leave Python empty to reuse your Direct / ComfyUI Python. ComfyUI itself is never started.");
    });
    if let Ok(Value::Object(values)) = serde_json::to_value(draft) {
        *obj = values;
    }
    ui.add_space(8.0);
    ui.small(idle_message(&state));
    action
}

pub fn preferences_view(app: &PhotocraftApp) -> Value {
    json!({"progress":!app.ui.gen_studio.hide_fill_progress,"bar":!app.ui.gen_studio.hide_ai_bar})
}
pub fn confirm_preferences(app: &mut PhotocraftApp, f: &serde_json::Map<String, Value>) -> Result<Value, String> {
    let values = f.get("values").cloned().unwrap_or(Value::Null);
    let studio = values.get("genStudio").map(|v| serde_json::from_value::<Settings>(v.clone()).map_err(|e| e.to_string())).transpose()?;
    apply_confirmed_preferences(app, studio, f.get("__genstudioView"), json!({"path":"","value":values}))
}
pub fn apply_confirmed_preferences(app: &mut PhotocraftApp, studio: Option<Settings>, view: Option<&Value>, request: Value) -> Result<Value, String> {
    if let Some(studio) = &studio {
        studio.validate()?;
    }
    let changed = studio.as_ref().is_some_and(|v| {
        let mut previous = app.session.prefs().gen_studio.clone();
        previous.segmentation = v.segmentation.clone();
        *v != previous
    });
    let prepare_segmentation = studio.as_ref().is_some_and(|v| {
        v.segmentation.enabled && (v.segmentation != app.session.prefs().gen_studio.segmentation || v.models_dir != app.session.prefs().gen_studio.models_dir)
    });
    let state = photocraft_engine::genstudio::snapshot(&app.session);
    if changed
        && (state["pending"] == true
            || app.session.jobs().iter().any(|j| j.state == "running" && j.command.starts_with("genstudio."))
            || photocraft_engine::genstudio_queue::has_pending(&app.session))
    {
        return Err("Wait for AI requests to finish before changing the engine".into());
    }
    let result = app.run("prefs.set", request)?;
    if let Some(view) = view {
        if let Some(v) = view["progress"].as_bool() {
            app.ui.gen_studio.hide_fill_progress = !v;
        }
        if let Some(v) = view["bar"].as_bool() {
            app.ui.gen_studio.hide_ai_bar = !v;
        }
    }
    if changed && let Some(studio) = studio {
        app.run("genstudio.engine.configure", serde_json::to_value(studio).map_err(|e| e.to_string())?)?;
    }
    if prepare_segmentation {
        app.run("gengate.segmentation.prepare", json!({}))?;
    }
    Ok(result)
}

fn idle_message(state: &Value) -> &str {
    let studio = &state["status"]["tools"]["studio"];
    if studio.is_object() { return studio["message"].as_str().unwrap_or("Engine not running"); }
    if state["status"]["ready"] == true {
        state["status"]["message"].as_str().filter(|s| !s.is_empty() && *s != "Ready").unwrap_or_else(|| {
            if state["status"]["engine"] == "direct" { "Direct service running · model load status unavailable" }
            else { "ComfyUI connected" }
        })
    } else if state["status"]["state"] == "stopped" {
        "Engine not running"
    } else {
        state["status"]["message"].as_str().unwrap_or("Checking engine…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn service_readiness_does_not_claim_that_the_direct_model_is_loaded() {
        assert_eq!(idle_message(&json!({"status":{"ready":true,"engine":"direct","message":"Ready"}})), "Direct service running · model load status unavailable");
        let message = "Direct service running · model loads on first generation";
        assert_eq!(idle_message(&json!({"status":{"ready":true,"engine":"direct","message":message,"modelState":"unloaded"}})), message);
        assert_eq!(idle_message(&json!({"status":{"ready":true,"engine":"comfy","message":"Ready"}})), "ComfyUI connected");
    }
    #[test]
    fn gate_hides_preset_components_until_a_tool_uses_a_preset_engine() {
        use egui_kittest::kittest::Queryable;
        let mut app=PhotocraftApp::new(photocraft_engine::Session::new(),crate::Services::default());
        app.session.edit_prefs(|p|p.gen_studio.engine=Engine::ComfyGate);
        let mut ready=false;
        let mut h=egui_kittest::Harness::builder().with_size(egui::vec2(1400.0,1800.0)).build_ui_state(move|ui,app:&mut PhotocraftApp|{
            if !ready {PhotocraftApp::setup_context(ui.ctx(),crate::theme::ThemeKind::Studio);ready=true;return;}
            let mut draft=app.session.prefs().gen_studio.clone();
            let _=settings(&mut PreferencesFacts::of(app),ui,&mut draft,&json!({"models":{}}),false,&mut json!({}));
        },app);
        h.run_steps(6);
        assert!(h.query_all_by_label("Ai Fill").next().is_none());
        assert!(h.query_all_by_label("Preset").next().is_none());
        h.state_mut().ui.gen_studio.advanced_open=true;h.run_steps(30);
        assert!(h.query_all_by_label("Ai Fill").next().is_some());
        assert!(h.query_all_by_label("AI Remove Brush").next().is_some());
        assert!(h.query_all_by_label("GenGate Studio").next().is_some());
        for label in ["Preset","Model","Text encoder","VAE","Constant LoRA"] {assert!(h.query_all_by_label(label).next().is_none(),"{label} must be hidden in Gate");}
        h.state_mut().session.edit_prefs(|p|p.gen_studio.fill_engine=Some(Engine::ComfyPython));h.run_steps(6);
        for label in ["Preset","Model","Text encoder","VAE","Constant LoRA"] {assert!(h.query_all_by_label(label).next().is_some(),"{label} must be available for a preset tool");}
        h.state_mut().session.edit_prefs(|p|p.gen_studio.fill_engine=None);h.run_steps(6);
        assert!(h.query_all_by_label("Preset").next().is_none());
        h.state_mut().session.edit_prefs(|p|{p.gen_studio.engine=Engine::Direct;p.gen_studio.fill_engine=Some(Engine::ComfyGate);});h.run_steps(6);
        assert!(h.query_all_by_label("Ai Fill").next().is_some());
        assert!(h.query_all_by_label("Constant LoRA").next().is_some());
    }
    #[test]
    fn startup_status_is_visible_with_settings_collapsed_without_a_model_process() {
        use egui_kittest::kittest::Queryable;
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.ui.gen_studio.open = true;
        app.ui.gen_studio.settings_open = false;
        app.ui.gen_studio.initialized = true;
        {
            let mut state = app.session.gen_studio.state.lock().unwrap();
            state.busy = true;
            state.value = json!({"state":"starting","message":"Starting the local AI engine. This may take a moment."});
        }
        let mut harness = egui_kittest::Harness::builder().with_size(egui::vec2(1000.0, 800.0)).build_ui_state(
            |ui, app: &mut PhotocraftApp| {
                if ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                    show(app, ui.ctx());
                }
            },
            app,
        );
        PhotocraftApp::setup_context(&harness.ctx, crate::theme::ThemeKind::Studio);
        harness.run_steps(5);
        assert!(harness.get_by_label("Starting the AI engine…").rect().is_positive());
        assert!(!harness.state().ui.gen_studio.settings_open);
        assert!(!harness.state().ui.gen_studio.advanced_open);
        assert_eq!(harness.state().ui.notices.len(), 1, "startup notice is nonblocking and not repeated every frame");
        harness.run_steps(40);
        let window = harness.ctx.memory(|m| m.area_rect(egui::Id::new("genstudio-workspace"))).unwrap();
        assert!(window.height() < 720.0, "the footer must not grow the window every frame: {window:?}");
        assert!(!harness.state().ui.gen_studio.settings_open);
    }

    #[test]
    fn resizing_studio_expands_canvas_and_prompt_without_footer_drift() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.ui.gen_studio.initialized = true;
        app.ui.gen_studio.open = true;
        let mut ready = false;
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1600.0, 1100.0)).build_ui_state(
            move |ui, app: &mut PhotocraftApp| {
                if !ready {
                    PhotocraftApp::setup_context(ui.ctx(), crate::theme::ThemeKind::Studio);
                    ready = true;
                    return;
                }
                show(app, ui.ctx());
            },
            app,
        );
        h.run_steps(10);
        let before = h.state().studio.info.clone();
        let window = h.ctx.memory(|m| m.area_rect(egui::Id::new("genstudio-workspace"))).unwrap();
        let at = window.right_bottom() - egui::vec2(2.0, 2.0);
        h.hover_at(at);
        h.run_steps(1);
        h.drag_at(at);
        h.run_steps(1);
        let to = at + egui::vec2(230.0, 170.0);
        h.event(egui::Event::PointerMoved(to));
        h.run_steps(3);
        h.drop_at(to);
        h.run_steps(10);
        let after = &h.state().studio.info;
        assert!(after["slots"][0]["rect"][2].as_f64().unwrap() > before["slots"][0]["rect"][2].as_f64().unwrap() + 50.0, "{before} -> {after}");
        assert!(after["promptRect"][3].as_f64().unwrap() > before["promptRect"][3].as_f64().unwrap() + 80.0, "{before} -> {after}");
        let size = h.ctx.memory(|m| m.area_rect(egui::Id::new("genstudio-workspace"))).unwrap().size();
        h.run_steps(50);
        let settled = h.ctx.memory(|m| m.area_rect(egui::Id::new("genstudio-workspace"))).unwrap().size();
        assert!((size - settled).length() < 2.0, "window must stay at the requested size");
    }

    #[test]
    fn preferences_apply_saves_new_component_maps() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        let root = std::env::temp_dir()
            .join(format!("gengate-uninstalled-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        assert!(!root.exists(), "the test must never use an installed runtime");
        let mut settings = app.session.prefs().gen_studio.clone();
        settings.runtime_root = root.to_string_lossy().into_owned();
        settings.segmentation.enabled = false;
        settings.model = "qwen-image-2.1-turbo".into();
        settings.components_mut().constant_lora = "loras/qwen-edit.safetensors".into();
        settings.components_mut().constant_lora_strength = 0.65;
        settings.model = "flux-3-image-klein".into();
        settings.components_mut().prompt_upsampler = "text_encoders/custom-upsampler.safetensors".into();
        let id = crate::prefs_ui::open_preferences(&mut app, "genStudio");
        app.ui.dialog_mut(id).unwrap().fields["values"]["genStudio"] = serde_json::to_value(&settings).unwrap();
        crate::prefs_ui::apply(&mut app, id).unwrap();
        assert_eq!(app.session.prefs().gen_studio, settings);
        let fields = &app.ui.dialog_mut(id).unwrap().fields;
        assert_eq!(fields["values"]["genStudio"], serde_json::to_value(settings).unwrap());
    }

    #[test]
    fn preferences_contains_studio_and_apply_cancel_are_transactional() {
        use egui_kittest::kittest::Queryable;
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.ui.gen_studio.initialized = true;
        app.session.edit_prefs(|p|p.gen_studio.engine=Engine::Direct);
        let id = crate::prefs_ui::open_preferences(&mut app, "genStudio");
        let mut ready = false;
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 900.0)).build_ui_state(
            move |ui, app: &mut PhotocraftApp| {
                if !ready {
                    PhotocraftApp::setup_context(ui.ctx(), crate::theme::ThemeKind::Studio);
                    ready = true;
                    return;
                }
                crate::dialogs::show(app, ui.ctx());
            },
            app,
        );
        h.run_steps(6);
        assert!(h.get_by_label("Preset").rect().is_positive());
        assert!(h.get_by_label("Engine").rect().is_positive());
        assert!(h.query_by_label("Text encoder").is_none(), "Advanced starts collapsed");
        assert!(!h.state().ui.gen_studio.open);
        let before = h.state().session.prefs().gen_studio.clone();
        {
            let draft = h.state_mut().ui.dialog_mut(id).unwrap();
            draft.fields["values"]["genStudio"]["modelsDir"] = json!("D:/A different models folder");
            draft.fields.insert("genStudio.uiView".into(), json!({"progress":false,"bar":false}));
        }
        assert_eq!(h.state().session.prefs().gen_studio, before);
        assert!(!h.state().ui.gen_studio.hide_ai_bar);
        let fields = h.state().ui.dialogs.iter().find(|d| d.id == id).unwrap().fields.clone();
        assert!(crate::prefs_ui::preferences_changed(h.state(), &fields));
        // Display-only Apply does not configure or launch a worker.
        h.state_mut().ui.dialog_mut(id).unwrap().fields["values"]["genStudio"] = serde_json::to_value(before).unwrap();
        crate::prefs_ui::apply(h.state_mut(), id).unwrap();
        assert!(h.state().ui.gen_studio.hide_ai_bar && h.state().ui.gen_studio.hide_fill_progress);
        let fields = &h.state().ui.dialogs.iter().find(|d| d.id == id).unwrap().fields;
        assert!(!crate::prefs_ui::preferences_changed(h.state(), fields));
        h.state_mut().ui.dialogs.clear();
        assert!(h.state().ui.gen_studio.hide_ai_bar);
    }

    #[test]
    fn ai_fill_progress_setting_is_immediate_persistent_and_validated() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        assert!(!app.ui.gen_studio.hide_fill_progress);
        let ctx = egui::Context::default();
        crate::menus::invoke(&mut app, &ctx, "genstudio.progress.set", json!({"enabled":false})).unwrap();
        let saved = serde_json::to_value(&app.ui.gen_studio).unwrap();
        let restored: State = serde_json::from_value(saved).unwrap();
        assert!(restored.hide_fill_progress);
        assert!(crate::menus::invoke(&mut app, &ctx, "genstudio.progress.set", json!({"enabled":"yes"})).is_err());
        crate::menus::invoke(&mut app, &ctx, "genstudio.progress.set", json!({"enabled":true})).unwrap();
        assert!(!app.ui.gen_studio.hide_fill_progress);
    }
    #[test]
    fn qwen_checkbox_preserves_the_other_remove_options_and_reset() {
        use crate::state::Tool;
        use egui_kittest::kittest::Queryable;
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        app.run("file.new", json!({"width":100,"height":60})).unwrap();
        app.ui.tool = Tool::Remove;
        app.ui.tool_options.remove_new_layer = true;
        app.ui.tool_options.sample_all_layers = true;
        let mut harness = egui_kittest::Harness::builder().with_size(egui::vec2(1500.0, 60.0)).build_ui_state(
            |ui, app: &mut PhotocraftApp| {
                if ui.ctx().fonts(|f| f.families().contains(&egui::FontFamily::Name("medium".into()))) {
                    crate::panels::options_bar(app, ui);
                }
            },
            app,
        );
        PhotocraftApp::setup_context(&harness.ctx, crate::theme::ThemeKind::Studio);
        harness.run_steps(4);
        for label in ["Ai Fill", "Sample All Layers", "Create a new layer", "Remove after each stroke"] {
            assert!(harness.get_by_label(label).rect().is_positive(), "{label} stays accessible");
        }
        assert!(harness.get_by_label("Ai Fill").rect().left() > harness.get_by_label("Remove after each stroke").rect().right());
        let at = harness.get_by_label("Ai Fill").rect().center();
        harness.hover_at(at);
        harness.run();
        harness.drag_at(at);
        harness.run();
        harness.drop_at(at);
        harness.run_steps(2);
        let options = &harness.state().ui.tool_options;
        assert!(options.remove_ai_fill && options.remove_new_layer && options.sample_all_layers && options.remove_after_each_stroke);
        let mut reset = options.clone();
        crate::tool_reset::reset_options(&mut reset, Tool::Remove);
        assert!(!reset.remove_ai_fill && !reset.remove_new_layer && !reset.sample_all_layers && reset.remove_after_each_stroke);
        let saved = serde_json::to_value(options).unwrap();
        let restored: crate::state::ToolOptions = serde_json::from_value(saved).unwrap();
        assert!(restored.remove_ai_fill);
        let migrated: crate::state::ToolOptions = serde_json::from_value(json!({"remove_use_qwen":true})).unwrap();
        assert!(migrated.remove_ai_fill, "the model-specific preference migrates to Ai Fill");
    }

    #[test]
    fn qwen_remove_waits_for_release_or_for_batch_commit_and_does_not_open_a_window() {
        use crate::canvas::{ToolEvent, tool_event};
        use crate::state::Tool;
        for batch in [false, true] {
            let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
            app.run("file.new", json!({"width":300,"height":200})).unwrap();
            // Invalid runtime guarantees this UI-only test cannot start any engine.
            app.run("prefs.set", json!({"path":"genStudio.runtimeRoot","value":""})).unwrap();
            app.ui.tool = Tool::Remove;
            app.ui.tool_options.remove_ai_fill = true;
            app.ui.tool_options.remove_after_each_stroke = !batch;
            let before = app.session.active().unwrap().doc.clone();
            let modifiers = egui::Modifiers::NONE;
            tool_event(&mut app, ToolEvent::Down { x: 150.0, y: 100.0, pressure: 1.0 }, modifiers);
            tool_event(&mut app, ToolEvent::Move { x: 150.0, y: 120.0, pressure: 1.0 }, modifiers);
            assert!(!app.ui.status_error, "there is no request while drawing");
            tool_event(&mut app, ToolEvent::Up { x: 150.0, y: 120.0 }, modifiers);
            if batch {
                assert!(!app.ui.status_error && app.remove_pending.len() == 1);
                assert!(crate::retouch_ui::remove_pending_commit(&mut app));
                assert!(app.remove_pending.is_empty());
            }
            assert!(app.ui.status_error, "the Qwen command reaches runtime validation");
            assert!(std::sync::Arc::ptr_eq(&before, &app.session.active().unwrap().doc));
            assert!(!app.ui.gen_studio.open);
        }
    }
    #[test]
    fn suite_opens_without_a_document_or_starting_inference() {
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services::default());
        let ctx = egui::Context::default();
        assert!(crate::menus::is_enabled(&app, "genstudio.open"));
        crate::menus::invoke(&mut app, &ctx, "genstudio.open", json!({})).unwrap();
        assert!(app.ui.gen_studio.open);
        let items = crate::menus::menu_items(&app);
        let item = items.iter().find(|i| i.id == "genstudio.open").unwrap();
        let native = items.iter().find(|i| i.id == "plugin.install").unwrap();
        assert_eq!(item.path, native.path);
        crate::menus::invoke(&mut app, &ctx, "genstudio.open", json!({"open":false})).unwrap();
        crate::menus::invoke(&mut app, &ctx, "genstudio.settings.open", json!({})).unwrap();
        assert!(!app.ui.gen_studio.open);
        assert!(app.ui.dialogs.iter().any(|d| d.fields["section"] == "genStudio"));
        let item = crate::menus::menu_items(&app).into_iter().find(|i| i.id == "genstudio.settings.open").unwrap();
        assert!(item.path.is_empty());
        assert_eq!(app.run("genstudio.engine.status", json!({})).unwrap()["pending"], false);
    }
    #[test]
    fn folder_picker_changes_draft_without_applying_or_starting_engine() {
        use crate::file_dialog::{self, FileDialogAnswer, FileDialogRequest};
        let (dialog, asked) = file_dialog::fake(vec![Some(FileDialogAnswer::FolderTo("D:/Shared Models".into()))]);
        let mut app = PhotocraftApp::new(photocraft_engine::Session::new(), crate::Services { file_dialog: Some(dialog), ..Default::default() });
        let before = app.session.prefs().gen_studio.clone();
        let ctx = egui::Context::default();
        crate::menus::invoke(&mut app, &ctx, "genstudio.open", json!({})).unwrap();
        crate::menus::invoke(&mut app, &ctx, "genstudio.models.browse", json!({})).unwrap();
        app.poll_file_dialog(&ctx, None);
        app.poll_file_dialog(&ctx, None);
        assert!(matches!(asked.borrow().first(), Some(FileDialogRequest::Folder { .. })));
        assert_eq!(
            app.ui.dialogs.iter().find(|d| crate::prefs_ui::is_preferences(&d.fields)).unwrap().fields["values"]["genStudio"]["modelsDir"],
            "D:/Shared Models"
        );
        assert_eq!(app.session.prefs().gen_studio, before);
        assert!(!photocraft_engine::genstudio::snapshot(&app.session)["pending"].as_bool().unwrap());
    }
}
