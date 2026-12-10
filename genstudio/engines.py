"""Independent engine owners, shared by tools that select the same engine."""
import threading

from .lifecycle import EngineHost
from .settings import TOOLS, for_tool, validate


class EngineRouter:
    def __init__(self, settings, factory=EngineHost):
        self.settings = validate(settings)
        self.factory = factory
        self.hosts = {}
        self.lock = threading.RLock()

    def for_tool(self, tool):
        if not self.lock.acquire(blocking=False):
            raise ValueError("The engine is starting. Wait for it to finish.")
        try:
            return self._host(for_tool(self.settings, tool)["engine"])
        finally:
            self.lock.release()

    def _host(self, engine):
        if engine not in self.hosts:
            self.hosts[engine] = self.factory({**self.settings, "engine": engine})
        return self.hosts[engine]

    def config(self):
        return self._host(self.settings["engine"]).config()

    @property
    def model_name(self):
        return self._host(self.settings["engine"]).model_name

    def model_for_tool(self, tool):
        return self.for_tool(tool).model_name

    def configure(self, value):
        settings = validate(value)
        with self.lock:
            self._check_idle()
            for engine, host in self.hosts.items():
                host.configure({**settings, "engine": engine})
            self.settings = settings
            used = {settings["engine"], *(for_tool(settings, tool)["engine"] for tool in TOOLS)}
            for engine in list(self.hosts):
                if engine not in used:
                    self.hosts.pop(engine).stop()

    def status(self):
        # Idle polling must not wait for a worker startup holding the control lock.
        settings = self.settings
        states = {key: host.status() for key, host in list(self.hosts.items())}
        def state(engine):
            return states.get(engine, {"engine": engine, "state": "stopped", "ready": False,
                                       "owned": False, "message": "Stopped"})
        return {**state(settings["engine"]),
                "tools": {tool: state(for_tool(settings, tool)["engine"]) for tool in TOOLS}}

    def ensure(self, event="request", **kwargs):
        with self.lock:
            engines = {self.settings["engine"], *(for_tool(self.settings, tool)["engine"] for tool in TOOLS)}
            for engine in engines:
                host = self._host(engine)
                if event != "appStart" or host.policy() == "appStart":
                    host.ensure(event, **kwargs)
            return self.status()

    def stop(self):
        with self.lock:
            self._check_idle()
            results = [host.stop() for host in self.hosts.values()]
            return {"stopped": any(result.get("stopped", False) for result in results)}

    def _check_idle(self):
        # Cancellation may mark a public job terminal before its worker exits.
        # Check every owner before changing any of them, retaining atomic settings.
        if any(host.busy for host in self.hosts.values()):
            raise ValueError("Wait for the current AI request before changing the engines.")

    def inspect(self):
        return self._host(self.settings["engine"]).inspect()

    def generate_edit(self, *args, mode="fill", **kwargs):
        return self.for_tool(mode).generate_edit(*args, mode=mode, **kwargs)

    def generate(self, *args, **kwargs):
        return self.generate_edit(*args, mode="fill", **kwargs)
