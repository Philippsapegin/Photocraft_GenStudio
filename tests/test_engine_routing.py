"""Engine routing and external Comfy ownership; no tensors or checkpoints."""
import threading
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

from genstudio.engines import EngineRouter
from genstudio.lifecycle import EngineHost
from genstudio.settings import defaults, for_tool, validate
from genstudio.studio import StudioJobs


class RoutingTests(unittest.TestCase):
    def factory(self, settings):
        host = Mock(settings=settings, lock=threading.RLock(), busy=False)
        host.configure.side_effect = lambda value: setattr(host, "settings", value)
        host.status.return_value = {"engine": settings["engine"], "ready": True}
        host.stop.return_value = {"stopped": True}
        host.policy.side_effect = lambda: host.settings[host.settings["engine"] + "Startup"]
        return host

    def test_legacy_gate_and_independent_overrides_roundtrip(self):
        old = validate({"engine": "comfy"})
        self.assertEqual(for_tool(old, "studio")["engine"], "comfy")
        settings = validate({**old, "fillEngine": "comfyPython", "removeEngine": "direct"})
        router = EngineRouter(settings, self.factory)
        fill, remove, studio = [router.for_tool(tool) for tool in ("fill", "remove", "studio")]
        self.assertEqual([host.settings["engine"] for host in (fill, remove, studio)], ["comfyPython", "direct", "comfy"])
        self.assertIs(router.model_for_tool("fill"), fill.model_name)
        self.assertIs(router.model_for_tool("remove"), remove.model_name)
        router.generate_edit("image", mode="fill")
        router.generate_edit("image", mode="remove")
        fill.generate_edit.assert_called_once_with("image", mode="fill")
        remove.generate_edit.assert_called_once_with("image", mode="remove")
        studio.generate_edit.assert_not_called()
        router.configure({**settings, "studioEngine": "comfyPython"})
        self.assertIs(router.for_tool("studio"), fill)
        self.assertIs(router.for_tool("remove"), remove)
        self.assertEqual(router.status()["tools"]["studio"]["engine"], "comfyPython")

    def test_app_start_honours_each_used_engines_policy(self):
        router = EngineRouter({**defaults(), "engine": "direct", "directStartup": "off",
                               "fillEngine": "comfyPython", "comfyPythonStartup": "appStart"}, self.factory)
        router.ensure("appStart")
        router.for_tool("fill").ensure.assert_called_once_with("appStart")
        router.for_tool("studio").ensure.assert_not_called()

    def test_finishing_cancelled_worker_prevents_partial_configuration_or_stop(self):
        router = EngineRouter({**defaults(), "engine":"direct", "studioEngine":"comfy"}, self.factory)
        direct, gate = router.for_tool("fill"), router.for_tool("studio")
        gate.busy = True
        with self.assertRaisesRegex(ValueError, "Wait"):
            router.configure({**router.settings,"model":"fibo-2-edit-turbo"})
        with self.assertRaisesRegex(ValueError, "Wait"):
            router.stop()
        direct.configure.assert_not_called()
        direct.stop.assert_not_called()

    def test_studio_uses_its_override_and_file_instead_of_requesting_browser(self):
        with tempfile.TemporaryDirectory() as directory:
            workflow = Path(directory) / "workflow.json"
            workflow.write_text('{"in":{"class_type":"GenGateIN2","inputs":{}},"out":{"class_type":"GenGateOUT2","inputs":{"images":["in",0]}}}')
            router = EngineRouter({**defaults(), "engine": "direct", "studioEngine": "comfy",
                                   "studioWorkflowSource": "file", "studioWorkflow": str(workflow)}, self.factory)
            jobs = StudioJobs(router)
            jobs.pool.shutdown(wait=True)
            jobs.pool = Mock()
            adapters = [{"path":"styles/ink.safetensors","strength":0.7}]
            job = jobs.submit({"prompt": "Scene", "negativePrompt":"watermark", "loras":adapters, "width": 512, "height": 512})
            run_job, data, host = jobs.pool.submit.call_args.args[1:]
            self.assertIs(run_job, job)
            self.assertEqual(data["workflow"]["graph"]["in"]["class_type"], "GenGateIN2")
            self.assertEqual(data["workflowPath"], str(workflow))
            self.assertEqual(data["loras"], adapters)
            self.assertEqual(data["negativePrompt"], "watermark")
            self.assertIs(host, router.for_tool("studio"))
            router.configure({**router.settings, "studioWorkflowSource": "active"})
            jobs.submit({"prompt": "Scene"})
            self.assertIsNone(jobs.pool.submit.call_args.args[2]["workflow"])

    def test_invalid_override_is_rejected_without_fallback(self):
        for value in ("unknown", False, {}, []):
            with self.assertRaises(ValueError):
                validate({"fillEngine": value})
        with self.assertRaises(ValueError):
            validate({"studioWorkflowSource": "maybe"})

    def test_python_engine_launch_has_no_server_frontend_or_direct_overlay(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "comfy").mkdir()
            (root / "comfy/sd.py").write_text("")
            python = root / "python.exe"
            python.touch()
            spawn = Mock(return_value=Mock(poll=Mock(return_value=None)))
            host = EngineHost({**defaults(), "engine": "comfyPython", "comfyPython": str(python),
                               "comfyDir": str(root)}, spawn=spawn)
            host.runtime = root / "logs"
            with patch("genstudio.models.resolve_components"), patch("genstudio.lifecycle.runtime_python", return_value=True), patch.object(host, "probe", side_effect=[False, True, True]):
                try:
                    host.ensure("manual")
                    command = spawn.call_args.args[0]
                    self.assertEqual(command[0], str(python))
                    self.assertIn("--comfy-dir", command)
                    self.assertTrue(any(arg.endswith("run_comfy_python.py") for arg in command))
                    for forbidden in ("main.py", "--listen", "run_direct.py", "--extra-model-paths-config"):
                        self.assertFalse(any(arg.endswith(forbidden) for arg in command))
                finally:
                    host.stop()

    def test_pipelines_keep_the_selected_library_and_probe_without_tensor_imports(self):
        from genstudio.core_pipeline import DirectPipeline
        from genstudio.flux_pipeline import FluxPipeline
        from genstudio.fibo_pipeline import FiboPipeline
        for pipeline in (DirectPipeline, FluxPipeline, FiboPipeline):
            with self.subTest(pipeline=pipeline.__name__), tempfile.TemporaryDirectory() as directory:
                instance = pipeline(directory, core=directory)
                self.assertEqual(instance.core, Path(directory))
                self.assertIsNone(instance.pipe)
                self.assertTrue(instance.check())

    def test_gate_component_changes_do_not_restart_its_server(self):
        host = EngineHost({**defaults(), "engine": "comfy"})
        with patch.object(host, "stop") as stop:
            host.configure({**host.settings, "model": "fibo-2-edit-turbo", "presets": {"fibo-2-edit-turbo": {"modelFile": "unused.safetensors"}}})
            stop.assert_not_called()


if __name__ == "__main__":
    unittest.main()
