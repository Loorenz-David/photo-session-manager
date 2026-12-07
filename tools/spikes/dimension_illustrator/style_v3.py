"""Sample of the house look (owner 2026-12-07, image #33): prompt v3 at low quality on a few photos.
    OPENAI_API_KEY=… python3 -I tools/spikes/dimension_illustrator/style_v3.py <in dir> <out dir> name…"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import cheaper  # noqa: E402
cheaper.PROMPT = (Path(__file__).parent / "prompt_v3.txt").read_text()
src, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
for name in sys.argv[3:]:
    print(name, cheaper.style(src / f"{name}.png", "low", 1536, out / f"{name}.png"), flush=True)
