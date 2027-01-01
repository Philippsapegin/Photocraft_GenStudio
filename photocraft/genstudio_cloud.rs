//! Studio's route into the official Craft AI client. Only the OS keychain holds API keys.
use crate::{EngineError, Result, genstudio::CloudProvider, genstudio_edit::StudioImage, jobs::JobCtx};
use craft_ai_client::{AiClient, ProviderFactory, ToolDesk};
use craft_ai_core::{AppId, Auth, Billing, CapabilityId, Connection, ConnectionId, ConsentLedger, Event, InputRole, JobState, Locality, ModelId, Payload, Request, Role, RoleId, SecretRef, SecretString, StoreFile};
use craft_ai_native::{secrets::{KeychainStore, SecretStore}, shared::SharedStore};
use serde_json::{Value, json};
use std::{sync::Arc, time::{Duration, Instant}};

fn error(message: impl std::fmt::Display) -> EngineError { EngineError::Other(format!("Studio cloud: {message}")) }

fn connection(provider: CloudProvider) -> Result<Connection> {
    let (adapter, endpoint) = match provider {
        CloudProvider::GptImage => ("openai", "https://api.openai.com/v1"),
        CloudProvider::Google => ("gemini", "https://generativelanguage.googleapis.com/v1beta"),
    };
    let id = format!("gengate-studio-{adapter}");
    Ok(Connection {
        id: ConnectionId::new(id.clone()).map_err(error)?, label:provider.label().into(), provider:adapter.into(), endpoint:Some(endpoint.into()),
        locality:Locality::Remote, auth:Auth::ApiKey {secret:SecretRef::new(id).map_err(error)?}, billing:Billing::Metered,
        models:Vec::new(), enabled:true, key_header:None,
    })
}

pub fn has_key(provider: CloudProvider) -> bool {
    if std::env::var_os("GENGATE_NO_INFERENCE").is_some_and(|value|value == "1") { return false; }
    connection(provider).ok().and_then(|connection| KeychainStore::new().get(connection.auth.secret_ref()?).ok().flatten()).is_some()
}

pub fn configure(provider: CloudProvider, key: Option<String>) -> std::result::Result<(), String> {
    if std::env::var_os("GENGATE_NO_INFERENCE").is_some_and(|value|value == "1") { return Err("Cloud connections are disabled for validation".into()); }
    let connection = connection(provider).map_err(|e|e.to_string())?;
    let secret = connection.auth.secret_ref().ok_or("Missing key reference")?;
    let store = KeychainStore::new();
    let Some(key) = key else { return store.delete(secret).map_err(|e|e.to_string()) };
    let key = SecretString::new(key.trim());
    let backend = ProviderFactory::probing().build(&connection, Some(key.clone())).map_err(|e|e.to_string())?;
    backend.models().map_err(|e|e.to_string())?;
    store.set(secret, &key).map_err(|e|e.to_string())
}

pub(crate) fn generate(provider: CloudProvider, model: &str, data: &Value, ctx: &JobCtx) -> Result<Vec<StudioImage>> {
    if ["GENSTUDIO_NO_PROCESS", "GENGATE_NO_INFERENCE"].into_iter().any(|key|std::env::var_os(key).is_some_and(|v| v == "1")) {
        return Err(error("Cloud requests are disabled for validation"));
    }
    if data["cloudConsent"] != true { return Err(error("Confirm the cloud destination before sending images")); }
    let mut connection = connection(provider)?;
    let store = Arc::new(KeychainStore::new());
    let secret = connection.auth.secret_ref().ok_or_else(||error("Missing key reference"))?;
    let key = store.get(secret).map_err(error)?.ok_or_else(||error("Connect an API key in Main Settings"))?;
    connection.models = ProviderFactory::probing().build(&connection,Some(key)).map_err(error)?.models().map_err(error)?;
    let id = connection.id.clone();
    let model = ModelId::new(model).map_err(error)?;
    let refs = data["references"].as_array().ok_or_else(||error("Invalid references"))?;
    let capability = CapabilityId::parse(if refs.is_empty() {"image.generate"} else {"image.edit"}).map_err(error)?;
    let mut inputs = vec![InputRole::Prompt];
    let mut request = Request::new(capability.clone()).with_input(InputRole::Prompt,Payload::text(data["prompt"].as_str().unwrap_or_default()));
    for (index, reference) in refs.iter().enumerate() {
        let role = if index == 0 {InputRole::Source} else {InputRole::Reference};
        let encoded = reference.as_str().ok_or_else(||error("Invalid reference image"))?;
        let bytes = craft_ai_core::payload::base64_decode(encoded).ok_or_else(||error("Invalid reference image"))?;
        inputs.push(role.clone());
        request = request.with_input(role,Payload::inline("image/png",bytes).map_err(error)?);
    }
    let aspect = data["cloudAspect"].as_str().unwrap_or("1:1");
    let outputs = data["batch"].as_u64().filter(|n|(1..=8).contains(n)).ok_or_else(||error("Invalid batch size"))? as u32;
    let calls = match provider {
        CloudProvider::GptImage => {
            let size = match aspect { "1:1" => "1024x1024", "3:2" => "1536x1024", "2:3" => "1024x1536", _ => return Err(error("Choose 1:1, 3:2 or 2:3 for GPT Image")) };
            request=request.with_param("size",json!(size)).with_outputs(outputs);
            1
        }
        CloudProvider::Google => {
            request=request.with_param("aspect_ratio",json!(aspect)).with_param("image_size",json!(data["cloudResolution"].as_str().unwrap_or("1K")));
            outputs
        }
    };
    let role = Role { id:RoleId::new("gengate-studio").map_err(error)?, label:"GenGate Studio".into(), capability, inputs };
    let directory = tempfile::tempdir().map_err(error)?;
    let shared = SharedStore::new(directory.path().join("connections.json"));
    shared.replace(&StoreFile {connections:vec![connection],..StoreFile::default()}).map_err(error)?;
    let app = AppId::new("gengate").map_err(error)?;
    let desk = ToolDesk::new(AiClient::new(app.clone(),shared.clone(),store.clone()),shared.clone(),None);
    desk.register_tool(role.clone()).map_err(error)?;
    desk.choose(&role,&id,&model).map_err(error)?;
    let client = AiClient::new(app,shared,store);
    let plan = client.plan(&role,request).map_err(error)?;
    let mut consent = ConsentLedger::default();
    consent.grant(plan.disclosure());
    let mut images = Vec::new();
    for index in 0..calls {
        ctx.check()?;
        ctx.progress(index as f32 / calls as f32, &format!("Generating with {}…",provider.label()));
        let job=client.start(&plan,&consent).map_err(error)?;
        let start=Instant::now();
        loop {
            if let Err(cancelled)=ctx.check() {let _=job.cancel();return Err(cancelled);}
            if start.elapsed()>Duration::from_secs(620) {let _=job.cancel();return Err(error("Cloud generation timed out"));}
            let snapshot=job.poll().map_err(error)?;
            for event in snapshot.events {
                if let Event::Output(output)=event && let Payload::Inline {media_type,data}=output.payload
                    && media_type.as_str().starts_with("image/") { images.push(StudioImage {bytes:data,seed:None}); }
            }
            match snapshot.state {
                JobState::Succeeded => break,
                JobState::Failed {error: failure} => return Err(error(failure)),
                JobState::Cancelled => return Err(error("Cloud generation cancelled")),
                _ => std::thread::sleep(Duration::from_millis(250)),
            }
        }
    }
    Ok(images)
}
