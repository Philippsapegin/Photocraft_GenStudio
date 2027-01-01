//! Full-image generation and bounded reference preparation, independent of documents.
use crate::{EngineError, Result, Session, commands::CommandSpec};
use base64::Engine as _;
use photocraft_cms::{Builtin, Intent, Transform};
use photocraft_codecs::{ChannelLayout, DecodeOptions, EncodeOptions, Format, Image, Limits, SampleType};
use serde_json::{Value, json};

fn error(e: impl std::fmt::Display) -> EngineError {
    EngineError::Other(format!("GenGate: {e}"))
}
pub fn png(image: &Image) -> Result<Vec<u8>> {
    photocraft_codecs::encode(image, Format::Png, &EncodeOptions::default()).map_err(error)
}
pub fn encoded(image: &Image) -> Result<String> {
    Ok(base64::engine::general_purpose::STANDARD.encode(png(image)?))
}

/// A bilinear preview/reference resize. Work is bounded to the chosen output.
pub fn resized(image: &Image, side: u32) -> Result<Image> {
    let image = image.convert(ChannelLayout::Rgba, SampleType::U8);
    if image.width().max(image.height()) <= side {
        return Ok(image);
    }
    let scale = side as f64 / f64::from(image.width().max(image.height()));
    let w = (f64::from(image.width()) * scale).round().max(1.0) as u32;
    let h = (f64::from(image.height()) * scale).round().max(1.0) as u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let sx = ((f64::from(x) + 0.5) / scale - 0.5).max(0.0);
            let sy = ((f64::from(y) + 0.5) / scale - 0.5).max(0.0);
            let x0 = (sx as u32).min(image.width() - 1);
            let y0 = (sy as u32).min(image.height() - 1);
            let x1 = (x0 + 1).min(image.width() - 1);
            let y1 = (y0 + 1).min(image.height() - 1);
            let fx = (sx - f64::from(x0)) as f32;
            let fy = (sy - f64::from(y0)) as f32;
            for channel in 0..4 {
                let a = image.get(x0, y0, channel) * (1.0 - fx) + image.get(x1, y0, channel) * fx;
                let b = image.get(x0, y1, channel) * (1.0 - fx) + image.get(x1, y1, channel) * fx;
                data.push(((a * (1.0 - fy) + b * fy).clamp(0.0, 1.0) * 255.0).round() as u8);
            }
        }
    }
    Image::from_u8(w, h, ChannelLayout::Rgba, data).map_err(error)
}

pub fn prepare_reference(bytes: &[u8]) -> Result<Image> {
    if bytes.len() > 64 << 20 {
        return Err(error("Reference files must be smaller than 64 MB"));
    }
    let image = photocraft_codecs::decode_with(
        bytes,
        &DecodeOptions { limits: Limits { max_width: 16384, max_height: 16384, max_pixels: 32 << 20, max_alloc: 512 << 20 }, ..Default::default() },
    )
    .map_err(error)?;
    if image.width() == 0 || image.height() == 0 {
        return Err(error("The reference is empty"));
    }
    // Reduce in the original channel model before allocating float ICC buffers.
    // A large CMYK TIFF must not create several full-resolution float copies.
    let image = if image.width().max(image.height()) > 1024 {
        let scale = 1024.0 / f64::from(image.width().max(image.height()));
        let w = (f64::from(image.width()) * scale).round().max(1.0) as u32;
        let h = (f64::from(image.height()) * scale).round().max(1.0) as u32;
        let mut data = Vec::with_capacity((w * h) as usize * image.layout().channels());
        for y in 0..h {
            for x in 0..w {
                let sx = ((f64::from(x) + 0.5) / scale - 0.5).max(0.0);
                let sy = ((f64::from(y) + 0.5) / scale - 0.5).max(0.0);
                let x0 = (sx as u32).min(image.width() - 1);
                let y0 = (sy as u32).min(image.height() - 1);
                let fx = (sx - f64::from(x0)) as f32;
                let fy = (sy - f64::from(y0)) as f32;
                for c in 0..image.layout().channels() {
                    let a = image.get(x0, y0, c) * (1.0 - fx) + image.get((x0 + 1).min(image.width() - 1), y0, c) * fx;
                    let b = image.get(x0, (y0 + 1).min(image.height() - 1), c) * (1.0 - fx)
                        + image.get((x0 + 1).min(image.width() - 1), (y0 + 1).min(image.height() - 1), c) * fx;
                    data.push(a * (1.0 - fy) + b * fy);
                }
            }
        }
        Image::from_normalized(w, h, image.layout(), SampleType::F32, &data).map_err(error)?.with_icc(image.icc.clone())
    } else {
        image
    };
    // Image conversion alone does not convert an embedded RGB profile.
    let image = if let Some(profile) = &image.icc {
        let profile = photocraft_cms::Profile::parse(profile).map_err(error)?;
        let transform = Transform::new(&profile, Builtin::Srgb.profile(), Intent::RelativeColorimetric, true).map_err(error)?;
        if transform.inputs() != image.layout().color_channels() {
            return Err(error("The image profile does not match its color channels"));
        }
        let source = image.to_normalized();
        let stride = image.layout().channels();
        let mut pixels = vec![0.0; image.pixel_count() * 4];
        transform.convert_f32(&source, stride, &mut pixels, 4, image.layout().has_alpha());
        if !image.layout().has_alpha() {
            for pixel in pixels.as_chunks_mut::<4>().0 {
                if let Some(alpha) = pixel.last_mut() {
                    *alpha = 1.0;
                }
            }
        }
        Image::from_normalized(image.width(), image.height(), ChannelLayout::Rgba, SampleType::U8, &pixels).map_err(error)?
    } else {
        image.convert(ChannelLayout::Rgba, SampleType::U8)
    };
    resized(&image, 1024)
}

