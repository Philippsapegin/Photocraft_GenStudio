"""Run GenGate presets using the user's Comfy Python and model library only."""
from pathlib import Path
import runpy
import sys

# No bundled Direct overlays, Comfy main.py, nodes, extensions or frontend.
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
runpy.run_module("genstudio.direct_worker", run_name="__main__")
