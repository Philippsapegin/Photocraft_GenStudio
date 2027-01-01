"""Ideogram 4.6 Dev through its native ComfyUI model and text encoder."""
import importlib.util
import json
import math
from pathlib import Path
import sys

from genfill.comfy import Cancelled
from .core_pipeline import import_core, inpaint_references
from .models import IDEOGRAM, resolve_components
from .settings import ROOT, validate_components

CORE = ROOT / ".runtime/ideogram-core"
REVISION = "7f20a415bf002e077efb04698fe8e49bf610a01c"
WEIGHTS = "https://huggingface.co/ideogram-ai/Ideogram-4.6-dev-Comfy"


def caption(prompt, width, height, edit):
    divisor = math.gcd(width, height)
    aspect = f"{width // divisor}:{height // divisor}"
    if edit:
        return json.dumps({"target_canvas": aspect, "instruction_caption": {
            "high_level_instruction": prompt, "content_change_instructions": [], "content_that_stay_the_same": [],
            "style_change_instructions": [], "style_that_stay_the_same": []}}, ensure_ascii=False)
    return json.dumps({"aspect_ratio": aspect, "high_level_description": prompt,
                       "compositional_deconstruction": {"background": "", "elements": []}}, ensure_ascii=False)


def sigmas(torch, steps, width, height):
    """The logit-normal sampler settings from the official 4.6 Dev workflow."""
    quantiles = torch.linspace(0.0, 1.0, steps + 1, dtype=torch.float64)
    mean = 1.25 + 0.25 * math.log(width * height / 512 ** 2)
    curve = torch.special.expit(mean + 2.25 * torch.special.ndtri(quantiles))
    curve = curve.clamp(1.0 / (1.0 + math.exp(7.5)), 1.0 - 1.0 / (1.0 + math.exp(9.0)))
    curve = curve.flip(0).float()
    curve[-1] = 0.0
    return curve


class IdeogramPipeline:
    def __init__(self, models, text_encoder="", vae="", *, components=None, core=None):
        self.core = Path(core) if core is not None else CORE
        self.models = Path(models)
        self.components = validate_components(components if components is not None else {"textEncoder": text_encoder, "vae": vae})
        self.pipe = None

    def check(self):
        overlay = CORE / "deps" if self.core == CORE else None
        problems = [f"Missing dependency: {name}" for name in ("torch", "transformers", "safetensors", "comfy_kitchen", "comfy_aimdo")
                    if not (overlay and (overlay / name).is_dir()) and importlib.util.find_spec(name) is None]
        try:
            supported = (self.core / "comfy/supported_models.py").read_text(encoding="utf-8")
        except OSError:
            supported = ""
        if "class Ideogram46(" not in supported:
            problems.append("The selected runtime needs ComfyUI 0.48 or later with Ideogram 4.6 support.")
        try:
            resolve_components(self.models, self.components, IDEOGRAM)
        except (ValueError, OSError) as exc:
            problems.append(f"{exc} Download the weights after accepting the publisher's terms: {WEIGHTS}")
        return problems

    def load(self, progress):
        if self.pipe is None:
            progress("Loading Ideogram 4.6 components…")
            if self.core == CORE and (CORE / "deps").is_dir() and str(CORE / "deps") not in sys.path:
                sys.path.insert(0, str(CORE / "deps"))
            sd, _ = import_core(core=self.core)
            import comfy.utils
            files = resolve_components(self.models, self.components, IDEOGRAM)
            model = sd.load_diffusion_model(files["diffusion_model"]["path"], disable_dynamic=True)
            if model is None:
                raise RuntimeError("The selected Ideogram model could not be loaded.")
            clip = sd.load_clip([files["text_encoder"]["path"]], clip_type=sd.CLIPType.IDEOGRAM4, disable_dynamic=True)
            vae = sd.VAE(sd=comfy.utils.load_torch_file(files["vae"]["path"], safe_load=True))
            self.pipe = model, clip, vae
        return self.pipe

    def generate_studio(self, references, seed, prompt, width, height, cancel, progress, *, loras=None, negative_prompt="", editing=False):
        if len(references) > 10 or min(width, height) < 16 or width % 16 or height % 16 or width * height > 16 << 20:
            raise ValueError("Invalid Ideogram dimensions or reference count.")
        if negative_prompt.strip():
            raise ValueError("Ideogram 4.6 uses a distilled guider. Clear the negative prompt for this preset.")
        if cancel.is_set():
            raise Cancelled()
        problems = self.check()
        if problems:
            raise RuntimeError("\n".join(problems))
        model, clip, vae = self.load(progress)
        import numpy as np
        import torch
        import comfy.sample
        import comfy.samplers
        from PIL import Image
        from .lora import apply_constant

        def check():
            if cancel.is_set():
                raise Cancelled()

        def step(index, _denoised, _noisy, total):
            check()
            progress(f"Ideogram 4.6 · {index + 1}/{total}")

        with torch.inference_mode():
            if editing:
                model, clip = apply_constant(model, clip, self.models, self.components, progress)
            if loras:
                from .lora import apply_studio
                model, clip = apply_studio(model, clip, self.models, loras, progress)
            latents = []
            for reference in references:
                check()
                rgb = Image.new("RGB", reference.size, (255, 255, 255))
                rgba = reference.convert("RGBA")
                rgb.paste(rgba, mask=rgba.getchannel("A"))
                latents.append(vae.encode(torch.from_numpy(np.asarray(rgb).astype(np.float32) / 255.0).unsqueeze(0)))
            condition = clip.encode_from_tokens_scheduled(clip.tokenize(caption(prompt, width, height, bool(references))))
            if latents:
                condition = [[embedding, {**meta, "reference_latents": latents}] for embedding, meta in condition]
            latent = torch.zeros((1, 128, height // 16, width // 16), dtype=torch.float32)
            steps = (self.components.get("constantLoraSteps") or 12) if editing else 12
            samples = comfy.sample.sample_custom(model, comfy.sample.prepare_noise(latent, seed), 1.0,
                comfy.samplers.sampler_object("euler"), sigmas(torch, steps, width, height), condition, [], latent,
                callback=step, disable_pbar=True, seed=seed)
            check()
            decoded = vae.decode(samples).detach().float().cpu().numpy()[0]
            return Image.fromarray((np.clip(decoded, 0, 1) * 255).round().astype(np.uint8)).convert("RGBA")

    def generate_fill(self, image, mask, seed, prompt, cancel, progress):
        reference, coverage = inpaint_references(image, mask)
        instruction = ("Edit the first image only where the second image is white. Keep the framing and everything outside that area. "
                       "Return the edited image without the mask. " + prompt)
        return self.generate_studio([reference, coverage], seed, instruction, image.width, image.height, cancel, progress, editing=True)

    def generate(self, image, mask, seed, prompt, cancel, progress):
        return self.generate_fill(image, mask, seed, prompt, cancel, progress)