fn capture(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = s.active().ok_or(EngineError::NoDocument)?.doc.clone();
    let bounds = crate::genstudio_ai::selected_bounds(s);
    if bounds.is_empty() {
        return Err(error("Make a selection first"));
    }
    if u64::from(bounds.width()) * u64::from(bounds.height()) > 16 << 20 {
        return Err(error("Use a selection smaller than 16 million pixels"));
    }
    crate::jobs::run(
        s,
        "Capture reference",
        false,
        move |ctx| {
            ctx.check()?;
            let pixels: Vec<f32> = photocraft_compose::render(&doc, bounds).px.iter().flatten().copied().collect();
            let transform =
                Transform::new(&crate::color_cmds::composite_profile(&doc), Builtin::Srgb.profile(), Intent::RelativeColorimetric, true).map_err(error)?;
            let mut rgba = vec![0.0; pixels.len()];
            transform.convert_f32(&pixels, 4, &mut rgba, 4, true);
            let selection = doc.selection.as_ref().ok_or_else(|| error("The selection is missing"))?;
            let coverage = selection.read_region(bounds);
            let channels = selection.channels();
            for (pixel, mask) in rgba.as_chunks_mut::<4>().0.iter_mut().zip(coverage.chunks_exact(channels)) {
                if let Some(alpha) = pixel.last_mut() {
                    *alpha *= mask.first().copied().unwrap_or(0.0).clamp(0.0, 1.0);
                }
            }
            ctx.check()?;
            let image = Image::from_normalized(bounds.width(), bounds.height(), ChannelLayout::Rgba, SampleType::U8, &rgba).map_err(error)?;
            encoded(&resized(&image, 1024)?)
        },
        |_, image| Ok(json!({"image":image,"name":"Selection"})),
    )
}

fn validate(p: &Value, workflow: bool, model: &str) -> Result<()> {
    let prompt = p["prompt"].as_str().ok_or_else(|| error("Enter a prompt"))?;
    if !workflow && prompt.trim().is_empty() || prompt.len() > 12000 || prompt.contains('\0') {
        return Err(error("Enter a prompt up to 12000 UTF-8 bytes"));
    }
    let refs = p["references"].as_array().ok_or_else(|| error("References must be an array"))?;
    if refs.len() > 10
        || refs.iter().any(|v| v.as_str().is_none_or(|s| s.len() > 24 << 20))
        || refs.iter().map(|v| v.as_str().map_or(0, str::len)).sum::<usize>() > 64 << 20
    {
        return Err(error("Too many or oversized reference images"));
    }
    let width = p["width"].as_u64().ok_or_else(|| error("Invalid width"))?;
    let height = p["height"].as_u64().ok_or_else(|| error("Invalid height"))?;
    let limit=if workflow {8192} else {2048};
    let grid=if workflow {1} else if model.starts_with("qwen") {32} else {16};
    if !(256..=limit).contains(&width) || !(256..=limit).contains(&height) || width%grid!=0 || height%grid!=0 || width*height>32<<20 {
        return Err(error(format!("Use dimensions from 256 to {limit}, in multiples of {grid}; at most 32 million pixels")));
    }
    if p.get("seed").is_some_and(|v| !v.is_null() && v.as_u64().is_none_or(|n| n > (1 << 53) - 9)) { return Err(error("Seed must be empty or an integer from 0 to 9007199254740983")); }
    if !p["batch"].as_u64().is_some_and(|n| (1..=8).contains(&n)) {
        return Err(error("Batch size must be between 1 and 8"));
    }
    Ok(())
}

