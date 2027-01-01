//! Local GenGate engine commands. Inference runs outside the editor process.
use crate::{EngineError, Result, Session, commands::CommandSpec};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy)]
pub struct ModelSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub reference_limit: usize,
    pub zero_based: bool,
}
impl ModelSpec {
    pub fn chip(self, ordinal: usize) -> String {
        if self.id == "fibo-2-edit-turbo" { format!("<image_{ordinal}>") }
        else if self.zero_based { format!("<ref_image_{}>", ordinal.saturating_sub(1)) } else { format!("[Image {ordinal}]") }
    }
    pub fn reference(self, ordinal: usize) -> String {
        if self.zero_based || self.id == "fibo-2-edit-turbo" { self.chip(ordinal) } else { format!("image {ordinal}") }
    }
}
pub const MODELS: [ModelSpec; 4] = [
    ModelSpec { id: "qwen-image-2.1-turbo", label: "Qwen Image 2.1", reference_limit: 10, zero_based: false },
    ModelSpec { id: "flux-3-image-klein", label: "FLUX 3", reference_limit: 10, zero_based: true },
    ModelSpec { id: "fibo-2-edit-turbo", label: "FIBO 2.0 Edit Turbo", reference_limit: 4, zero_based: false },
    ModelSpec { id: "ideogram-4.6-dev-int8", label: "Ideogram 4.6 Dev INT8", reference_limit: 10, zero_based: false },
];
pub fn model_spec(id: &str) -> Option<ModelSpec> {
    MODELS.into_iter().find(|m| m.id == id)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Engine {
    #[default]
    #[serde(rename = "comfy")]
    ComfyGate,
    #[serde(rename = "comfyPython")]
    ComfyPython,
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CloudProvider { GptImage, Google }
impl CloudProvider {
    pub fn label(self) -> &'static str { match self { Self::GptImage => "GPT Image", Self::Google => "Google" } }
    pub fn default_model(self) -> &'static str { match self { Self::GptImage => "gpt-image-2.5-flare", Self::Google => "gemini-nano-banana-2.1" } }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Startup {
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "appStart")]
    AppStart,
    #[default]
    #[serde(rename = "firstRequest")]
    FirstRequest,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct PresetComponents {
    pub model_file: String,
    pub text_encoder: String,
    pub prompt_upsampler: String,
    pub vae: String,
    pub constant_lora: String,
    pub constant_lora_strength: f64,
    pub constant_lora_steps: Option<u32>,
}
impl Default for PresetComponents {
    fn default() -> Self {
        Self {
            model_file: String::new(),
            text_encoder: String::new(),
            prompt_upsampler: String::new(),
            vae: String::new(),
            constant_lora: String::new(),
            constant_lora_strength: 1.0,
            constant_lora_steps: None,
        }
    }
}
impl PresetComponents {
    pub fn validate(&self) -> std::result::Result<(), String> {
        if self.constant_lora_steps.is_some_and(|n| !(1..=200).contains(&n)) { return Err("Edit steps must be empty or between 1 and 200".into()); }
        for value in [&self.model_file, &self.text_encoder, &self.prompt_upsampler, &self.vae, &self.constant_lora] {
            if value.len() > 4096 || value.contains('\0') {
                return Err("Invalid preset component path".into());
            }
        }
        if !self.constant_lora_strength.is_finite() || !(-20.0..=20.0).contains(&self.constant_lora_strength) {
            return Err("Constant LoRA strength must be between -20 and 20".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserPreset {
    pub name: String,
    pub family: String,
    pub components: PresetComponents,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub segmentation: crate::gengate_segmentation::Settings,
    pub reduce_edit_resolution: bool,
    pub model: String,
    pub text_encoder: String,
    pub vae: String,
    pub presets: std::collections::BTreeMap<String, PresetComponents>,
    pub user_presets: std::collections::BTreeMap<String, UserPreset>,
    pub selected_preset: String,
    pub engine: Engine,
    pub fill_engine: Option<Engine>,
    pub remove_engine: Option<Engine>,
    pub studio_engine: Option<Engine>,
    pub studio_cloud: Option<CloudProvider>,
    pub gpt_image_model: String,
    pub google_image_model: String,
    pub studio_workflow_source: String,
    pub comfy_python_startup: Startup,
    pub studio_mode: String,
    pub studio_workflow: String,
    pub fill_workflow: String,
    pub remove_workflow: String,
    pub comfy_startup: Startup,
    pub direct_startup: Startup,
    pub comfy_url: String,
    pub comfy_dir: String,
    pub comfy_python: String,
    pub direct_python: String,
    #[serde(alias = "directModel")]
    pub models_dir: String,
    pub runtime_root: String,
}

/// Replace only installation-owned paths; retain user prompts, models and preset choices.
fn reconcile_value(value: &mut Value, defaults: Option<&Value>, active: Option<&str>) {
    let Some(settings) = value.get_mut("genStudio").and_then(Value::as_object_mut) else { return; };
    let old = settings.get("runtimeRoot").and_then(Value::as_str).unwrap_or_default().to_owned();
    let managed = std::path::Path::new(&old).parent().and_then(std::path::Path::parent).and_then(std::path::Path::file_name).is_some_and(|name| name == "versions");
    if !managed || active == Some(old.as_str()) { return; }
    settings.insert("runtimeRoot".into(), json!(active.unwrap_or_default()));
    for key in ["directPython", "comfyPython"] {
        if settings.get(key).and_then(Value::as_str).is_some_and(|path| std::path::Path::new(path).starts_with(&old)) {
            settings.insert(key.into(), defaults.and_then(|v| v.get(key)).cloned().unwrap_or(json!("")));
        }
    }
}

pub(crate) fn reconcile_prefs(value: &mut Value) {
    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe()
        && matches!(exe.file_name().and_then(|v| v.to_str()), Some("photocraft.exe" | "photocraft-cli.exe"))
        && let Some(host) = exe.parent()
    {
        let state = read_installed_defaults(&host.join(".gengate/state.json"));
        let defaults = read_installed_defaults(&host.join("runtime/config.photocraft.json"));
        let active = state.as_ref().and_then(|v| v.get("runtime")).and_then(Value::as_str);
        reconcile_value(value, defaults.as_ref(), active);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = value;
}

impl Default for Settings {
    fn default() -> Self {
        let compiled: Value = serde_json::from_str(include_str!("genstudio-defaults.json")).unwrap_or(Value::Null);
        // Release installs keep their runtime beside the editor. Never bake a
        // developer's filesystem paths into a distributed executable.
        #[cfg(not(target_arch = "wasm32"))]
        let installed =
            std::env::current_exe().ok().and_then(|exe| exe.parent().and_then(|dir| read_installed_defaults(&dir.join("runtime/config.photocraft.json"))));
        #[cfg(target_arch = "wasm32")]
        let installed: Option<Value> = None;
        let v = installed.unwrap_or(compiled);
        let string = |key: &str| v.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
        Self {
            segmentation: Default::default(),
            reduce_edit_resolution: v.get("reduceEditResolution").and_then(Value::as_bool).unwrap_or(false),
            model: v.get("model").and_then(Value::as_str).unwrap_or("qwen-image-2.1-turbo").to_owned(),
            text_encoder: string("textEncoder"),
            vae: string("vae"),
            presets: v.get("presets").and_then(|value| serde_json::from_value(value.clone()).ok()).unwrap_or_default(),
            user_presets: Default::default(),
            selected_preset: String::new(),
            engine: v.get("engine").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
            fill_engine: v.get("fillEngine").and_then(|v| serde_json::from_value(v.clone()).ok()).flatten(),
            remove_engine: v.get("removeEngine").and_then(|v| serde_json::from_value(v.clone()).ok()).flatten(),
            studio_engine: v.get("studioEngine").and_then(|v| serde_json::from_value(v.clone()).ok()).flatten(),
            studio_cloud: None,
            gpt_image_model: String::new(),
            google_image_model: String::new(),
            studio_workflow_source: v.get("studioWorkflowSource").and_then(Value::as_str).unwrap_or("active").into(),
            comfy_python_startup: Startup::FirstRequest,
            studio_mode: v.get("studioMode").and_then(Value::as_str).unwrap_or("preset").to_owned(),
            studio_workflow: string("studioWorkflow"),
            fill_workflow: string("fillWorkflow"),
            remove_workflow: string("removeWorkflow"),
            comfy_startup: Startup::FirstRequest,
            direct_startup: Startup::FirstRequest,
            comfy_url: string("comfyUrl"),
            comfy_dir: string("comfyDir"),
            comfy_python: string("comfyPython"),
            direct_python: string("directPython"),
            models_dir: string("modelsDir"),
            runtime_root: string("runtimeRoot"),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn read_installed_defaults(path: &std::path::Path) -> Option<Value> {
    // A corrupt/oversized install file must never crash the editor. Settings
    // remain editable in the suite when setup has not been completed.
    use std::io::Read;
    let file = std::fs::File::open(path).ok()?;
    let mut text = String::new();
    file.take(64 * 1024 + 1).read_to_string(&mut text).ok()?;
    if text.len() > 64 * 1024 {
        return None;
    }
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    value.as_object()?;
    Some(value)
}

impl Settings {
    pub fn workflow_mode(&self) -> bool {
        self.studio_cloud.is_none() && self.engine_for("studio") == Engine::ComfyGate
    }
    pub fn cloud_model(&self, provider: CloudProvider) -> &str {
        let value = match provider { CloudProvider::GptImage => &self.gpt_image_model, CloudProvider::Google => &self.google_image_model };
        if value.trim().is_empty() { provider.default_model() } else { value.trim() }
    }
    pub fn engine_for(&self, tool: &str) -> Engine {
        match tool { "fill" => self.fill_engine, "remove" => self.remove_engine, "studio" => self.studio_engine, _ => None }.unwrap_or(self.engine)
    }
    pub fn uses_engine(&self, engine: Engine) -> bool {
        ["fill", "remove"].into_iter().any(|tool| self.engine_for(tool) == engine)
            || self.studio_cloud.is_none() && self.engine_for("studio") == engine
    }
    pub fn uses_presets(&self) -> bool {
        self.uses_engine(Engine::Direct) || self.uses_engine(Engine::ComfyPython)
    }
    pub fn components(&self) -> PresetComponents {
        if let Some(preset)=self.user_presets.get(&self.selected_preset).filter(|preset|preset.family==self.model) {
            return preset.components.clone();
        }
        self.presets.get(&self.model).cloned().unwrap_or_else(|| {
            if self.presets.is_empty() {
                PresetComponents { text_encoder: self.text_encoder.clone(), vae: self.vae.clone(), ..Default::default() }
            } else {
                PresetComponents::default()
            }
        })
    }
    pub fn components_mut(&mut self) -> &mut PresetComponents {
        let initial = self.components();
        if let Some(preset)=self.user_presets.get_mut(&self.selected_preset).filter(|preset|preset.family==self.model) {
            return &mut preset.components;
        }
        self.presets.entry(self.model.clone()).or_insert(initial)
    }
    pub fn save_preset(&mut self, name: &str) -> std::result::Result<(),String> {
        let name = name.trim();
        if name.is_empty() || name.len()>96 || name.chars().any(char::is_control) {return Err("Enter a preset name up to 96 UTF-8 bytes".into());}
        if self.user_presets.values().any(|preset|preset.name.eq_ignore_ascii_case(name)) {return Err("That preset name is already in use".into());}
        let id=(1..=64).map(|id|format!("preset-{id}")).find(|id|!self.user_presets.contains_key(id)).ok_or("You can save up to 64 presets")?;
        let preset=UserPreset {name:name.into(),family:self.model.clone(),components:self.components()};
        self.user_presets.insert(id.clone(),preset);
        self.selected_preset=id;
        Ok(())
    }
    pub fn startup(&self) -> Startup {
        match self.engine {
            Engine::ComfyGate => self.comfy_startup,
            Engine::ComfyPython => self.comfy_python_startup,
            Engine::Direct => self.direct_startup,
        }
    }
    pub fn startup_mut_for(&mut self, engine: Engine) -> &mut Startup {
        match engine {
            Engine::ComfyGate => &mut self.comfy_startup,
            Engine::ComfyPython => &mut self.comfy_python_startup,
            Engine::Direct => &mut self.direct_startup,
        }
    }
    pub fn validate(&self) -> std::result::Result<(), String> {
        self.segmentation.validate()?;
        if self.user_presets.len()>64 || !self.selected_preset.is_empty()
            && self.user_presets.get(&self.selected_preset).is_none_or(|preset|preset.family!=self.model) {
            return Err("Choose an existing user preset for this model".into());
        }
        for (id,preset) in &self.user_presets {
            if !id.strip_prefix("preset-").and_then(|id|id.parse::<u32>().ok()).is_some_and(|id|(1..=64).contains(&id))
                || preset.name.trim().is_empty() || preset.name.len()>96 || preset.name.chars().any(char::is_control) || model_spec(&preset.family).is_none() {
                return Err("Invalid user preset".into());
            }
            preset.components.validate()?;
        }
        for (preset, components) in &self.presets {
            if model_spec(preset).is_none() {
                return Err("Unknown preset components".into());
            }
            components.validate()?;
        }
        for s in [
            &self.model,
            &self.studio_workflow,
            &self.fill_workflow,
            &self.remove_workflow,
            &self.text_encoder,
            &self.vae,
            &self.comfy_url,
            &self.comfy_dir,
            &self.comfy_python,
            &self.direct_python,
            &self.models_dir,
            &self.runtime_root,
        ] {
            if s.len() > 4096 || s.contains('\0') {
                return Err("Invalid GenGate path or address".into());
            }
        }
        if model_spec(&self.model).is_none() {
            return Err("Unsupported model".into());
        }
        if !matches!(self.studio_workflow_source.as_str(), "active" | "file") { return Err("Choose Active or File for Studio workflow".into()); }
        if !matches!(self.studio_mode.as_str(), "preset" | "workflow") {
            return Err("Choose Preset or ComfyUI workflow for Studio".into());
        }
        if self.runtime_root.trim().is_empty() {
            return Err("GenGate runtime folder is required".into());
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct Runtime {
    pub updates: crate::gengate_updates::Runtime,
    pub catalog: Arc<Mutex<Value>>,
    pub state: Arc<Mutex<Snapshot>>,
    pub queue: crate::genstudio_queue::Queue,
    pub(crate) selection_cache: Mutex<Option<crate::genstudio_ai::SelectionCache>>,
}

#[derive(Default)]
pub struct Snapshot {
    pub busy: bool,
    pub value: Value,
    epoch: u64,
    probing: bool,
}

/// Refresh idle status without blocking controls or starting an engine.
pub fn probe(s: &Session) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if std::env::var_os("GENSTUDIO_NO_PROCESS").is_some_and(|v| v == "1") {
            return;
        }
        let settings = s.prefs().gen_studio.clone();
        let shared = s.gen_studio.state.clone();
        let epoch = {
            let mut state = shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.busy || state.probing {
                return;
            }
            state.probing = true;
            state.epoch
        };
        let worker = shared.clone();
        if std::thread::Builder::new()
            .name("genstudio-status".into())
            .spawn(move || {
                let result = control(&settings, "status", "manual");
                let mut state = worker.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                state.probing = false;
                if state.epoch == epoch && !state.busy {
                    state.value = result.unwrap_or_else(|e| json!({"state":"error","ready":false,"message":e}));
                }
            })
            .is_err()
        {
            shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner).probing = false;
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = s;
}

pub fn snapshot(s: &Session) -> Value {
    let state = s.gen_studio.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    json!({"pending": state.busy, "status": state.value, "settings": s.prefs().gen_studio,
        "models":s.gen_studio.catalog.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()})
}

/// Scan components in a worker, independently of engine startup and model loading.
pub fn discover(s: &Session, settings: Settings) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if std::env::var_os("GENSTUDIO_NO_PROCESS").is_some_and(|v| v == "1") {
            return;
        }
        let key = format!("{}\n{}\n{}", settings.runtime_root, settings.models_dir, settings.model);
        let shared = s.gen_studio.catalog.clone();
        {
            let mut catalog = shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if catalog["source"].as_str() == Some(&key) {
                return;
            }
            *catalog = json!({"source":key,"pending":true});
        }
        let worker = shared.clone();
        let source = key.clone();
        if std::thread::Builder::new()
            .name("genstudio-models".into())
            .spawn(move || {
                let mut result = control(&settings, "models", "manual").unwrap_or_else(|e| json!({"message":e}));
                if !result.is_object() {
                    result = json!({"message":"Invalid models catalog"});
                }
                result["source"] = json!(source);
                result["pending"] = json!(false);
                let mut catalog = worker.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if catalog["source"].as_str() == Some(&source) {
                    *catalog = result;
                }
            })
            .is_err()
        {
            *shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = json!({"source":key,"message":"Could not scan models folder"});
        }
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (s, settings);
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn runtime_file(path: &std::path::Path) -> std::result::Result<(), String> {
    match std::fs::metadata(path) {
        Ok(value) if value.is_file() => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => Err(format!("Access denied to GenGate runtime: {}. It may belong to another Windows account. Run GenGate Setup normally as the signed-in user, without administrator rights.", path.display())),
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(format!("Cannot access GenGate runtime {}: {error}", path.display())),
        _ => Err(format!("GenGate runtime file is missing: {}. Run GenGate Setup to repair this installation.", path.display())),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn runtime_launch_error(path: &std::path::Path, error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::PermissionDenied {
        format!("Access denied launching {}. Run GenGate Setup as the signed-in user to repair an installation created by another account.", path.display())
    } else {
        format!("Could not launch {}: {error}", path.display())
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn control(settings: &Settings, action: &str, event: &str) -> std::result::Result<Value, String> {
    use std::{
        io::Write,
        path::Path,
        process::{Command, Stdio},
    };
    if std::env::var_os("GENSTUDIO_NO_PROCESS").is_some_and(|v| v == "1") {
        return Err("Engine process launch is disabled for validation".into());
    }
    let root = Path::new(&settings.runtime_root);
    let python = root.join(".venv").join(if cfg!(windows) { "Scripts/python.exe" } else { "bin/python" });
    runtime_file(&python)?;
    runtime_file(&root.join("genstudio/control.py"))?;
    let mut cmd = Command::new(&python);
    cmd.args(["-X", "utf8", "-m", "genstudio.control"])
        .current_dir(root)
        .env_remove("PYTHONHOME")
        .env_remove("PYTHONPATH")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd.spawn().map_err(|e| runtime_launch_error(&python, e))?;
    let data = serde_json::to_vec(&json!({"action": action, "event": event, "settings": settings})).map_err(|e| e.to_string())?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(&data).map_err(|e| e.to_string())?;
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    serde_json::from_slice(&output.stdout).map_err(|_| format!("GenGate control failed: {}", String::from_utf8_lossy(&output.stderr)))
}

fn begin(s: &mut Session, action: &'static str, event: &'static str) -> Result<Value> {
    let settings = s.prefs().gen_studio.clone();
    settings.validate().map_err(EngineError::Other)?;
    if action == "ensure" {
        let allowed = settings.startup() == Startup::AppStart || event == "request" && settings.startup() == Startup::FirstRequest;
        // A running engine remains usable even with automatic startup off: the host decides.
        if event == "appStart" && !allowed && ![self::Engine::Direct, self::Engine::ComfyPython, self::Engine::ComfyGate].into_iter().any(|engine| settings.uses_engine(engine) && match engine { Engine::Direct => settings.direct_startup, Engine::ComfyPython => settings.comfy_python_startup, Engine::ComfyGate => settings.comfy_startup } == Startup::AppStart) {
            return Ok(snapshot(s));
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (action, event);
        Err(EngineError::Other("Local GenGate engines require the desktop app".into()))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let shared = s.gen_studio.state.clone();
        {
            let mut state = shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if state.busy {
                return Err(EngineError::Other("GenGate is already processing an engine command".into()));
            }
            state.busy = true;
            state.epoch = state.epoch.wrapping_add(1);
            let starting = matches!(action, "start" | "ensure");
            state.value = json!({"state":if starting {"starting"} else {"working"}, "message": if starting { "Starting the local AI engine. This may take a moment." } else { "Checking engine…" }});
        }
        let worker = shared.clone();
        if let Err(e) = std::thread::Builder::new().name("genstudio-control".into()).spawn(move || {
            let value = control(&settings, action, event).unwrap_or_else(|e| json!({"state":"error", "ready":false, "message":e}));
            let mut state = worker.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            state.value = value;
            state.busy = false;
        }) {
            shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner).busy = false;
            return Err(EngineError::Other(e.to_string()));
        }
        Ok(snapshot(s))
    }
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    if s.gen_studio.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner).busy {
        return Err(EngineError::Other("Wait for the engine command to finish before applying settings".into()));
    }
    let settings: Settings = serde_json::from_value(p.clone()).map_err(|e| EngineError::Other(e.to_string()))?;
    settings.validate().map_err(EngineError::Other)?;
    // Preferences merges section objects one level down. Pass component maps as
    // leaf values so a previously empty presets map can gain its first entry.
    let fields = serde_json::to_value(&settings).map_err(|e| EngineError::Other(e.to_string()))?;
    let values: serde_json::Map<String, Value> =
        fields.as_object().into_iter().flatten().map(|(key, value)| (format!("genStudio.{key}"), value.clone())).collect();
    s.execute("prefs.set", json!({"values":values}))?;
    begin(s, "configure", "manual")
}

fn ensure(s: &mut Session, p: &Value) -> Result<Value> {
    match p.get("event").and_then(Value::as_str).unwrap_or("request") {
        "request" => begin(s, "ensure", "request"),
        "appStart" => begin(s, "ensure", "appStart"),
        _ => Err(EngineError::Other("Unknown engine start event".into())),
    }
}

pub fn specs() -> Vec<CommandSpec> {
    let make = |id, label, params, run| CommandSpec { id, label, menu: &[], shortcut: None, params, enabled: crate::commands::always, run, journal: false };
    vec![
        make("genstudio.engine.status", "GenGate Engine Status", "{}", |s, _| Ok(snapshot(s))),
        make("genstudio.engine.refresh", "Refresh GenGate Engine", "{}", |s, _| begin(s, "status", "manual")),
        make("genstudio.engine.start", "Start GenGate Engine", "{}", |s, _| begin(s, "start", "manual")),
        make("genstudio.engine.stop", "Stop GenGate Engine", "{}", |s, _| begin(s, "stop", "manual")),
        make("genstudio.comfy.install", "Install GenGate ComfyUI nodes", "{}", |s, _| begin(s, "install_nodes", "manual")),
        make("genstudio.engine.ensure", "Ensure GenGate Engine", "{\"event\":\"request|appStart\"}", ensure),
        make(
            "genstudio.engine.configure",
            "Configure GenGate Engine",
            "{model: presetId, presets: {presetId: {modelFile, textEncoder, promptUpsampler, vae, constantLora, constantLoraStrength}}, engine, comfyStartup, directStartup, comfyUrl, comfyDir, comfyPython, directPython, modelsDir, runtimeRoot}",
            set,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn engine_overrides_preserve_legacy_gate_and_roundtrip_independently() {
        let mut settings: Settings = serde_json::from_value(json!({"engine":"comfy"})).unwrap();
        assert!(settings.workflow_mode());
        assert!(!settings.uses_presets());
        settings.fill_engine = Some(Engine::ComfyPython);
        settings.remove_engine = Some(Engine::Direct);
        settings.studio_workflow_source = "file".into();
        settings.studio_workflow = "studio.json".into();
        let value = serde_json::to_value(&settings).unwrap();
        assert_eq!(value["fillEngine"], "comfyPython");
        let settings: Settings = serde_json::from_value(value).unwrap();
        assert_eq!(settings.engine_for("fill"), Engine::ComfyPython);
        assert_eq!(settings.engine_for("remove"), Engine::Direct);
        assert_eq!(settings.engine_for("studio"), Engine::ComfyGate);
        assert!(settings.uses_presets());
        assert!(serde_json::from_value::<Settings>(json!({"studioEngine":"invalid"})).is_err());
    }
    #[test]
    fn preset_components_roundtrip_preserves_each_family_and_legacy_choices() {
        let mut settings = Settings { text_encoder: "old-encoder.safetensors".into(), vae: "old-vae.safetensors".into(), ..Default::default() };
        let original = settings.model.clone();
        settings.components_mut().constant_lora = "helper.safetensors".into();
        settings.components_mut().constant_lora_strength = 0.7;
        settings.model = "flux-3-image-klein".into();
        assert!(settings.components().text_encoder.is_empty());
        settings.components_mut().model_file = "flux-custom.safetensors".into();
        settings.components_mut().prompt_upsampler = "upsampler.safetensors".into();
        settings = serde_json::from_value(serde_json::to_value(settings).unwrap()).unwrap();
        assert_eq!(settings.components().model_file, "flux-custom.safetensors");
        settings.model = original;
        assert_eq!(settings.components().text_encoder, "old-encoder.safetensors");
        assert_eq!(settings.components().constant_lora_strength, 0.7);
        settings.components_mut().constant_lora_strength = f64::NAN;
        assert!(settings.validate().is_err());
    }
    #[test]
    fn configuring_first_preset_components_persists_both_families_atomically() {
        let mut session = Session::new();
        let root = tempfile::tempdir().unwrap();
        let mut settings = Settings { runtime_root: root.path().to_string_lossy().into_owned(), ..Default::default() };
        settings.components_mut().constant_lora = "loras/qwen-edit.safetensors".into();
        settings.components_mut().constant_lora_strength = 0.65;
        settings.model = "flux-3-image-klein".into();
        settings.components_mut().model_file = "diffusion_models/custom-flux.safetensors".into();
        settings.components_mut().constant_lora_strength = 0.4;
        session.execute("genstudio.engine.configure", serde_json::to_value(&settings).unwrap()).unwrap();
        assert_eq!(session.prefs().gen_studio, settings);
        let mut restored = Session::new();
        restored.load_prefs_json(&session.prefs_to_json()).unwrap();
        assert_eq!(restored.prefs().gen_studio, settings);
    }
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn installed_defaults_are_bounded_and_tolerate_bom() {
        let dir = std::env::temp_dir().join(format!("genstudio-defaults-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("config.json");
        assert!(read_installed_defaults(&file).is_none());
        for invalid in ["null".to_string(), "[1]".into(), "{".into(), " ".repeat(65537)] {
            std::fs::write(&file, invalid).unwrap();
            assert!(read_installed_defaults(&file).is_none());
        }
        std::fs::write(&file, "\u{feff}{\"runtimeRoot\":\"D:/Apps/GenGate/runtime\"}").unwrap();
        assert_eq!(read_installed_defaults(&file).unwrap()["runtimeRoot"], "D:/Apps/GenGate/runtime");
        std::fs::remove_file(file).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn stale_installed_paths_are_replaced_without_losing_model_choices() {
        let mut value = json!({"genStudio":{"runtimeRoot":"/apps/versions/old/runtime","directPython":"/apps/versions/old/runtime/python.exe","modelsDir":"/models","model":"flux-3-image-klein"}});
        reconcile_value(&mut value, Some(&json!({"directPython":"/new/python.exe"})), Some("/apps/versions/new/runtime"));
        assert_eq!(value["genStudio"]["runtimeRoot"], "/apps/versions/new/runtime");
        assert_eq!(value["genStudio"]["directPython"], "/new/python.exe");
        assert_eq!(value["genStudio"]["modelsDir"], "/models");
        assert_eq!(value["genStudio"]["model"], "flux-3-image-klein");
        reconcile_value(&mut value, None, None);
        assert_eq!(value["genStudio"]["runtimeRoot"], "");
        // An independently configured external interpreter is retained.
        assert_eq!(value["genStudio"]["directPython"], "/new/python.exe");
    }
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn access_denied_has_the_exact_runtime_path_and_repair_action() {
        let path = std::path::Path::new("C:/Users/Admin/GenGate/python.exe");
        let message = runtime_launch_error(path, std::io::ErrorKind::PermissionDenied.into());
        assert!(message.contains("Access denied") && message.contains("Admin/GenGate/python.exe") && message.contains("signed-in user"));
        let missing = tempfile::tempdir().unwrap();
        assert!(runtime_file(&missing.path().join("missing.py")).unwrap_err().contains("missing.py"));
    }
    #[test]
    fn policies_are_independent_and_persist() {
        let mut s = Session::new();
        s.execute("prefs.set", json!({"values":{"genStudio.comfyStartup":"appStart", "genStudio.directStartup":"off", "genStudio.engine":"direct"}})).unwrap();
        let mut next = Session::new();
        next.load_prefs_json(&s.prefs_to_json()).unwrap();
        assert_eq!(next.prefs().gen_studio.startup(), Startup::Off);
        assert_eq!(next.prefs().gen_studio.comfy_startup, Startup::AppStart);
    }
    #[test]
    fn invalid_settings_fail_atomically_without_starting_processes() {
        let mut s = Session::new();
        let before = s.prefs_to_json();
        for p in [json!({"engine":"bad"}), json!(null), json!({"unknown":true})] {
            assert!(s.execute("genstudio.engine.configure", p).is_err());
        }
        assert_eq!(s.prefs_to_json(), before);
        assert!(!snapshot(&s)["pending"].as_bool().unwrap());
    }
    #[test]
    fn first_request_policy_does_nothing_at_app_start() {
        let mut s = Session::new();
        s.execute("genstudio.engine.ensure", json!({"event":"appStart"})).unwrap();
        assert_eq!(snapshot(&s)["pending"], false);
        assert!(s.execute("genstudio.engine.ensure", json!({"event":"wrong"})).is_err());
    }
}
