"""jpoke が PYTHONHASHSEED に依らず seed 固定で決定的かの確認 (別プロセス実行のため slow)。

2026-12 時点の結果: ランダム 30 対戦 (RandomPlayer, 全種族・全道具・ランダム技) を
PYTHONHASHSEED=0/1/12345 で実行し、全ログ + 最終 RNG 状態のハッシュが一致 (docs/PROGRESS.md P2-F)。
"""
import os
import subprocess
import sys
from pathlib import Path

import pytest

SCRIPT = r"""
import hashlib, json, sys
sys.path.insert(0, sys.argv[1])
from tests.diff.jpoke_runner import run_jpoke
from tests.diff.scenario import list_scenarios, load_scenario
from tests.diff.scenario_gen import random_scenario
scs = [load_scenario(p) for p in list_scenarios()] + [random_scenario(s) for s in range(8)]
h = hashlib.sha256()
for sc in scs:
    h.update(json.dumps(run_jpoke(sc), ensure_ascii=False, sort_keys=True).encode())
print(h.hexdigest())
"""


@pytest.mark.slow
def test_jpoke_deterministic_across_hash_seeds():
    root = str(Path(__file__).resolve().parents[2])
    outs = set()
    for hs in ("0", "1", "4242"):
        env = {**os.environ, "PYTHONHASHSEED": hs}
        r = subprocess.run([sys.executable, "-c", SCRIPT, root], env=env, capture_output=True,
                           text=True, check=True)
        outs.add(r.stdout.strip())
    assert len(outs) == 1, outs