const PROMPT_BLOCK: [u8; 4] = *b"gsST";
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Generation {
    pub version: u8,
    pub prompt: String,
    pub compiled_prompt: String,
    #[serde(default)]
    pub negative_prompt: String,
    pub model: String,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub loras: Vec<crate::genstudio_lora::Selection>,
    #[serde(default)]
    pub workflow: Option<crate::genstudio_workflow::Recipe>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub engine: Option<crate::genstudio::Engine>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub cloud: Option<crate::genstudio::CloudProvider>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub cloud_aspect: Option<String>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub cloud_resolution: Option<String>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub user_preset: Option<String>,
}
pub fn layer_generation(layer: &photocraft_doc::Layer) -> Result<Option<Generation>> {
    let Some((_, bytes)) = layer.psd_blocks.iter().find(|(key, _)| *key == PROMPT_BLOCK) else { return Ok(None) };
    if bytes.len() > 256 << 10 {
        return Err(error("Generation metadata is too large"));
    }
    let mut bytes = bytes.as_slice();
    for _ in 0..3 {
        if let Some(tail) = bytes.strip_suffix(&[0]) {
            bytes = tail;
        } else {
            break;
        }
    }
    let value: Generation = serde_json::from_slice(bytes).map_err(error)?;
    crate::genstudio_lora::validate(&value.loras).map_err(error)?;
    if let Some(recipe)=&value.workflow {recipe.validate()?;}
    let limit=if value.workflow.is_some() || value.cloud.is_some(){8192}else{2048};
    if value.version != 1
        || value.prompt.len() > 12000
        || value.compiled_prompt.len() > 12000
        || value.negative_prompt.len() > 12000 || value.negative_prompt.contains('\0')
        || value.seed.is_some_and(|n| n >= 1 << 53)
        || value.width > limit
        || value.height > limit
        || u64::from(value.width)*u64::from(value.height)>32<<20
        || value.width == 0
        || value.height == 0
    {
        return Err(error("Invalid generation metadata"));
    }
    Ok(Some(value))
}
struct Prepared {
    layers: Vec<photocraft_doc::Layer>,
    template: photocraft_doc::Document,
}
fn prepare_results(images: Vec<crate::genstudio_edit::StudioImage>, mut template: photocraft_doc::Document, metadata: &Generation) -> Result<Prepared> {
    use photocraft_color::PixelFormat;
    use photocraft_doc::{Layer, LayerContent};
    use std::sync::Arc;
    let mut layers = Vec::new();
    for result in images {
        let mut metadata = Generation { seed: result.seed.or(metadata.seed), ..metadata.clone() };
        let limit = if metadata.cloud.is_some() {4096} else {2048};
        let image = photocraft_codecs::decode_with(
            &result.bytes,
            &DecodeOptions { limits: Limits { max_width: limit, max_height: limit, max_pixels: u64::from(limit)*u64::from(limit), max_alloc: 128 << 20 }, ..Default::default() },
        )
        .map_err(error)?;
        if metadata.cloud.is_some() {
            (metadata.width,metadata.height)=image.dimensions();
            if layers.is_empty() {template.size=photocraft_geom::Size::new(metadata.width,metadata.height);}
        } else if image.dimensions() != (metadata.width, metadata.height) {
            return Err(error("The engine returned the wrong image dimensions"));
        }
        let block = Arc::new(serde_json::to_vec(&metadata).map_err(error)?);
        let rect = photocraft_geom::Rect::new(0, 0, metadata.width as i32, metadata.height as i32);
        let surface = crate::genstudio_ai::native(&template, &image, rect)?;
        let fmt = template.pixel_format();
        let mut layer = Layer::raster("GenGate", PixelFormat::new(fmt.mode, fmt.sample, true));
        layer.content = LayerContent::Raster(surface);
        layer.psd_blocks.push((PROMPT_BLOCK, block.clone()));
        layers.push(layer);
    }
    if layers.is_empty() || layers.len() > 8 {
        return Err(error("The engine returned an invalid batch"));
    }
    Ok(Prepared { layers, template })
}
fn generate(s: &mut Session, p: &Value) -> Result<Value> {
    let settings = s.prefs().gen_studio.clone();
    let cloud = settings.studio_cloud;
    validate(p,settings.workflow_mode() || cloud.is_some(),&settings.model)?;
    if cloud.is_some() && p["prompt"].as_str().is_none_or(|prompt|prompt.trim().is_empty()) {return Err(error("Enter a prompt"));}
    if cloud.is_some() && p["cloudConsent"] != true {return Err(error("Confirm the cloud route before sending images"));}
    settings.validate().map_err(error)?;
    let loras: Vec<crate::genstudio_lora::Selection> = serde_json::from_value(p.get("loras").cloned().unwrap_or_else(|| json!([]))).map_err(error)?;
    crate::genstudio_lora::validate(&loras).map_err(error)?;
    let negative_prompt=p.get("negativePrompt").map_or(Ok(""),|v|v.as_str().filter(|s|s.len()<=12000 && !s.contains('\0')).ok_or_else(||error("Invalid negative prompt")))?.to_owned();
    if cloud.is_some() && (!negative_prompt.is_empty() || !loras.is_empty() || !p["seed"].is_null()) {
        return Err(error("This cloud route does not accept a negative prompt, LoRA or seed"));
    }
    let spec = crate::genstudio::model_spec(&settings.model).ok_or_else(|| error("Choose a supported preset"))?;
    let reference_count = p["references"].as_array().map_or(0, Vec::len);
    if cloud.is_none() && !settings.workflow_mode() && (reference_count > spec.reference_limit || (settings.model == "fibo-2-edit-turbo" && reference_count == 0)) {
        return Err(error("FIBO Edit Turbo needs 1 to 4 references; use a compatible reference count for the selected preset"));
    }
    let source_prompt = p
        .get("sourcePrompt")
        .unwrap_or(&p["prompt"])
        .as_str()
        .filter(|v| v.len() <= 12000 && !v.contains('\0'))
        .ok_or_else(|| error("Invalid source prompt"))?
        .to_owned();
    let metadata = Generation {
        version: 1,
        prompt: source_prompt,
        compiled_prompt: p["prompt"].as_str().unwrap_or_default().to_owned(),
        negative_prompt,
        model: cloud.map_or_else(||settings.model.clone(),|provider|settings.cloud_model(provider).into()),
        width: p["width"].as_u64().unwrap_or(1024) as u32,
        height: p["height"].as_u64().unwrap_or(1024) as u32,
        loras,
        workflow:None,
        seed:None,
        engine:Some(settings.engine_for("studio")),
        cloud,
        cloud_aspect: cloud.and_then(|_|p["cloudAspect"].as_str().map(str::to_owned)),
        cloud_resolution: cloud.and_then(|_|p["cloudResolution"].as_str().map(str::to_owned)),
        user_preset: (cloud.is_none() && !settings.workflow_mode() && !settings.selected_preset.is_empty()).then(||settings.selected_preset.clone()),
    };
    let target = s.active().map(|st| st.doc.id);
    let template = s.active().map(|st| (*st.doc).clone()).unwrap_or_else(|| {
        photocraft_doc::Document::new(
            "GenGate",
            photocraft_geom::Size::new(metadata.width, metadata.height),
            photocraft_color::ColorMode::Rgb,
            photocraft_color::SampleType::U8,
        )
    });
    let mut payload = p.clone();
    if payload["seed"].is_null() && let Some(object) = payload.as_object_mut() { object.remove("seed"); }
    crate::jobs::run(
        s,
        "GenGate",
        false,
        move |ctx| {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(provider)=cloud {
                let images=crate::genstudio_cloud::generate(provider,&metadata.model,&payload,ctx)?;
                return prepare_results(images,template,&metadata);
            }
            if settings.workflow_mode() {
                let payload=crate::genstudio_workflow::request(&settings,&payload,ctx)?;
                let output=crate::genstudio_workflow::run(&settings,&payload,ctx)?;
                ctx.check()?;
                return prepare_workflow_results(output,template,&metadata);
            }
            let images = crate::genstudio_edit::studio(&settings, &payload, ctx)?;
            ctx.check()?;
            prepare_results(images, template, &metadata)
        },
        move |s, prepared| import_results(s, target, prepared),
    )
}
fn prepare_workflow_results(output:crate::genstudio_workflow::Output,template:photocraft_doc::Document,metadata:&Generation)->Result<Prepared>{
    use photocraft_doc::{Layer,LayerContent,LayerMask};
    let mut layers=Vec::new();
    for row in output.images {
        let meta=Generation{model:"workflow".into(),prompt:row.record.prompt.clone(),compiled_prompt:row.record.prompt,negative_prompt:row.record.negative_prompt,width:row.record.width,height:row.record.height,
            loras:row.record.loras,workflow:Some(output.workflow.clone()),seed:Some(row.record.seed),engine:Some(crate::genstudio::Engine::ComfyGate),..metadata.clone()};
        let rect=photocraft_geom::Rect::new(0,0,meta.width as i32,meta.height as i32);
        let fmt=template.pixel_format();
        let mut layer=Layer::raster(&row.record.name,photocraft_color::PixelFormat::new(fmt.mode,fmt.sample,true));
        layer.content=LayerContent::Raster(crate::genstudio_ai::native(&template,&row.image,rect)?);
        if let Some(image)=row.mask {
            let mut mask=LayerMask::hide_all();
            let pixels=image.convert(ChannelLayout::Gray,SampleType::F32).to_normalized();
            if pixels.len()!=(u64::from(meta.width)*u64::from(meta.height)) as usize {return Err(error("Invalid workflow mask dimensions"));}
            mask.surface.write_region(rect,&pixels);
            layer.mask=Some(mask);
        }
        layer.psd_blocks.push((PROMPT_BLOCK,std::sync::Arc::new(serde_json::to_vec(&meta).map_err(error)?)));
        layers.push(layer);
    }
    if layers.is_empty() || layers.len()>8 {return Err(error("Invalid workflow batch"));}
    Ok(Prepared{layers,template})
}
fn result_name(doc:&photocraft_doc::Document,layer:&photocraft_doc::Layer)->Result<String>{
    let named=layer_generation(layer)?.is_some_and(|meta|meta.workflow.is_some());
    if named && !doc.walk().into_iter().any(|(_,_,existing)|existing.name==layer.name){Ok(layer.name.clone())}
    else{Ok(doc.next_layer_name(&layer.name))}
}
fn import_results(s: &mut Session, target: Option<photocraft_doc::DocId>, prepared: Prepared) -> Result<Value> {
    let Prepared { layers, template } = prepared;
    let count = layers.len();
    let index = target.and_then(|id| s.documents().iter().position(|st| st.doc.id == id));
    let previous = s.active().map(|st| st.doc.id);
    let (index, ids, created) = if let Some(index) = index {
        let current = s.documents().get(index).ok_or(crate::EngineError::NoDocument)?;
        if current.doc.mode != template.mode || current.doc.depth != template.depth || current.doc.icc_profile != template.icc_profile {
            return Err(error("The document colour format changed during generation"));
        }
        s.set_active(index);
        let applied = s.edit("GenGate", move |doc, active| {
            let mut ids = Vec::new();
            for mut layer in layers {
                layer.name = result_name(doc,&layer)?;
                let id = doc.insert_above(*active, layer);
                *active = Some(id);
                ids.push(id.0);
            }
            Ok(ids)
        });
        if let Some(previous) = previous
            && let Some(i) = s.documents().iter().position(|st| st.doc.id == previous)
        {
            s.set_active(i);
        }
        (index, applied?, false)
    } else {
        let metadata = layers.first().map(layer_generation).transpose()?.flatten().ok_or_else(|| error("Generation metadata is missing"))?;
        let mut size=(metadata.width,metadata.height);
        for layer in &layers {
            if let Some(meta)=layer_generation(layer)? {size.0=size.0.max(meta.width);size.1=size.1.max(meta.height);}
        }
        let mut doc = photocraft_doc::Document::new("GenGate", photocraft_geom::Size::new(size.0,size.1), template.mode, template.depth);
        doc.icc_profile = template.icc_profile;
        let ids = layers.iter().map(|layer| layer.id.0).collect::<Vec<_>>();
        for mut layer in layers {
            layer.name = result_name(&doc,&layer)?;
            doc.layers.push(layer);
        }
        let index = s.add_document(doc, None);
        if let Some(st) = s.active_mut() {
            st.saved_revision = st.revision.saturating_sub(1);
        }
        (index, ids, true)
    };
    let id = s.documents().get(index).ok_or(crate::EngineError::NoDocument)?.doc.id.0;
    Ok(json!({"document":index,"documentId":id,"layers":ids,"count":count,"createdDocument":created}))
}
fn layer_source(s: &mut Session, p: &Value) -> Result<Value> {
    let st = if let Some(id) = p.get("documentId") { s.documents().iter().find(|st| id.as_u64() == Some(st.doc.id.0)) } else { s.active() }
        .ok_or(EngineError::NoDocument)?;
    let id = p.get("layer").and_then(Value::as_u64).map(photocraft_doc::LayerId).or(st.active_layer).ok_or_else(|| error("Choose a layer"))?;
    let layer = st.doc.layer(id).ok_or(EngineError::NoLayer(id))?;
    let generation = layer_generation(layer)?;
    let prompt = if let Some(ref meta) = generation { meta.prompt.clone() }
        else if crate::genstudio_ai::is_layer(layer) { crate::genstudio_ai::gallery(layer)?.prompt }
        else { String::new() };
    let name = layer.name.clone();
    let mut source = (*st.doc).clone();
    let mut layer = layer.clone();
    layer.visible = true;
    source.layers = vec![layer];
    let rect = photocraft_compose::layer_bounds(source.layers.first().ok_or_else(|| error("Layer is missing"))?, source.bounds()).intersect(&source.bounds());
    let rect = if rect.is_empty() { source.bounds() } else { rect };
    if u64::from(rect.width()) * u64::from(rect.height()) > 32 << 20 { return Err(error("Use a layer smaller than 32 million pixels")); }
    crate::jobs::run(s, "Prepare layer for GenGate", false,
        move |ctx| {
            ctx.check()?;
            let image = photocraft_compose::render(&source, rect);
            let pixels: Vec<f32> = image.px.iter().flatten().copied().collect();
            let transform = Transform::new(&crate::color_cmds::composite_profile(&source), Builtin::Srgb.profile(), Intent::RelativeColorimetric, true).map_err(error)?;
            let mut rgba = vec![0.0; pixels.len()];
            transform.convert_f32(&pixels, 4, &mut rgba, 4, true);
            ctx.check()?;
            let image = Image::from_normalized(rect.width(), rect.height(), ChannelLayout::Rgba, SampleType::U8, &rgba).map_err(error)?;
            encoded(&resized(&image, 1024)?)
        }, move |_, image| Ok(json!({"image":image,"name":name,"source":"layer","prompt":prompt,"generation":generation})))
}

