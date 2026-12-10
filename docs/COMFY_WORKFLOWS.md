# ComfyUI and ComfyUI Gate

GenGate has three engines. **Direct** uses the managed GenGate runtime. **ComfyUI** runs the same built-in presets through an installed ComfyUI Python and model library, without starting its server, browser or custom nodes. **ComfyUI Gate** connects user workflows through the ComfyUI server and IN/OUT bridge.

The Engine at the top of Preferences supplies the default. In Advanced, Ai Fill, AI Remove Brush and GenGate Studio each have an engine selector: **Default** follows that choice; an explicit engine overrides it for that tool. Engines have independent workers, so changing a tool's route does not silently switch the others.

Preset and component settings appear when at least one tool uses Direct or ComfyUI. Gate owns all model loaders and sampling: Preferences does not override those values. Studio still supplies dimensions, batch, prompt texts, references and LoRA Explorer selections through IN.

## ComfyUI presets without a server

Choose **ComfyUI**, set its folder and Python executable, and choose the Models folder and a GenGate preset. A compatible installation must support that model family and contain its required Python dependencies. GenGate does not install packages into this Python or change the ComfyUI files. Missing capabilities produce an actionable error; there is no fallback to another engine.

The native tools use the same mask/context preparation and preset sampling recipes as Direct. Constant LoRA and its optional edit steps apply to those tools. Studio presets use the LoRA Explorer and their normal sampling schedules.

## Setup

1. Choose **ComfyUI Gate** in **Preferences > GenGate Settings**, and configure its local address, folder and Python.
2. Use **Install / Update nodes**, restart ComfyUI, then refresh its browser tab. The installed package includes the IN/OUT nodes and a small frontend extension.
3. Build the graph with **GenGate IN** and **GenGate OUT**. Connect only the PhotoCraft values it uses.

LanPaint is optional; install it if your chosen graph uses it. Setup keeps existing custom-node files and Python packages.

## Studio: Active or File

Studio's **Active workflow in ComfyUI** field opens the configured local ComfyUI address. Every Generate requests a fresh API snapshot of the workflow currently open in ComfyUI, including unsaved widgets and connections. In Preferences > Advanced, the Studio workflow source is **Active** or **File**. Active uses this browser exchange. File reads the selected API workflow JSON anew for each generation, without requiring an active browser tab.

The frontend serializes the active workflow with ComfyUI's `app.graphToPrompt()` API. A request-scoped websocket message and local HTTP reply deliver that snapshot to the host. If several browser tabs respond, the most recently used tab wins. If no frontend responds or serialization fails, generation reports an error; an old file or cached graph is not substituted. Keep the browser tab open, and refresh it after updating the extension.

The snapshot's SHA-256 is stored with results. Restoring a generated workflow layer restores its source image, texts, adapter recipe and workflow source. Active results restore Active mode; the next Generate uses the graph currently open in ComfyUI. File results restore their workflow path. Save/export graphs in ComfyUI when you want to keep a particular recipe.

## Ai Fill and Remove Brush: separate files

**Preferences > GenGate Settings > Advanced** has **Ai Fill**, **AI Remove Brush** and **GenGate Studio** rows. Workflow controls appear only for rows whose effective engine is ComfyUI Gate. Export each graph with ComfyUI **Export (API)** and choose its JSON file. The file is read anew for a request; ordinary canvas JSON needs an API export first.

These graphs receive the tool's prepared context image, inpainting mask and editing instruction through IN. They must return exactly one image at the requested context dimensions. PhotoCraft keeps the original document coordinates and restricts the imported edit with its editable mask. Studio graphs can instead return different sizes or batches.

Ai Fill retains the original source pixels inside the selection; Remove Brush
deliberately supplies a missing region. The separate IN.mask identifies the edit
region. Result feathering ramps inward, preserving all pixels outside the selection.

The managed node package includes API and canvas examples under `examples/`:

- `FLUX3-Klein-Edit-api.json` uses the full-reference graph verified in Studio and
  native Ai Fill, including prompt upsampling and the Explorer LoRA recipe.
- `FIBO2-AiFill-api.json` keeps conditioning references and the generated target on
  the same trained grid, then returns the decoded image at IN.width/height.

The matching files without `-api` open on the ComfyUI canvas. These examples were
verified on ComfyUI 0.44.2; models remain separate. The earlier displaced FIBO
test graph is not supplied as a recommended example. See [model validation](MODEL_VALIDATION.md)
for the actual generation matrix and retained results.

## Workflow model ownership

