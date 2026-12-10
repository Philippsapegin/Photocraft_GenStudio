//! Bounded capture of the Studio viewport through egui's one-shot callback.
use std::sync::{Arc, Mutex};
use serde_json::{Value,json};

type Capture = Result<Arc<egui::ColorImage>,String>;
pub struct CaptureSlot(Arc<Mutex<Option<Capture>>>);
impl CaptureSlot {
    pub fn new(ctx:&egui::Context, viewport:egui::ViewportId, budget:usize) -> (Self,egui::ScreenshotCallback) {
        let slot=Arc::new(Mutex::new(None));
        let result=Arc::clone(&slot);
        let ctx=ctx.clone();
        let callback=egui::ScreenshotCallback::new(move |image| {
            let size=image.size[0].checked_mul(image.size[1]).and_then(|n|n.checked_mul(4));
            let image=if size.is_some_and(|n|n>0 && n<=budget) {Ok(image)} else {Err("Palette capture exceeds the image budget".into())};
            *result.lock().unwrap_or_else(std::sync::PoisonError::into_inner)=Some(image);
            ctx.request_repaint_of(viewport);
        });
        (Self(slot),callback)
    }
    pub fn take(&self)->Option<Capture> {self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()}
}
pub fn encode(image:&egui::ColorImage)->Value {
    use base64::Engine as _;
    use photocraft_codecs::{Image,ChannelLayout,Format,EncodeOptions};
    let [width,height]=image.size;
    let rgba=image.pixels.iter().flat_map(|p|p.to_srgba_unmultiplied()).collect();
    let result=Image::from_u8(width as u32,height as u32,ChannelLayout::Rgba,rgba)
        .and_then(|image|photocraft_codecs::encode(&image,Format::Png,&EncodeOptions::default()));
    match result {
        Ok(bytes)=>json!({"ok":true,"result":{"base64":base64::engine::general_purpose::STANDARD.encode(bytes),"mime":"image/png","width":width,"height":height}}),
        Err(e)=>json!({"ok":false,"error":e.to_string()}),
    }
}