fn generated_layer<'a>(s: &'a Session, p: &Value) -> Result<(&'a photocraft_doc::Document, &'a photocraft_doc::Layer, Generation)> {
    let st = if let Some(id) = p.get("documentId") { s.documents().iter().find(|st| id.as_u64() == Some(st.doc.id.0)) } else { s.active() }
        .ok_or(crate::EngineError::NoDocument)?;
    let id = p.get("layer").and_then(Value::as_u64).map(photocraft_doc::LayerId).or(st.active_layer).ok_or_else(|| error("Choose a generated layer"))?;
    let layer = st.doc.layer(id).ok_or(crate::EngineError::NoLayer(id))?;
    let metadata = layer_generation(layer)?.ok_or_else(|| error("Choose a GenGate layer"))?;
    Ok((&st.doc, layer, metadata))
}
fn layer_info(s: &mut Session, p: &Value) -> Result<Value> {
    let (_, layer, metadata) = generated_layer(s, p)?;
    Ok(json!({"layer":layer.id.0,"generation":metadata}))
}
fn result_reference(s: &mut Session, p: &Value) -> Result<Value> {
    let (doc, layer, metadata) = generated_layer(s, p)?;
    let mut source = doc.clone();
    source.layers = vec![layer.clone()];
    let rect = photocraft_geom::Rect::new(0, 0, metadata.width as i32, metadata.height as i32);
    crate::jobs::run(
        s,
        "Prepare generated reference",
        false,
        move |ctx| {
            ctx.check()?;
            let pixels: Vec<f32> = photocraft_compose::render(&source, rect).px.iter().flatten().copied().collect();
            let transform =
                Transform::new(&crate::color_cmds::composite_profile(&source), Builtin::Srgb.profile(), Intent::RelativeColorimetric, true).map_err(error)?;
            let mut rgba = vec![0.0; pixels.len()];
            transform.convert_f32(&pixels, 4, &mut rgba, 4, true);
            let image = Image::from_normalized(rect.width(), rect.height(), ChannelLayout::Rgba, SampleType::U8, &rgba).map_err(error)?;
            encoded(&resized(&image, 1024)?)
        },
        |_, image| Ok(json!({"image":image,"name":"Generated image","source":"generated"})),
    )
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec { id: "genstudio.studio.layer.source", label: "Layer to GenGate", menu: &[], shortcut: None,
            params: "{documentId?,layer?}", enabled: crate::commands::always, run: layer_source, journal: false },
        CommandSpec {
            id: "genstudio.studio.layer.inspect",
            label: "Generation prompt",
            menu: &[],
            shortcut: None,
            params: "{documentId?,layer?}",
            enabled: crate::commands::always,
            run: layer_info,
            journal: false,
        },
        CommandSpec {
            id: "genstudio.studio.result.reference",
            label: "Generated reference",
            menu: &[],
            shortcut: None,
            params: "{documentId,layer}",
            enabled: crate::commands::always,
            run: result_reference,
            journal: false,
        },
        CommandSpec {
            id: "genstudio.reference.capture",
            label: "Capture reference",
            menu: &[],
            shortcut: None,
            params: "{}",
            enabled: crate::commands::always,
            run: capture,
            journal: false,
        },
        CommandSpec {
            id: "genstudio.studio.generate",
            label: "GenGate",
            menu: &[],
            shortcut: None,
            params: "{prompt,sourcePrompt?,negativePrompt?,references:[PNG base64]=[],width:256..8192,height:256..8192 (preset limit 2048; model grid applies),batch:1..8,seed?:0..9007199254740983 (omit/null=random),loras?:[]}",
            enabled: crate::commands::always,
            run: generate,
            journal: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_full_generation_requests_do_not_touch_the_document() {
        let mut s = Session::new();
        for p in [
            json!({}),
            json!({"prompt":"x","references":[],"width":2049,"height":1024,"batch":1}),
            json!({"prompt":"x","references":[],"width":1024,"height":1024,"batch":0}),
        ] {
            assert!(s.execute("genstudio.studio.generate", p).is_err());
        }
        assert!(s.active().is_none());
    }
    #[test]
    fn references_are_bounded_and_alpha_is_preserved() {
        let image = Image::from_u8(2048, 32, ChannelLayout::Rgba, [20, 80, 120, 128].repeat(2048 * 32)).unwrap();
        let prepared = prepare_reference(&png(&image).unwrap()).unwrap();
        assert_eq!(prepared.dimensions(), (1024, 16));
        assert_eq!(prepared.data()[3], 128);
        assert!(prepare_reference(b"not an image").is_err());
    }
    #[test]
    fn generated_layers_keep_prompts_undo_and_round_trip() {
        let mut s = Session::new();
        let meta = Generation {
            version: 1,
            prompt: "A quiet forest".into(),
            compiled_prompt: "A quiet forest".into(), negative_prompt: "text, watermark".into(),
            model: "qwen-image-2.1-turbo".into(),
            width: 8,
            height: 8,
            loras: vec![crate::genstudio_lora::Selection { path: "style/example.safetensors".into(), strength: 0.65 }],
            workflow:None,
            seed:None,
        engine:Some(crate::genstudio::Engine::Direct), cloud:None, cloud_aspect:None, cloud_resolution:None, user_preset:None,
        };
        let image = Image::from_u8(8, 8, ChannelLayout::Rgba, [20, 80, 120, 255].repeat(64)).unwrap();
        let template =
            photocraft_doc::Document::new("GenGate", photocraft_geom::Size::new(8, 8), photocraft_color::ColorMode::Rgb, photocraft_color::SampleType::U8);
        let ready = prepare_results(vec![crate::genstudio_edit::StudioImage { bytes: png(&image).unwrap(), seed: Some(42) }], template, &meta).unwrap();
        let result = import_results(&mut s, None, ready).unwrap();
        assert_eq!(s.documents().len(), 1);
        assert_eq!(s.active().unwrap().doc.layers.len(), 1);
        assert!(s.active().unwrap().is_dirty());
        let id = s.active().unwrap().doc.id;
        let template = (*s.active().unwrap().doc).clone();
        let ready = prepare_results(vec![crate::genstudio_edit::StudioImage { bytes: png(&image).unwrap(), seed: Some(42) }, crate::genstudio_edit::StudioImage { bytes: png(&image).unwrap(), seed: Some(43) }], template, &meta).unwrap();
        import_results(&mut s, Some(id), ready).unwrap();
        assert_eq!(s.documents().len(), 1);
        assert_eq!(s.active().unwrap().doc.layers.len(), 3);
        assert_eq!(layer_info(&mut s, &json!({})).unwrap()["generation"]["prompt"], meta.prompt);
        assert_eq!(layer_info(&mut s, &json!({})).unwrap()["generation"]["seed"], 43);
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(s.active().unwrap().doc.layers.len(), 1);
        s.execute("edit.redo", json!({})).unwrap();
        assert_eq!(s.active().unwrap().doc.layers.len(), 3);
        let doc = &s.active().unwrap().doc;
        let bytes = photocraft_format::save_to_bytes(doc, &Default::default()).unwrap();
        let loaded = photocraft_format::load_from_bytes(&bytes).unwrap();
        assert_eq!(layer_generation(loaded.layers.last().unwrap()).unwrap().unwrap().prompt, meta.prompt);
        assert_eq!(layer_generation(loaded.layers.last().unwrap()).unwrap().unwrap().negative_prompt, meta.negative_prompt);
        assert_eq!(layer_generation(loaded.layers.last().unwrap()).unwrap().unwrap().seed, Some(43));
        assert_eq!(layer_generation(loaded.layers.last().unwrap()).unwrap().unwrap().loras, meta.loras);
        let exported = photocraft_io::export(doc, "psd", &Default::default()).unwrap();
        let psd = photocraft_io::import("generated.psd", &exported.bytes).unwrap().document;
        assert_eq!(layer_generation(psd.layers.last().unwrap()).unwrap().unwrap().prompt, meta.prompt);
        assert_eq!(layer_generation(psd.layers.last().unwrap()).unwrap().unwrap().loras, meta.loras);
        assert_eq!(result["createdDocument"], true);
    }
    #[test]
    fn completion_targets_the_original_document_after_a_tab_switch() {
        let mut s = Session::new();
        s.execute("file.new", json!({"width":16,"height":16})).unwrap();
        let target = s.active().unwrap().doc.id;
        let template = (*s.active().unwrap().doc).clone();
        let meta = Generation {
            version: 1,
            prompt: "Original tab".into(),
            compiled_prompt: "Original tab".into(), negative_prompt: String::new(),
            model: "qwen-image-2.1-turbo".into(),
            width: 8,
            height: 8,
            loras: Vec::new(),
            workflow:None,
            seed:None,
        engine:Some(crate::genstudio::Engine::Direct), cloud:None, cloud_aspect:None, cloud_resolution:None, user_preset:None,
        };
        let image = Image::from_u8(8, 8, ChannelLayout::Rgba, [20, 80, 120, 255].repeat(64)).unwrap();
        let prepared = prepare_results(vec![crate::genstudio_edit::StudioImage { bytes: png(&image).unwrap(), seed: Some(42) }], template, &meta).unwrap();
        s.execute("file.new", json!({"width":16,"height":16})).unwrap();
        let other = s.active().unwrap().doc.id;
        import_results(&mut s, Some(target), prepared).unwrap();
        assert_eq!(s.active().unwrap().doc.id, other);
        let original = s.documents().iter().find(|st| st.doc.id == target).unwrap();
        assert_eq!(original.doc.layers.len(), 2);
        assert_eq!(layer_generation(original.doc.layers.last().unwrap()).unwrap().unwrap().prompt, "Original tab");
    }

    #[test]
    fn workflow_layers_keep_upscaled_size_mask_name_prompt_and_recipe_after_save(){
        let template=photocraft_doc::Document::new("Workflow",photocraft_geom::Size::new(8,8),photocraft_color::ColorMode::Rgb,photocraft_color::SampleType::U8);
        let recipe=crate::genstudio_workflow::Recipe{path:"custom.json".into(),sha256:"f".repeat(64)};
        let meta=Generation{version:1,prompt:"source".into(),compiled_prompt:"source".into(), negative_prompt: String::new(),model:"qwen-image-2.1-turbo".into(),width:1024,height:1024,loras:vec![],workflow:None,seed:None,engine:None,cloud:None,cloud_aspect:None,cloud_resolution:None,user_preset:None};
        let image=Image::from_u8(4096,2,ChannelLayout::Rgba,[10,20,30,255].repeat(8192)).unwrap();
        let mask=Image::from_u8(4096,2,ChannelLayout::Gray,vec![128;8192]).unwrap();
        let record=crate::genstudio_workflow::ImageRecord{width:4096,height:2,prompt:"Workflow prompt".into(),negative_prompt:"bad text".into(),name:"Workflow result".into(),seed:17,loras:vec![],has_mask:true};
        let output=crate::genstudio_workflow::Output{workflow:recipe,images:vec![crate::genstudio_workflow::OutputImage{image,mask:Some(mask),record}]};
        let ready=prepare_workflow_results(output,template,&meta).unwrap();
        let mut session=Session::new();import_results(&mut session,None,ready).unwrap();
        let doc=&session.active().unwrap().doc;
        assert_eq!(doc.size,photocraft_geom::Size::new(4096,2));
        let saved=photocraft_format::save_to_bytes(doc,&Default::default()).unwrap();
        let loaded=photocraft_format::load_from_bytes(&saved).unwrap();
        let layer=loaded.layers.first().unwrap();
        assert_eq!(layer.name,"Workflow result");
        let meta=layer_generation(layer).unwrap().unwrap();
        assert_eq!(meta.negative_prompt,"bad text");
        assert_eq!(meta.prompt,"Workflow prompt");assert_eq!(meta.seed,Some(17));
        assert_eq!(meta.workflow.unwrap().sha256,"f".repeat(64));
        assert!((layer.mask.as_ref().unwrap().surface.read_region(photocraft_geom::Rect::new(0,0,1,1))[0]-0.5).abs()<0.01);
    }
}
