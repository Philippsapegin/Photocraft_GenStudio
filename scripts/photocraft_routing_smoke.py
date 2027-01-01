"""Native routing/Preferences validation with isolated profiles and synthetic pixels."""
import argparse
import base64
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import threading
import time
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT), str(ROOT / "scripts")]
from PIL import Image
from genfill.image_ops import png_bytes
from genstudio.engines import EngineRouter
from genstudio.lifecycle import EngineHost
from genstudio.models import MODELS
from genstudio.service import create_server
from genstudio.settings import component_defaults, defaults
from photocraft_engine_smoke import MCP, validation_env, validation_profile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe", type=Path, required=True)
    parser.add_argument("--cli", type=Path, required=True)
    parser.add_argument("--folder", type=Path, required=True)
    args = parser.parse_args()
    folder = args.folder.resolve()
    profile, models = folder / "profile", folder / "models"
    profile.mkdir(parents=True, exist_ok=True)
    for spec in MODELS.values():
        for filename, locations in spec["files"].values():
            path = models / locations[0] / filename
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(b"synthetic fixture; never load")
    workflow = folder / "workflow.json"
    workflow.write_text(json.dumps({"in":{"class_type":"GenGateIN2","inputs":{}},
                                   "out":{"class_type":"GenGateOUT2","inputs":{"images":["in",0]}}}), encoding="utf-8")
    calls = []

    class Host(EngineHost):
        def status(self):
            return {"state":"ready", "ready":True, "owned":False, "busy":False,
                    "message":"Synthetic " + self.engine, "engine":self.engine}

        def ensure(self, *args, **kwargs):
            return self.status()

        def generate_edit(self, image, mask, seed, prompt, cancel, progress, *, mode="fill"):
            calls.append({"engine":self.engine, "tool":mode})
            return Image.new("RGBA", image.size, (60, 120, 180, 255))

        def generate_studio(self, refs, seed, prompt, width, height, cancel, progress, **kwargs):
            calls.append({"engine":self.engine, "tool":"studio", **kwargs})
            return Image.new("RGBA", (width,height), (60,120,180,255))

        def generate_workflow(self, definition, data, cancel, progress):
            calls.append({"engine":self.engine,"tool":"studio","file":definition is not None,
                          "negative":data["negativePrompt"],"loras":data["loras"]})
            image = base64.b64encode(png_bytes(Image.new("RGBA", (data["width"],data["height"]), (180,120,60,255)))).decode()
            return {"workflow":{"path":data["workflowPath"],"sha256":definition["sha256"] if definition else "f"*64},
                    "images":[{"image":image,"width":data["width"],"height":data["height"],"name":"Gate result",
                               "prompt":data["sourcePrompt"],"negativePrompt":data["negativePrompt"],"negative_prompt":data["negativePrompt"],
                               "seed":data["seed"],"loras":data["loras"]}]}

    settings = {**defaults(), "engine":"comfy", "modelsDir":str(models), "runtimeRoot":str(ROOT),
                "directStartup":"off", "comfyStartup":"off", "comfyPythonStartup":"off"}
    host = EngineRouter(settings, Host)
    server = create_server(settings, host=host)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    validation_profile(profile, settings)
    env = dict(validation_env(profile),
               GENSTUDIO_SERVICE_URL=f"http://127.0.0.1:{server.server_port}", GENGATE_NO_INFERENCE="1")
    env.pop("GENSTUDIO_NO_PROCESS", None)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1",0)); port = sock.getsockname()[1]
    token = folder / "control.token"
    app = mcp = None
    report = {"synthetic":True,"inference":False}

    def until(fn, timeout=45):
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            value = fn()
            if value: return value
            time.sleep(.1)
        raise TimeoutError("Native UI validation timed out")

    try:
        with patch("genstudio.service.save", lambda _: None), (folder/"app.log").open("wb") as log, (folder/"mcp.log").open("wb") as bridge:
            app = subprocess.Popen([str(args.exe.resolve()),"--control",str(port),"--control-token-file",str(token),
                                    "--automation-read-root",str(folder),"--automation-write-root",str(folder)],
                                   env=env,cwd=ROOT,stdout=log,stderr=log,creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
            until(lambda: token.exists() or app.poll() is not None, 60)
            assert app.poll() is None, "Review editor exited"
            mcp = MCP([str(args.cli.resolve()), "mcp", "--bridge", f"127.0.0.1:{port}",
                       "--control-token-file", str(token)], bridge)
            mcp.await_ui()
            control = lambda method,params=None: mcp.tool("control_call",{"method":method,"params":params or {}})
            menu = lambda name,params=None: control("ui.menu.invoke",{"id":name,"params":params or {}})
            control("ui.resize",{"width":1440,"height":1100})
            control("ui.set",{"theme":"studio"})
            items = control("ui.menu.list")
            entry = next(item for item in items if item["id"] == "genstudio.open")
            assert entry["path"] == ["Filter","Plug-ins"], entry
            report["menu"] = entry

            def configure(value):
                mcp.run("genstudio.engine.configure",value)
                mcp.await_engine()

            def shot(name):
                time.sleep(.3)
                for block in mcp.tool("ui_screenshot",{"max_side":1920})["content"]:
                    if block["type"] == "image": (folder/(name+".png")).write_bytes(base64.b64decode(block["data"]))

            for name, value in (
                ("gate",settings),
                ("mixed",{**settings,"fillEngine":"comfyPython","removeEngine":"direct","studioWorkflowSource":"file","studioWorkflow":str(workflow)}),
                ("comfy-python",{**settings,"engine":"comfyPython"}),
            ):
                configure(value)
                menu("genstudio.studio.configure",{"advancedOpen":True})
                saved = mcp.run("prefs.get", {"path":"genStudio"})
                dialog = menu("edit.preferences.genStudio")["dialog"]
                window = next(d for d in control("ui.inspect")["dialogs"] if d["id"] == dialog)
                assert window["key"] == "preferences" and window["fields"]["page"] == "genStudio", window
                assert window["fields"]["values"]["genStudio"]["engine"] == value["engine"]
                assert "__genstudioView" not in window["fields"]["values"], "Internal view flags must not create a Preferences page"
                shot("preferences-"+name)
                draft = window["fields"]["values"]
                draft["genStudio"]["fillEngine"] = "direct"
                control("ui.dialog.set", {"dialog":dialog, "field":"values", "value":draft})
                if name == "mixed":
                    control("ui.dialog.apply", {"dialog":dialog})
                    draft["genStudio"]["fillEngine"] = "comfy"
                    control("ui.dialog.set", {"dialog":dialog, "field":"values", "value":draft})
                    saved["fillEngine"] = "direct"
                control("ui.dialog.cancel",{"dialog":dialog})
                mcp.await_engine()
                actual = mcp.run("prefs.get", {"path":"genStudio"})
                # Showing preset fields can materialize a row with default
                # values. Compare actual overrides rather than empty rows.
                for values in (saved, actual):
                    values["presets"] = {key: parts for key, parts in values["presets"].items()
                                         if parts != component_defaults()}
                    for tool in ("fillEngine", "removeEngine", "studioEngine"):
                        values[tool] = values.get(tool) or values["engine"]
                differences = {key: (saved.get(key), actual.get(key)) for key in saved.keys() | actual.keys()
                               if saved.get(key) != actual.get(key)}
                assert actual == saved, (name, differences)
            report["preferences_apply_cancel"] = True

            menu("genstudio.open")
            mcp.run("file.new",{"width":512,"height":512,"background":"white"})
            configure({**settings,"fillEngine":"comfyPython","removeEngine":"direct"})
            mcp.run("select.rect",{"x":100,"y":100,"width":120,"height":140})
            layer = mcp.run("edit.aiFill",{"prompt":"Synthetic fill"})["layer"]
            mcp.run("genstudio.ai.generate",{"layer":layer,"prompt":"Synthetic fill"})
            until(lambda: calls and calls[-1]["tool"] == "fill" and not any(job["state"] == "running" for job in mcp.run("jobs.list")["jobs"]))
            assert calls[-1]["engine"] == "comfyPython", calls[-1]
            mcp.run("edit.undo"); mcp.run("edit.undo")
            mcp.run("select.deselect")
            mcp.run("paint.remove",{"useAiFill":True,"points":[[300,300],[320,300]],"size":24})
            assert calls[-1] == {"engine":"direct","tool":"remove"}, calls[-1]
            for engine, source in (("direct","active"),("comfyPython","active"),("comfy","active"),("comfy","file")):
                configure({**settings,"engine":"direct","studioEngine":engine,"studioWorkflowSource":source,"studioWorkflow":str(workflow)})
                menu("genstudio.studio.configure",{"prompt":"Synthetic routing","negativePrompt":"watermark","negativeOpen":True,"customSize":{"width":512,"height":512},"batch":1})
                menu("genstudio.studio.submit")
                def done():
                    jobs = [job for job in mcp.run("jobs.list")["jobs"] if job["command"] == "genstudio.studio.generate"]
                    if not jobs or any(job["state"] == "running" for job in jobs):return False
                    assert jobs[-1]["state"] == "done", jobs[-1]
                    return True
                until(done)
                metadata = mcp.run("genstudio.studio.layer.inspect")["generation"]
                assert metadata["engine"] == engine, metadata
                assert metadata["negative_prompt"] == "watermark", metadata
                if engine == "comfy":assert calls[-1]["file"] == (source == "file"), calls[-1]
            report.update(passed=True,calls=calls)
    finally:
        if mcp: mcp.process.terminate(); mcp.process.wait(timeout=10)
        if app: app.terminate(); app.wait(timeout=10)
        server.shutdown(); server.manager.shutdown(); server.studio.shutdown(); server.host.stop(); server.server_close()
        (folder/"report.json").write_text(json.dumps(report,indent=2),encoding="utf-8")
    print(json.dumps({"passed":report["passed"],"folder":str(folder)}))


if __name__ == "__main__":
    main()