All model, encoder, VAE, sampler and preset choices for Gate belong to the graph. Existing titles such as `GenGate: Model` have no special meaning. Preferences never substitutes filenames or Constant LoRA settings into a Gate graph.

## IN sockets

| Socket | Type | Data |
| --- | --- | --- |
| `image`, `mask` | IMAGE, MASK | Main Studio reference or native tool context. White mask pixels mark the area to regenerate. |
| `prompt` | STRING | Submitted text; connect it to your graph's text encoder. |
| `negative_prompt` | STRING | Negative text; connect it to the negative text encoder. The graph owns the resulting CONDITIONING. |
| `width`, `height`, `seed`, `batch` | INT | Requested dimensions, request seed and batch. |
| `reference_2` through `reference_10`, with `_mask` partners | IMAGE, MASK | Individual additional Studio references. The main `image` is reference 1. |
| `loras` | STRING (JSON) | Studio Explorer selections as relative paths and strengths. Native Gate tools supply an empty recipe; add their adapters in the workflow. |

Text-only graphs can leave image sockets disconnected. A connected image socket with no source gives an explanatory error. Studio's **Use selection** supplies selected pixels and their mask. Source images use the existing bounded, colour-managed sRGB preparation; imports convert into the document's colour mode/depth.

## Negative text and layer recipes

**Neg**, immediately before the font button, splits the prompt area into upper positive and lower negative fields. Hiding the lower field preserves its text but submits an empty negative prompt. Both source texts are saved in generated-layer metadata and restored from a generated layer. Older layers default to an empty negative prompt.

Direct passes negative text into its conditioning path. Distilled CFG=1 models can ignore negative conditioning; storing the text does not make every model support it. In ComfyUI, connect `negative_prompt` to an appropriate encoder and sampler branch.

OUT has no prompt input. The host retains the submitted positive and negative source texts, regardless of any prompt processing inside the graph.

## Adapters and steps

Connect **IN.loras** to **GenGate Apply LoRAs.loras**, plus your graph's model and optional CLIP. Use the returned model/CLIP downstream. The helper applies entries in order with their strengths; empty selections pass through. ComfyUI must see the same relative filenames in its configured `loras` folders. Example recipe: `[{"path":"styles/ink.safetensors","strength":0.7}]`.

The **Steps** field beside Constant LoRA is optional and stored per preset. Empty keeps the Direct / ComfyUI preset edit schedule (Qwen 8, FLUX 16, FIBO 4); an integer from 1 to 200 overrides Ai Fill/Remove generation steps. Qwen resamples its preset sigma schedule with unchanged endpoints. Studio preset generation keeps its own default schedule.

In ComfyUI Gate, sampling and adapters stay entirely in the workflow. **GenGate Edit Steps** remains compatible with old graphs and returns its workflow default; the Preferences Constant LoRA step count is not sent to Gate.

## OUT sockets

| Input | Behaviour |
| --- | --- |
| `images` | Required image/batch; Studio imports new layers. |
| `mask` | Optional layer mask: white reveals. One mask broadcasts over a batch; otherwise dimensions/count must match. |
| `layer_name` | Optional result-layer name. |
| `seed` | Optional actual graph seed for metadata. |
| `loras` | Optional adapter recipe to record; otherwise records the submitted selection. |

Studio supports multiple OUT nodes, up to eight images total, 8192 px per side, 32 million pixels per image and 64 million pixels per request. A batch imports as one undoable action. The graph determines result dimensions; without a document, Studio creates a canvas large enough for the results.

## Updating graphs

IN retains its existing socket indices and appends `negative_prompt`. If it does not appear in an older canvas node, recreate IN. OUT uses the new internal class `GenGateOUT2` because removing the prompt input shifts later sockets: recreate OUT and reconnect it in older canvas graphs. The host migrates older API JSON by name and removes obsolete OUT prompt links. Legacy removed IN sockets produce a re-export error.

The bridge uses the `gengate-comfy-v3` envelope through normal upload/prompt/history/view APIs. Results are request-scoped temporary PNGs; a cached or unrelated OUT cannot supply another request's result. Cancellation removes only this request's queued entry and never globally interrupts an external ComfyUI server.

## Validation

`scripts/comfy_workflow_smoke.py` runs actual CPU-only IN/OUT image operations, both tool files, the step helper and the active-frontend websocket/HTTP exchange without checkpoints. JavaScript module and HTTP tests verify fresh graphs and tab selection. `scripts/photocraft_workflow_smoke.py` verifies the native Neg UI, metadata/save/restore, settings controls and active-graph generation using synthetic responses.
