"""差分テスト用: fast_jpoke 側ランナーと比較・CLI。

`fast_jpoke._native.run_diff_scenario(json)` (crates/fj-py/src/diff.rs) が jpoke 側
`run_jpoke` と同じ手順でシナリオを実行し、同じ Snapshot 列 (RNG 指紋込み) を返す。

CLI:
    python -m tests.diff.fj_runner SCENARIO.json [--trace]
        両者を実行して最初の不一致 (ターン・フィールド・RNG 指紋) を表示する。
        --trace: jpoke 側の RNG 呼び出しトレースを不一致スナップショット付近だけ表示。
        --logs: 不一致スナップショットのイベントログを両側 (a=jpoke, b=fast_jpoke) 並べて表示。
"""
from __future__ import annotations

import json
import sys
from typing import Any

from .normalize import Divergence, Snapshot, find_divergence
from .scenario import load_scenario, to_json


def native():
    """`fast_jpoke._native` (run_diff_scenario を持つもの) か None。"""
    try:
        from fast_jpoke import _native
    except ImportError:
        return None
    return _native if hasattr(_native, "run_diff_scenario") else None


def run_fast_jpoke(scenario: dict[str, Any]) -> list[Snapshot]:
    mod = native()
    if mod is None:
        raise RuntimeError("fast_jpoke._native.run_diff_scenario が無い (maturin develop 未実行?)")
    return json.loads(mod.run_diff_scenario(to_json(scenario)))


def is_unimplemented(exc: BaseException) -> bool:
    """fj-core の `todo!()` / 未移植ハンドラ由来のパニックか。"""
    msg = str(exc)
    if isinstance(exc, NotImplementedError) and "unported" in msg:
        return True
    return type(exc).__name__ == "PanicException" and (
        "not yet implemented" in msg or "unported" in msg or "未移植" in msg
    )


def compare(scenario: dict[str, Any], rng_trace: list | None = None) -> Divergence | None:
    """jpoke (a) と fast_jpoke (b) を実行して最初の不一致を返す。"""
    from .jpoke_runner import run_jpoke
    a = run_jpoke(scenario, rng_trace=rng_trace)
    b = run_fast_jpoke(scenario)
    return find_divergence(a, b)


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__)
        return 2
    scenario = load_scenario(argv[0])
    trace: list | None = [] if "--trace" in argv else None
    from .jpoke_runner import run_jpoke
    a = run_jpoke(scenario, rng_trace=trace)
    b = run_fast_jpoke(scenario)
    d = find_divergence(a, b)
    if d is None:
        print("一致")
        return 0
    print(d)
    if "--logs" in argv:
        import difflib
        la = a[d.snap].get("logs", []) if d.snap < len(a) else []
        lb = b[d.snap].get("logs", []) if d.snap < len(b) else []
        for line in difflib.unified_diff(la, lb, "jpoke", "fast_jpoke", lineterm="", n=50):
            print("  ", line)
    if trace is not None:
        lo = d.first_rng_snap if d.first_rng_snap is not None else d.snap
        for t in trace:
            if lo - 1 <= t[0] <= d.snap:
                print("  ", t)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
