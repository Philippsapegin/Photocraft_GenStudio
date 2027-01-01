"""Selection AI UX through official MCP and a synthetic backend; never loads a model."""
from __future__ import annotations
import base64
import argparse
import hashlib
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import threading
import time
from unittest.mock import patch

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
sys.path.insert(0,str(ROOT / "scripts"))
from PIL import Image
from genfill.comfy import Cancelled
from genstudio.service import create_server
from genstudio.settings import defaults
from photocraft_engine_smoke import MCP, validation_env, validation_profile
from photocraft_remove_smoke import SyntheticHost


class Host(SyntheticHost):
    def __init__(self,settings, *, pause_first=True):
        super().__init__(settings)
        self.pause_first = pause_first
        self.started=threading.Event();self.release=threading.Event()
    def generate_edit(self,image,mask,seed,prompt,cancel,progress,*,mode="fill"):
        with self.lock:
            self.busy=True
            self.calls.append({"size":image.size,"prompt":prompt,"mask":mask.getbbox()})
            number=len(self.calls)
        try:
            if number==1 and self.pause_first:
                progress("Starting the synthetic AI engine…");self.started.set()
                deadline=time.monotonic()+30
                while not self.release.wait(0.04):
                    if cancel.is_set():raise Cancelled()
                    if time.monotonic()>deadline:raise RuntimeError("synthetic gate timed out")
            for step in range(1,9):
                if cancel.is_set():raise Cancelled()
                progress(f"Generating · {step}/8");cancel.wait(0.04)
            color=(230,190,20,255) if "yellow" in prompt.lower() else (230,30,40,255) if "red" in prompt.lower() else (20,200,40,255)
            return Image.new("RGBA",image.size,color)
        finally:
            with self.lock:self.busy=False


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exe",type=Path,default=ROOT/".runtime/photocraft-source/target/release/photocraft.exe")
    parser.add_argument("--runtime-root",type=Path,default=ROOT)
    parser.add_argument("--affected-only", action="store_true", help="Exercise the native selection bar, Expand and Harmonize")
    args=parser.parse_args()
    metadata={"executable":str(args.exe),"sha256":hashlib.sha256(args.exe.read_bytes()).hexdigest()}
    folder=ROOT/".runtime/photocraft-selection-smoke";folder.mkdir(parents=True,exist_ok=True)
    profile=folder/f"profile-{time.time_ns()}";profile.mkdir()
    settings={**defaults(),"engine":"direct","comfyStartup":"off","directStartup":"off","runtimeRoot":str(args.runtime_root.resolve())}
    host=Host(settings, pause_first=not args.affected_only);server=create_server(settings,port=0,host=host)
    threading.Thread(target=server.serve_forever,daemon=True).start()
    validation_profile(profile, settings, theme="studio")
    token=profile/"control.token"
    env=validation_env(profile)
    env["GENSTUDIO_SERVICE_URL"]=f"http://127.0.0.1:{server.server_port}";env.pop("GENSTUDIO_NO_PROCESS",None)
    with socket.socket() as sock:sock.bind(("127.0.0.1",0));port=sock.getsockname()[1]
    process=mcp=None
    report={"model_inference":False,"synthetic_backend":True,"installed":metadata["executable"],"sha256":metadata["sha256"]}
    def until(predicate,timeout=15):
        deadline=time.monotonic()+timeout
        while time.monotonic()<deadline:
            result = predicate()
            if result:
                return result
            time.sleep(0.08)
        raise TimeoutError("synthetic UI condition did not arrive")
    try:
        with patch("genstudio.service.save",lambda _:None),open(folder/"app.log","wb") as log,open(folder/"mcp.log","wb") as bridge:
            process=subprocess.Popen([metadata["executable"],"--control",str(port),"--control-token-file",str(token),
                "--automation-read-root",str(folder),"--automation-write-root",str(folder)],env=env,stdout=log,stderr=log,creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0))
            def listening():
                if process.poll() is not None:raise RuntimeError("PhotoCraft exited; see app.log")
                if not token.exists():return False
                try:
                    with socket.create_connection(("127.0.0.1",port),timeout=1):return True
                except OSError:return False
            until(listening,60)
            mcp=MCP([str(Path(os.environ.get("PHOTOCRAFT_CLI", ROOT / ".runtime/photocraft-source/target/release/photocraft-cli.exe"))),"mcp","--bridge",f"127.0.0.1:{port}","--control-token-file",str(token)],bridge)
            control=lambda method,params=None:mcp.tool("control_call",{"method":method,"params":params or {}})
            inspect=lambda:mcp.tool("ui_inspect")
            menu=lambda command,params=None:control("ui.menu.invoke",{"id":command,"params":params or {}})
            queue=lambda:mcp.run("genstudio.fill.status")["fills"]
            sample=lambda x,y:mcp.run("document.sampleColor",{"x":x,"y":y})
            gallery=lambda layer:mcp.run("genstudio.ai.inspect",{"layer":layer})["gallery"]
            def screenshot(name):
                for block in mcp.tool("ui_screenshot",{"max_side":1600})["content"]:
                    if block["type"]=="image":(folder/name).write_bytes(base64.b64decode(block["data"]))
            def click(rect):
                x,y,w,h=rect
                point = {"x": x+w/2, "y": y+h/2}
                control("ui.move", point)
                control("ui.click", point)
                time.sleep(0.15)
            def type_in(state,text):
                for _ in range(3):
                    click(state()["promptRect"])
                    if state()["prompt"]:
                        control("ui.key",{"key":"A","command":True,"ctrl":True})
                    control("ui.type",{"text":text})
                    time.sleep(0.15)
                    if state()["prompt"] == text:
                        return
                raise AssertionError(f"Could not type {text!r} in the prompt: {state()}")
            def finish(job_id):
                row = until(lambda: next((job for job in mcp.run("jobs.list")["jobs"]
                                          if job["id"] == job_id and job["state"] != "running"), None))
                assert row["state"] == "done", row
            control("ui.resize",{"width":1440,"height":1100})
            menu("genstudio.open")
            until(lambda:(mcp.run("genstudio.engine.status")["status"] or {}).get("ready") is True)
            screenshot("engine-ready.png")
            report["idle_status"]=mcp.run("genstudio.engine.status")
            menu("genstudio.open",{"open":False})
            mcp.run("file.new",{"width":384,"height":256,"background":"white"})
            mcp.run("edit.fill",{"color":"#2266dd"})
            control("ui.set",{"tool":"RectMarquee","fit":True})
            try:menu("edit.aiFill")
            except RuntimeError:pass
            else:raise AssertionError("Ai Fill is disabled without a selection")
            mcp.run("select.rect",{"x":120,"y":80,"width":40,"height":32})
            until(lambda:inspect()["aiFillLayer"]["bar"] is not None)
            screenshot("selection-bar.png")
            menu("genstudio.open")
            until(lambda:inspect()["genStudio"]["open"] and inspect()["aiFillLayer"]["bar"] is not None)
            menu("genstudio.open",{"open":False})
            report["selection_bar_available_with_studio_open"] = True
            if args.affected_only:
                bar = lambda: inspect()["aiFillLayer"]["bar"]
                # PhotoCraft 0.25 supplies its own contextual selection bar.
                # Hiding the GenGate prompt must leave the stock actions usable.
                menu("genstudio.ai.bar.set", {"enabled": False})
                until(lambda: bar() is None and inspect()["taskBar"]["visible"])
                screenshot("stock-selection-bar.png")
                menu("genstudio.ai.bar.set", {"enabled": True})
                until(lambda: bar() is not None and inspect()["taskBar"]["visible"])
                report["stock_selection_bar_fallback"] = True
                type_in(bar, "xA yellow trees")
                try:
                    control("ui.key", {"key": "Home"})
                    control("ui.key", {"key": "Delete"})
                    until(lambda: (bar() or {}).get("prompt") == "A yellow trees", timeout=5)
                    control("ui.key", {"key": "End"})
                    control("ui.key", {"key": "Backspace"})
                    until(lambda: (bar() or {}).get("prompt") == "A yellow tree", timeout=5)
                except TimeoutError:
                    snapshot = inspect()
                    report["selection_after_text_edit"] = {"fill": snapshot["aiFillLayer"], "dialogs": snapshot["dialogs"]}
                    screenshot("selection-text-edit-failure.png")
                    raise
                assert sample(10,10)[2] > .8, "Text editing leaves the canvas unchanged"
                click(bar()["generateRect"])
                until(lambda: len(host.calls) == 1 and not queue())
                inside = sample(130,90)
                assert inside[0] > .8 and inside[1] > .65 and sample(10,10)[2] > .8
                screenshot("floating-result.png")
                report["native_selection_fill"] = True
                mcp.run("file.close", {"discard": True})
            else:
                assert not inspect()["genStudio"]["hide_ai_bar"]
                menu("genstudio.ai.bar.set",{"enabled":False})
                until(lambda:inspect()["aiFillLayer"]["bar"] is None)
                created=menu("edit.aiFill");layer=created["layer"]
                assert not host.calls and not gallery(layer)["variants"],"menu creates an empty masked layer without inference"
                menu("window.panel.activate", {"panel": "properties"})
                menu("window.panel.move", {"panel": "properties", "anchor": "adjustments", "zone": "tab"})
                menu("window.panel.activate", {"panel": "properties"})
                props=lambda:inspect()["aiFillLayer"]["properties"] or {}
                until(lambda:props().get("layer")==layer)
                screenshot("properties-prompt.png")
                type_in(props,"A red boat")
                click(props()["generateRect"])
                assert host.started.wait(10)
                until(lambda:len(inspect()["aiFillOverlays"])==1)
                screenshot("selection-generating.png")
                type_in(props,"A green boat")
                host.release.set();until(lambda:not queue())
                assert props()["prompt"]=="A green boat","completion preserves the next prompt being typed"
                assert gallery(layer)["variants"][0]["prompt"]=="A red boat"
                assert sample(130,90)[0]>0.8 and sample(10,10)[2]>0.8
                click(props()["generateRect"]);until(lambda:len(gallery(layer)["variants"])==2 and not queue())
                assert sample(130,90)[1]>0.7
                time.sleep(0.3)
                screenshot("properties-before-select.png")
                click(props()["variants"][0]["rect"])
                until(lambda:props()["prompt"]=="A red boat")
                assert gallery(layer)["active"]==0 and sample(130,90)[0]>0.8
                screenshot("properties-variants.png")
                mcp.run("edit.undo");until(lambda:props()["prompt"]=="A green boat")
                assert gallery(layer)["active"]==1 and sample(130,90)[1]>0.7
                mcp.run("edit.redo");until(lambda:props()["prompt"]=="A red boat")
                report["gallery"]=gallery(layer)
                control("app.save",{"path":"gallery.pcraft"})
                mcp.run("file.close",{"discard":True});control("app.open",{"path":"gallery.pcraft"})
                layers=mcp.run("document.inspect")["layers"]
                layer=next(item["id"] for item in layers if item["name"].startswith("Ai Fill"))
                mcp.run("layer.select",{"layer":layer})
                until(lambda:props().get("layer")==layer and len(props()["variants"])==2)
                assert gallery(layer)["active"]==0 and props()["prompt"]=="A red boat"
                report["native_roundtrip"]=True
                background=next(item["id"] for item in layers if not item["name"].startswith("Ai Fill"))
                mcp.run("layer.select",{"layer":background});menu("genstudio.ai.bar.set",{"enabled":True})
                mcp.run("select.rect",{"x":240,"y":170,"width":40,"height":30})
                until(lambda:inspect()["aiFillLayer"]["bar"] is not None)
                bar=lambda:inspect()["aiFillLayer"]["bar"]
                type_in(bar,"A yellow tree")
                click(bar()["generateRect"]);until(lambda:len(host.calls)==3 and not queue())
                assert len(mcp.run("document.inspect")["layers"])==3
                pixel=sample(250,180);assert pixel[0]>0.8 and pixel[1]>0.65 and pixel[2]<0.2
                screenshot("floating-result.png")
                mcp.run("file.close",{"discard":True})
                mcp.run("file.new",{"width":6000,"height":4000,"background":"white"})
                mcp.run("select.rect",{"x":3000,"y":2000,"width":20,"height":30})
                started=time.monotonic();layer=menu("edit.aiFill")["layer"]
                mcp.run("genstudio.ai.generate",{"layer":layer,"prompt":"A yellow tree"})
                until(lambda:len(host.calls)==4 and not queue())
                report["24mp_synthetic"]={"seconds":time.monotonic()-started,"model_input":host.calls[-1]["size"]}
                assert min(host.calls[-1]["size"])>500 and max(host.calls[-1]["size"])<=768
                report["requests"]=host.calls
                assert all("Do not replace, redraw or recreate" not in item["prompt"] for item in host.calls)
                mcp.run("file.close", {"discard": True})
            mcp.run("file.new", {"width": 320, "height": 256, "background": "white"})
            mcp.run("edit.fill", {"color": "#2266dd"})
            expand = mcp.tool("command_run", {"id": "genstudio.expand", "wait": False,
                                             "params": {"x": -32, "y": -32, "width": 384, "height": 320,
                                                        "prompt": "yellow surroundings"}})
            finish(expand["job"])
            assert tuple(host.calls[-1]["size"]) == (384, 320), host.calls[-1]
            assert sample(40,40)[2] > .8 and sample(10,10)[0] > .8
            mcp.run("edit.undo")
            assert len(mcp.run("document.inspect")["layers"]) == 1
            assert sample(10,10)[2] > .8
            report["expand_full_canvas_and_undo"] = True

            mcp.run("layer.new.layer", {"name":"Harmonize fixture"})
            mcp.run("select.rect", {"x":120,"y":80,"width":40,"height":32})
            mcp.run("edit.fill", {"color":"#dd2222"})
            mcp.run("select.deselect")
            screenshot("harmonize-action.png")
            control("ui.click", {"label": "Harmonize"})
            harmonize = until(lambda: next((job for job in mcp.run("jobs.list")["jobs"]
                                            if job["command"] == "genstudio.harmonize"), None))
            finish(harmonize["id"])
            assert "lighting" in host.calls[-1]["prompt"] and sample(130,90)[1] > .7 and sample(10,10)[2] > .8
            assert len(mcp.run("document.inspect")["layers"]) == 3
            mcp.run("edit.undo")
            assert sample(130,90)[0] > .8
            report["harmonize_preserves_scene_and_undo"] = True
            report["passed"]=True
            mcp.run("file.close",{"discard":True});control("app.quit")
    finally:
        host.release.set()
        if mcp:mcp.process.terminate()
        if process:
            try:process.wait(timeout=5)
            except subprocess.TimeoutExpired:process.terminate();process.wait(timeout=10)
        server.shutdown();server.manager.shutdown();server.server_close()
        (folder/"report.json").write_text(json.dumps(report,indent=2),encoding="utf-8")
    print(json.dumps({"passed":report.get("passed",False),"report":str(folder/"report.json")}))

if __name__=="__main__":main()
