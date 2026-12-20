"""重い呼び出しが GIL を解放すること: 別スレッドの Python カウンタが呼び出し中に進む。

GIL を保持したままなら呼び出し区間 [t0, t1] に他スレッドのバイトコードは 1 つも走らない。
カウンタ側スレッドが記録した時刻のうち区間の内側にあるものがあれば解放されている。
"""
from __future__ import annotations

import threading
import time

from .conftest import call_or_xfail, n

# PP 切れでもわるあがきで決着しない (ハピナス同士) ため max_turns まで回る長期戦。
STALL = [dict(name="ハピナス", level=100, moves=["はねる", "かたくなる", "まるくなる", "からにこもる"])] * 6


def _stall_battle():
    b = n.Battle(STALL, STALL, n_selected=6)
    b.start((list(range(6)), list(range(6))))
    return b


def _ticks_during(call) -> tuple[int, float]:
    stamps: list[float] = []
    stop = threading.Event()

    def counter():
        while not stop.is_set():
            stamps.append(time.perf_counter())

    th = threading.Thread(target=counter, daemon=True)
    th.start()
    time.sleep(0.01)
    try:
        t0 = time.perf_counter()
        call()
        t1 = time.perf_counter()
    finally:
        stop.set()
        th.join()
    margin = (t1 - t0) * 0.1
    inside = sum(1 for s in stamps if t0 + margin < s < t1 - margin)
    return inside, t1 - t0


def test_play_out_releases_gil():
    turns = 20_000
    while True:
        b = _stall_battle()
        inside, dt = _ticks_during(lambda: b.play_out(turns))
        if dt > 0.05 or turns > 2_000_000:
            break
        turns *= 4
    assert b.turn == turns and b.winner is None
    assert inside > 0, f"呼び出し中 ({dt:.3f}s) にカウンタが進まない (GIL 保持)"


def test_step_detaches():
    b = _stall_battle()
    b.step("MOVE_0", "MOVE_0")  # 短いが detach 経路を通る
    assert b.turn == 1


def test_probe_releases_gil():
    team = [dict(name="ガブリアス", moves=["じしん", "げきりん", "ストーンエッジ", "ほのおのキバ"])] * 3
    b = n.Battle(team, team, seed=1)
    b.start(([0, 1, 2], [0, 1, 2]))
    cfg = n.SearchConfig(max_depth=3, time_limit=None)
    inside, dt = _ticks_during(lambda: call_or_xfail(b.probe, 0, cfg))
    if dt > 0.05:
        assert inside > 0


def test_sim_eval_many_releases_gil():
    team = n.PreparedTeam([dict(name="ガブリアス", moves=["じしん", "げきりん"])] * 3)
    params = n.BotParams(switch_ohko_penalty=0.5, mega_bonus=0.0, ability_immune={})
    pol = n.BotPolicy(team, None, params)
    jobs = [(team, team, [0, 1, 2], [0, 1, 2], pol, pol, s) for s in range(64)]
    inside, dt = _ticks_during(lambda: call_or_xfail(n.sim_eval_many, jobs, threads=1))
    if dt > 0.05:
        assert inside > 0
