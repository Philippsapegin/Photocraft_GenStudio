We’re sorry we didn’t release GenGate for PhotoCraft 0.24.6. We were waiting for a few commits to land in PhotoCraft before shipping the update.

**GenGate 0.10.5 requires [PhotoCraft 0.25.0](https://github.com/storytold/photocraft/releases/tag/v0.25.0) for Windows x64.**

### What’s new

- **Generative Expand** is available in the Crop tool. Drag the crop boundary beyond the canvas and enter a prompt to fill the new area using the whole image as context.
- **Harmonize** adjusts an object’s lighting, color and contrast to match the scene. Select an object on its own raster layer with transparency or a layer mask. GenGate puts the result on a new layer and keeps the original hidden.
- **Studio** now offers GPT Image and Google alongside the local engines. Connect your own API key in **Preferences → GenGate Settings → Main Settings**. Studio asks for confirmation before sending your prompt and images to the provider. Provider charges may apply.
- **Custom presets** let you save a model, text encoder and VAE together. Choose **Save as Preset** under **Advanced**. There’s also a new **Ideogram 4.6 Dev INT8** preset.

### Interface improvements

- Type a prompt and choose **Generate** directly in the selection bar. Turn off **Show floating AI prompt bar** to use PhotoCraft’s own selection actions.
- Studio and the LoRA windows now have clean rounded corners. The thin white line above collapsed Studio is gone.
- LoRA Explorer fits the current folder, scrolls through long lists and collapses to the width of its title. Reopening it restores the previous width.
- Engine descriptions appear as soon as you hover over a choice. The ComfyUI Gate tooltip explains when Studio uses the active graph and when it uses a file.

### Updating

Save your work and close PhotoCraft. Extract the Windows add-on ZIP, run **Setup.cmd** as your regular Windows user and choose your existing GenGate folder. If Setup offers **Update PhotoCraft**, select it to update both together. Your settings and model folders are preserved.
