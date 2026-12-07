"""Simpler colours test (owner 2026-12-07, after E9): prompt_v4 (two colours: cream, light greige for fabric; handles
    outline only) and prompt_v4_one_colour, low quality, judged. The owner chose two colours (E10).
    OPENAI_API_KEY=… python3 -I tools/spikes/dimension_illustrator/simple_colours.py <photo dir> <out dir>"""
import sys, json
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import cheaper
from concurrent.futures import ThreadPoolExecutor
src = Path(sys.argv[1]); out = Path(sys.argv[2])
names = ["sideboard_front", "easychair_main", "dchairA_side"]
def job(a):
    variant, name = a
    cheaper.PROMPT = (Path(__file__).parent / f"prompt_v4{'' if variant == 'two' else '_one_colour'}.txt").read_text()
    d = out / variant / f"{name}.png"; d.parent.mkdir(parents=True, exist_ok=True)
    s = cheaper.style(src / f"{name}.png", "low", 1536, d)
    j = cheaper.judge(src / f"{name}.png", d) if "error" not in s else {}
    r = {"variant": variant, "name": name, "style": s, "judge": j}
    print(json.dumps(r), flush=True); return r
work = [(v, n) for v in ("one", "two") for n in names]
with ThreadPoolExecutor(1) as p:  # sequential: PROMPT is a module global
    rs = list(p.map(job, work))
(out / "results.json").write_text(json.dumps(rs, indent=1))
